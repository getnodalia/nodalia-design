//! Files that reach an app from the file manager.
//!
//! Double-clicking a document in Finder, Explorer or the Linux file manager starts the app that
//! owns its type, or, when it is running, asks it to open the document. The system finds the app
//! through the files the packages install (`.desktop` and shared-mime-info, `Info.plist`, the
//! MSI's file associations); this crate is the other half, inside the app:
//!
//! - **Command line** (Windows, Linux): the path is the launch's argument ([`files_from_args`]).
//! - **macOS**: no argument; LaunchServices sends the open-documents Apple event, which the crate
//!   catches without touching winit's application delegate.
//! - **App already running** (Linux, Windows): the new launch hands its files to the running app
//!   over a loopback socket and exits, so the document opens beside the others instead of in a
//!   second process. macOS does this itself.
//!
//! The crate has no toolkit in it. The app starts it once, before its event loop and on the main
//! thread; opens [`Opener::initial_files`]; gives the opener a closure that wakes its loop; and
//! asks for what arrived on each frame:
//!
//! ```no_run
//! use nodalia_open::{Config, Launch};
//!
//! let opener = match Config::new("dev.danielmiguelt.Forja").start(std::env::args_os().skip(1)) {
//!     Launch::Forwarded => return,           // the running app took the files
//!     Launch::Run(opener) => opener,
//! };
//! let first_files = opener.initial_files().to_vec();
//! // once the window exists: opener.set_wake(move || ctx.request_repaint());
//! // each frame: for path in opener.take_files() { /* File › Open */ }
//! # let _ = first_files;
//! ```

#![deny(unsafe_code)]

mod args;
mod inbox;
#[cfg(not(any(target_os = "macos", target_arch = "wasm32")))]
mod instance;
#[cfg(target_os = "macos")]
mod macos;

use std::ffi::OsString;
use std::path::PathBuf;

pub use args::{files_from_args, only_files};
pub use inbox::{Inbox, Request};

/// How an app wants its launches handled.
#[derive(Debug, Clone)]
pub struct Config {
    // Names the endpoint folder; macOS has no endpoint, LaunchServices does the hand-over.
    #[cfg_attr(any(target_os = "macos", target_arch = "wasm32"), allow(dead_code))]
    app_id: String,
    state_dir: Option<PathBuf>,
    hand_over: bool,
    handle_quit: bool,
    handle_reopen: bool,
}

impl Config {
    /// A config for the app `app_id` (`dev.danielmiguelt.Forja`): files go to a running instance,
    /// and the Dock's Quit event is left to AppKit.
    pub fn new(app_id: impl Into<String>) -> Self {
        Self {
            app_id: app_id.into(),
            state_dir: None,
            hand_over: true,
            handle_quit: false,
            handle_reopen: false,
        }
    }

    /// Keep the hand-over endpoint in `dir` instead of the per-user runtime folder (tests, and
    /// apps that run several profiles side by side).
    pub fn state_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.state_dir = Some(dir.into());
        self
    }

    /// Whether a launch with files hands them to the app already running (default `true`).
    /// Turn it off for automation runs (`--control`), `--new-instance` and similar: such a launch
    /// opens its files in an app of its own and is not handed any later ones.
    pub fn hand_over(mut self, on: bool) -> Self {
        self.hand_over = on;
        self
    }

    /// macOS: also take over the quit Apple event (the Dock's Quit, logging out) and deliver it as
    /// [`Request::Quit`], for apps that ask about unsaved work in their own window. Apps that leave
    /// this off keep AppKit's default quit.
    pub fn handle_quit(mut self, on: bool) -> Self {
        self.handle_quit = on;
        self
    }

    /// macOS: also take over the reopen Apple event (a click on the Dock icon of the running app)
    /// and report it through [`Inbox::take_reopen`], for apps that keep running with no window and
    /// must open one again. Apps that leave this off keep AppKit's default.
    pub fn handle_reopen(mut self, on: bool) -> Self {
        self.handle_reopen = on;
        self
    }

    /// Start with the launch's arguments (without the program name).
    ///
    /// Call it first thing in `main`, on the main thread, before the event loop is created: on
    /// macOS the Apple event that launched the app is delivered as soon as the loop runs.
    pub fn start<I, S>(self, args: I) -> Launch
    where
        I: IntoIterator<Item = S>,
        S: Into<OsString>,
    {
        let args: Vec<OsString> = args.into_iter().map(Into::into).collect();
        // Only a launch that does nothing but open files is handed on; any option makes it a
        // launch of its own.
        let only = only_files(args.iter().cloned());
        let initial = files_from_args(args);
        let inbox = Inbox::new();
        let _ = &only;

        #[cfg(not(any(target_os = "macos", target_arch = "wasm32")))]
        let instance = {
            let forward = self.hand_over && only.is_some();
            let listen = self.hand_over;
            match self.dir() {
                Some(dir) => match instance::start(
                    &dir,
                    only.as_deref().unwrap_or(&[]),
                    forward,
                    listen,
                    &inbox,
                ) {
                    instance::Start::Forwarded => return Launch::Forwarded,
                    instance::Start::Running(primary) => primary,
                },
                None => None,
            }
        };

        #[cfg(target_os = "macos")]
        let events =
            macos::Registration::install(inbox.clone(), self.handle_quit, self.handle_reopen);

        Launch::Run(Opener {
            inbox,
            initial,
            #[cfg(not(any(target_os = "macos", target_arch = "wasm32")))]
            _instance: instance,
            #[cfg(target_os = "macos")]
            _events: events,
        })
    }

    /// Where the hand-over endpoint lives.
    #[cfg(not(any(target_os = "macos", target_arch = "wasm32")))]
    fn dir(&self) -> Option<PathBuf> {
        if let Some(dir) = &self.state_dir {
            return Some(dir.clone());
        }
        default_dir(&self.app_id)
    }
}

