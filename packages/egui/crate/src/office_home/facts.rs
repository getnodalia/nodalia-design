//! When the recent files were last changed and how big they are, asked away from the UI thread.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

/// What the file system said about one file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fact {
    /// It is there: when it was last changed, in seconds since 1970, and its size in bytes.
    There { modified: Option<f64>, bytes: u64 },
    /// It can't be reached: moved, deleted, or on a drive that is away.
    Gone,
}

/// The facts of a list of files, as far as the file system has answered.
///
/// Asking can take long (a network drive that is asleep, a share that is away), so it is never
/// done while drawing: a thread asks, and the list shows each answer as it comes back. Only the
/// files' metadata is read. The files are asked about again when the list changes and every few
/// seconds while it is on screen, so a start screen left open stays true. On the web there are no
/// files to ask about and nothing is ever known.
#[derive(Clone, Debug, Default)]
pub struct Facts {
    shared: Arc<Mutex<Shared>>,
}

#[derive(Debug, Default)]
struct Shared {
    /// The list the answers are for.
    asked: Vec<String>,
    /// A thread is asking: one at a time, so a drive that never answers holds up one thread.
    asking: bool,
    #[cfg(not(target_arch = "wasm32"))]
    at: Option<std::time::Instant>,
    found: HashMap<String, Fact>,
}

/// How long an answer is taken as true.
#[cfg(not(target_arch = "wasm32"))]
const FRESH: std::time::Duration = std::time::Duration::from_secs(10);

impl Facts {
    /// What is known this frame about `path`.
    pub fn get(&self, path: &str) -> Option<Fact> {
        self.lock().found.get(path).copied()
    }

    /// Says which files are on screen; starts asking about them when it is time to.
    pub fn watch(&self, ctx: &egui::Context, paths: &[String]) {
        #[cfg(not(target_arch = "wasm32"))]
        self.ask(ctx, paths);
        #[cfg(target_arch = "wasm32")]
        let _ = (ctx, paths);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn ask(&self, ctx: &egui::Context, paths: &[String]) {
        {
            let mut shared = self.lock();
            let fresh = shared.asked == paths && shared.at.is_some_and(|at| at.elapsed() < FRESH);
            if paths.is_empty() || shared.asking || fresh {
                return;
            }
            shared.asking = true;
            shared.asked = paths.to_vec();
        }
        /// Lets the next list ask, however the thread ends.
        struct Done(Facts);
        impl Drop for Done {
            fn drop(&mut self) {
                let mut shared = self.0.lock();
                shared.asking = false;
                shared.at = Some(std::time::Instant::now());
            }
        }
        let done = Done(self.clone());
        let (ctx, paths) = (ctx.clone(), paths.to_vec());
        // When no thread can be had, `done` is dropped with the closure and the next try waits.
        let _ = std::thread::Builder::new()
            .name("nodalia-recent-files".into())
            .spawn(move || {
                for path in paths {
                    let fact = std::fs::metadata(&path).map_or(Fact::Gone, |meta| Fact::There {
                        modified: meta
                            .modified()
                            .ok()
                            .and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok())
                            .map(|since| since.as_secs_f64()),
                        bytes: meta.len(),
                    });
                    let before = done.0.lock().found.insert(path, fact);
                    if before != Some(fact) {
                        ctx.request_repaint();
                    }
                }
            });
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn the_answers_arrive_from_a_thread() {
        let dir = std::env::temp_dir().join(format!("ndl-office-facts-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let there = dir.join("There.docx").to_string_lossy().into_owned();
        let gone = dir.join("Gone.docx").to_string_lossy().into_owned();
        std::fs::write(&there, b"twelve bytes").unwrap();
        let ctx = egui::Context::default();
        let facts = Facts::default();
        let list = [there.clone(), gone.clone()];
        for _ in 0..2_000 {
            facts.watch(&ctx, &list);
            if facts.get(&gone).is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(
            matches!(facts.get(&there), Some(Fact::There { modified: Some(at), bytes: 12 }) if at > 1.0e9)
        );
        assert_eq!(facts.get(&gone), Some(Fact::Gone));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_empty_list_asks_nothing() {
        let facts = Facts::default();
        facts.watch(&egui::Context::default(), &[]);
        assert!(!facts.lock().asking);
    }
}
