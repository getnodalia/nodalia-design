//! The queue between whatever receives a request (an Apple event, another launch) and the app's
//! frame loop.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

/// Something the system or a later launch asks this app to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// Open these documents, as File › Open would. Every path exists and is a file.
    Open(Vec<PathBuf>),
    /// macOS: the Dock's Quit or the system shutting down; only sent when [`crate::Config::handle_quit`]
    /// asked for it. The app asks about unsaved work and closes.
    Quit,
}

type Wake = Arc<dyn Fn() + Send + Sync>;

#[derive(Default)]
struct State {
    queue: Vec<Request>,
    wake: Option<Wake>,
    reopen: bool,
}

/// Requests waiting for the app. Cloning gives another handle on the same queue; it is `Send`, so
/// the thread that receives a request and the frame loop that handles it can each hold one.
#[derive(Clone, Default)]
pub struct Inbox(Arc<Mutex<State>>);

impl Inbox {
    /// A new, empty queue.
    pub fn new() -> Self {
        Self::default()
    }

    /// Queue `request` and run the wake closure.
    pub fn push(&self, request: Request) {
        let wake = {
            let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            state.queue.push(request);
            state.wake.clone()
        };
        // Outside the lock: the closure may call back into the app.
        if let Some(wake) = wake {
            wake();
        }
    }

    /// macOS: the user clicked the Dock icon of the running app (the "reopen application" Apple
    /// event, only sent when [`crate::Config::handle_reopen`] asked for it). Kept apart from the
    /// [`Request`]s so apps that never ask for it need no new match arm.
    pub fn push_reopen(&self) {
        let wake = {
            let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            state.reopen = true;
            state.wake.clone()
        };
        if let Some(wake) = wake {
            wake();
        }
    }

    /// Whether the Dock icon was clicked since the last call; the app then shows a window when it
    /// has none (see [`Inbox::push_reopen`]).
    pub fn take_reopen(&self) -> bool {
        std::mem::take(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner).reopen)
    }

    /// Run `wake` whenever a request arrives, from the thread that received it (for egui,
    /// `move || ctx.request_repaint()`). If requests are already waiting it runs once now, so the
    /// ones that arrived before the window existed are not left until the next input.
    pub fn set_wake(&self, wake: impl Fn() + Send + Sync + 'static) {
        let wake: Wake = Arc::new(wake);
        let waiting = {
            let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            state.wake = Some(Arc::clone(&wake));
            !state.queue.is_empty() || state.reopen
        };
        if waiting {
            wake();
        }
    }

    /// Everything that arrived since the last call, oldest first.
    pub fn drain(&self) -> Vec<Request> {
        std::mem::take(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner).queue)
    }

    /// The documents of the [`Request::Open`]s that arrived since the last call; a
    /// [`Request::Quit`] is kept for [`Inbox::drain`], so asking only for files never swallows it.
    pub fn take_files(&self) -> Vec<PathBuf> {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let mut files = Vec::new();
        let mut rest = Vec::new();
        for request in std::mem::take(&mut state.queue) {
            match request {
                Request::Open(paths) => files.extend(paths),
                other => rest.push(other),
            }
        }
        state.queue = rest;
        files
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn a_dock_click_is_remembered_once_and_wakes_the_app() {
        let inbox = Inbox::new();
        let woken = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&woken);
        inbox.set_wake(move || {
            counter.fetch_add(1, Ordering::SeqCst);
        });
        assert!(!inbox.take_reopen());
        inbox.push_reopen();
        assert_eq!(woken.load(Ordering::SeqCst), 1);
        assert!(inbox.take_reopen());
        assert!(!inbox.take_reopen(), "taken once");
        assert!(inbox.drain().is_empty(), "it is not a request");
    }

    #[test]
    fn requests_come_out_in_order_once() {
        let inbox = Inbox::new();
        inbox.push(Request::Open(vec!["/a".into()]));
        inbox.push(Request::Quit);
        assert_eq!(
            inbox.drain(),
            vec![Request::Open(vec!["/a".into()]), Request::Quit]
        );
        assert!(inbox.drain().is_empty());
    }

    #[test]
    fn take_files_leaves_quit() {
        let inbox = Inbox::new();
        inbox.push(Request::Open(vec!["/a".into()]));
        inbox.push(Request::Quit);
        inbox.push(Request::Open(vec!["/b".into(), "/c".into()]));
        assert_eq!(
            inbox.take_files(),
            vec![PathBuf::from("/a"), "/b".into(), "/c".into()]
        );
        assert_eq!(inbox.drain(), vec![Request::Quit]);
    }

    #[test]
    fn the_wake_runs_for_each_request_and_for_those_already_waiting() {
        let inbox = Inbox::new();
        inbox.push(Request::Open(vec!["/early".into()]));
        let woken = Arc::new(AtomicUsize::new(0));
        let w = Arc::clone(&woken);
        inbox.set_wake(move || {
            w.fetch_add(1, Ordering::SeqCst);
        });
        assert_eq!(
            woken.load(Ordering::SeqCst),
            1,
            "the early request wakes the new window"
        );
        inbox.push(Request::Quit);
        assert_eq!(woken.load(Ordering::SeqCst), 2);
        inbox.drain();
        let again = Arc::clone(&woken);
        inbox.set_wake(move || {
            again.fetch_add(10, Ordering::SeqCst);
        });
        assert_eq!(
            woken.load(Ordering::SeqCst),
            2,
            "an empty queue wakes nothing"
        );
    }

    #[test]
    fn a_wake_that_pushes_does_not_deadlock() {
        let inbox = Inbox::new();
        let inner = inbox.clone();
        inbox.set_wake(move || {
            let _ = inner.drain();
        });
        inbox.push(Request::Quit);
    }
}