/// The per-user folder for the endpoint file: `$XDG_RUNTIME_DIR/<id>` (a private tmpfs that
/// disappears at logout, so no stale files), else `~/.cache/<id>` on Linux and the BSDs; on
/// Windows `%LOCALAPPDATA%\<id>`.
#[cfg(not(any(target_os = "macos", target_arch = "wasm32")))]
fn default_dir(app_id: &str) -> Option<PathBuf> {
    let var = |name: &str| {
        std::env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    if cfg!(windows) {
        return var("LOCALAPPDATA").map(|d| d.join(app_id));
    }
    var("XDG_RUNTIME_DIR")
        .filter(|d| d.is_absolute())
        .or_else(|| var("XDG_CACHE_HOME").filter(|d| d.is_absolute()))
        .or_else(|| var("HOME").map(|h| h.join(".cache")))
        .map(|d| d.join(app_id))
}

/// What a launch turned out to be.
pub enum Launch {
    /// The running app took the launch's files: exit now, successfully.
    Forwarded,
    /// This launch is the app.
    Run(Opener),
}

/// The files that reach this app, at launch and later. Keep it for the life of the app: dropping
/// it stops the Apple-event handlers and the hand-over listener.
pub struct Opener {
    inbox: Inbox,
    initial: Vec<PathBuf>,
    #[cfg(not(any(target_os = "macos", target_arch = "wasm32")))]
    _instance: Option<instance::Primary>,
    #[cfg(target_os = "macos")]
    _events: Option<macos::Registration>,
}

impl Opener {
    /// The paths named on the command line (none on macOS: its Finder launches arrive as
    /// requests). Whether they exist is the app's to report when it opens them.
    pub fn initial_files(&self) -> &[PathBuf] {
        &self.initial
    }

    /// The queue itself, for code that wants to hold its own handle.
    pub fn inbox(&self) -> Inbox {
        self.inbox.clone()
    }

    /// Run `wake` on whichever thread a request arrives, to repaint a sleeping window; see
    /// [`Inbox::set_wake`].
    pub fn set_wake(&self, wake: impl Fn() + Send + Sync + 'static) {
        self.inbox.set_wake(wake);
    }

    /// Everything that arrived since the last call; see [`Inbox::drain`].
    pub fn drain(&self) -> Vec<Request> {
        self.inbox.drain()
    }

    /// The documents that arrived since the last call; see [`Inbox::take_files`].
    pub fn take_files(&self) -> Vec<PathBuf> {
        self.inbox.take_files()
    }
}

#[cfg(all(test, not(any(target_os = "macos", target_arch = "wasm32"))))]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn scratch() -> PathBuf {
        static N: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "nodalia-open-lib-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn run(launch: Launch) -> Opener {
        match launch {
            Launch::Run(o) => o,
            Launch::Forwarded => panic!("expected to run"),
        }
    }

    #[test]
    fn the_second_launch_hands_its_file_to_the_first() {
        let dir = scratch();
        let file = dir.join("a.torno");
        std::fs::write(&file, b"{}").unwrap();
        let first = run(Config::new("dev.example.Test")
            .state_dir(&dir)
            .start(Vec::<OsString>::new()));
        assert!(first.initial_files().is_empty());
        let second = Config::new("dev.example.Test")
            .state_dir(&dir)
            .start([file.clone().into_os_string()]);
        assert!(matches!(second, Launch::Forwarded));
        assert_eq!(first.take_files(), vec![file]);
    }

    #[test]
    fn launch_options_keep_the_launch_to_itself() {
        let dir = scratch();
        let file = dir.join("a.torno");
        std::fs::write(&file, b"{}").unwrap();
        let first = run(Config::new("dev.example.Test")
            .state_dir(&dir)
            .start(Vec::<OsString>::new()));
        let args = [
            OsString::from("--control"),
            OsString::from("7979"),
            file.clone().into_os_string(),
        ];
        let own = run(Config::new("dev.example.Test")
            .state_dir(&dir)
            .hand_over(false)
            .start(args.clone()));
        assert_eq!(
            own.initial_files(),
            [PathBuf::from("7979"), file.clone()]
                .map(|p| std::path::absolute(p).unwrap())
                .as_slice()
        );
        let own2 = run(Config::new("dev.example.Test").state_dir(&dir).start(args));
        assert!(own2.initial_files().contains(&file));
        assert!(first.take_files().is_empty());
    }

    #[test]
    fn the_wake_runs_on_a_hand_over() {
        let dir = scratch();
        let file = dir.join("b.dxf");
        std::fs::write(&file, b"0").unwrap();
        let first = run(Config::new("dev.example.Test")
            .state_dir(&dir)
            .start(Vec::<OsString>::new()));
        let woken = std::sync::Arc::new(AtomicUsize::new(0));
        let w = std::sync::Arc::clone(&woken);
        first.set_wake(move || {
            w.fetch_add(1, Ordering::SeqCst);
        });
        assert!(matches!(
            Config::new("dev.example.Test")
                .state_dir(&dir)
                .start([file.into_os_string()]),
            Launch::Forwarded
        ));
        assert_eq!(woken.load(Ordering::SeqCst), 1);
    }
}
