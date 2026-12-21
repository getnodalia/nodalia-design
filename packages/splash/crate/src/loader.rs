// SPDX-License-Identifier: MIT
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::{Arc, Mutex, PoisonError};

/// How far the preparation is and what it is doing, shared between the worker and the banner.
#[derive(Clone, Debug)]
pub struct Progress {
    inner: Arc<Mutex<(f32, String)>>,
    ctx: Option<egui::Context>,
}

impl Progress {
    /// A progress with nobody to wake, for apps that prepare without a worker and for tests.
    pub fn detached() -> Self {
        Self {
            inner: Arc::default(),
            ctx: None,
        }
    }

    /// Reports that the work is `fraction` done (clamped to 0..=1, NaN counts as 0) and what comes
    /// next. Call it from the worker; the window repaints by itself.
    pub fn step(&self, fraction: f32, status: &str) {
        let fraction = if fraction.is_finite() {
            fraction.clamp(0.0, 1.0)
        } else {
            0.0
        };
        {
            let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            guard.0 = fraction;
            guard.1.clear();
            guard.1.push_str(status);
        }
        if let Some(ctx) = &self.ctx {
            ctx.request_repaint();
        }
    }

    /// The fraction done and the status line.
    pub fn get(&self) -> (f32, String) {
        self.inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// Runs the app's preparation on a worker thread.
pub struct Loader<T> {
    rx: Receiver<Result<T, String>>,
    progress: Progress,
}

impl<T: Send + 'static> Loader<T> {
    /// Starts `work` on its own thread. `ctx` is woken as progress changes and when the work ends,
    /// so no frames are spent polling. A panic inside `work` becomes the `Err` of [`Loader::poll`].
    pub fn spawn(ctx: &egui::Context, work: impl FnOnce(&Progress) -> T + Send + 'static) -> Self {
        let progress = Progress {
            inner: Arc::default(),
            ctx: Some(ctx.clone()),
        };
        let (tx, rx) = channel();
        let worker = progress.clone();
        let wake = ctx.clone();
        let spawned = std::thread::Builder::new()
            .name("nodalia-splash-loader".into())
            .spawn({
                let tx = tx.clone();
                move || {
                    let result =
                        catch_unwind(AssertUnwindSafe(|| work(&worker))).map_err(|payload| {
                            payload
                                .downcast_ref::<&str>()
                                .map(|s| (*s).to_owned())
                                .or_else(|| payload.downcast_ref::<String>().cloned())
                                .unwrap_or_else(|| {
                                    "the start-up work stopped unexpectedly".to_owned()
                                })
                        });
                    let _ = tx.send(result);
                    wake.request_repaint();
                }
            });
        if let Err(e) = spawned {
            let _ = tx.send(Err(format!("could not start the loading thread: {e}")));
        }
        Self { rx, progress }
    }
}

impl<T> Loader<T> {
    /// The progress to draw while waiting.
    pub fn progress(&self) -> Progress {
        self.progress.clone()
    }

    /// `None` while the work runs; then, once, its result. After that it keeps answering `None`.
    pub fn poll(&self) -> Option<Result<T, String>> {
        match self.rx.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => None,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn wait<T: Send + 'static>(loader: &Loader<T>) -> Result<T, String> {
        for _ in 0..500 {
            if let Some(r) = loader.poll() {
                return r;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        Err("timed out".into())
    }

    #[test]
    fn returns_the_workers_value_and_progress() {
        let ctx = egui::Context::default();
        let loader = Loader::spawn(&ctx, |p| {
            p.step(0.5, "half");
            7
        });
        assert_eq!(wait(&loader), Ok(7));
        assert_eq!(loader.progress().get(), (0.5, "half".to_owned()));
        assert!(loader.poll().is_none());
    }

    #[test]
    fn a_panicking_worker_is_an_error_not_a_crash() {
        let ctx = egui::Context::default();
        #[allow(clippy::panic)]
        let loader: Loader<()> = Loader::spawn(&ctx, |_| panic!("boom"));
        assert_eq!(wait(&loader), Err("boom".to_owned()));
    }

    #[test]
    fn progress_is_clamped_and_nan_safe() {
        let p = Progress::detached();
        p.step(3.0, "a");
        assert_eq!(p.get().0, 1.0);
        p.step(-1.0, "b");
        assert_eq!(p.get().0, 0.0);
        p.step(f32::NAN, "c");
        assert_eq!(p.get(), (0.0, "c".to_owned()));
    }
}
