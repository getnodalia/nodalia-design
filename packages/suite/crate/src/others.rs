//! The other apps of the suite on an app's Home: the installed ones, and the files they opened
//! last. The disk is read on a thread, once each time Home opens.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};

use crate::{recent, App, ENGINEERING};

/// Files of the other apps that are listed.
const MOST_FILES: usize = 6;

/// A file another installed app opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    /// The app it belongs to.
    pub app: App,
    pub path: PathBuf,
    /// Seconds since 1970.
    pub at: u64,
}

/// What was found: the installed apps with the place each is at, and their files, newest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    pub apps: Vec<(App, PathBuf)>,
    pub files: Vec<File>,
}

/// The other apps, as one app's Home shows them.
pub struct Others {
    own: &'static str,
    found: Found,
    asked: bool,
    answer: Option<Receiver<Found>>,
}

impl Others {
    /// For the app `own`, such as `forja`. Nothing is read until [`Others::poll`].
    pub fn new(own: &'static str) -> Self {
        Self {
            own,
            found: Found::default(),
            asked: false,
            answer: None,
        }
    }

    /// With `found` as the answer and the disk never read: for tests and pictures.
    pub fn fixed(own: &'static str, found: Found) -> Self {
        Self {
            own,
            found,
            asked: true,
            answer: None,
        }
    }

    /// Home opened again: look again.
    pub fn ask_again(&mut self) {
        self.asked = false;
    }

    /// Asks once and takes the answer when it comes. Call it each frame Home is shown; `wake`
    /// is called on the thread when there is an answer to take.
    pub fn poll(&mut self, wake: impl FnOnce() + Send + 'static) {
        if !self.asked {
            self.asked = true;
            let (tx, rx) = channel();
            let own = self.own;
            let look = move || {
                let _ = tx.send(look(own, recent::place().as_deref()));
                wake();
            };
            if std::thread::Builder::new()
                .name("suite-apps".into())
                .spawn(look)
                .is_ok()
            {
                self.answer = Some(rx);
            }
        }
        match self.answer.as_ref().map(Receiver::try_recv) {
            Some(Ok(found)) => {
                self.found = found;
                self.answer = None;
            }
            Some(Err(TryRecvError::Disconnected)) => self.answer = None,
            Some(Err(TryRecvError::Empty)) | None => {}
        }
    }

    pub fn found(&self) -> &Found {
        &self.found
    }

    /// Opens the app at `index`, with nothing.
    ///
    /// # Errors
    /// The app's name and why the system could not start it.
    pub fn open(&self, index: usize) -> Result<(), String> {
        let Some((app, at)) = self.found.apps.get(index) else {
            return Ok(());
        };
        app.open(at, None)
            .map_err(|error| format!("{}: {error}", app.name))
    }

    /// Opens the file at `index` in its app.
    ///
    /// # Errors
    /// The app's name and why the system could not start it.
    pub fn open_file(&self, index: usize) -> Result<(), String> {
        let Some(file) = self.found.files.get(index) else {
            return Ok(());
        };
        let Some((app, at)) = self.found.apps.iter().find(|(app, _)| *app == file.app) else {
            return Ok(());
        };
        app.open(at, Some(&file.path))
            .map_err(|error| format!("{}: {error}", app.name))
    }

    /// Tells the other apps that `path` was opened or saved here, on a thread. A list that cannot
    /// be written is no reason to trouble anyone: the file itself is open.
    pub fn note(own: &'static str, path: PathBuf, at: u64) {
        let _ = std::thread::Builder::new()
            .name("suite-recent".into())
            .spawn(move || {
                if let (Some(place), true) = (recent::place(), path.is_absolute()) {
                    let app = own.into();
                    let _ = recent::note(&place, recent::Opened { app, path, at });
                }
            });
    }
}

fn look(own: &str, list: Option<&Path>) -> Found {
    let apps = ENGINEERING
        .into_iter()
        .filter(|app| app.id != own)
        .filter_map(|app| app.find().map(|at| (app, at)))
        .collect();
    with_files(apps, list)
}

/// The files of `list` that are there and whose app is one of `apps`.
fn with_files(apps: Vec<(App, PathBuf)>, list: Option<&Path>) -> Found {
    let files = list
        .map(recent::load)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|opened| {
            let (app, _) = apps.iter().find(|(app, _)| app.id == opened.app)?;
            opened.path.exists().then_some(File {
                app: *app,
                path: opened.path,
                at: opened.at,
            })
        })
        .take(MOST_FILES)
        .collect();
    Found { apps, files }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_files_that_are_there_of_apps_that_are_installed_are_listed() {
        let dir = std::env::temp_dir().join(format!("nodalia-suite-others-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let list = dir.join("recent.json");
        let (there, gone) = (dir.join("nozzle.vortia"), dir.join("gone.vortia"));
        std::fs::write(&there, "x").unwrap();
        let note = |app: &str, path: &PathBuf, at| {
            let (app, path) = (app.into(), path.clone());
            recent::note(&list, recent::Opened { app, path, at }).unwrap();
        };
        note("vortia", &gone, 5);
        note("abaco", &there, 5);
        note("vortia", &there, 6);
        let vortia = App::engineering("vortia").unwrap();
        let found = with_files(vec![(vortia, PathBuf::from("/opt/vortia"))], Some(&list));
        assert_eq!(
            found.files,
            [File {
                app: vortia,
                path: there,
                at: 6
            }]
        );
        assert!(with_files(Vec::new(), Some(&list)).files.is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_answer_is_taken_when_it_comes_and_asked_for_once() {
        let mut others = Others::new("forja");
        let (tx, rx) = channel();
        others.poll(move || tx.send(()).unwrap());
        rx.recv_timeout(std::time::Duration::from_secs(10)).unwrap();
        others.poll(|| panic!("asked twice"));
        assert!(others.answer.is_none());
        assert!(others.found().apps.iter().all(|(app, _)| app.id != "forja"));
        others.ask_again();
        assert!(!others.asked);
        // What is not there opens nothing and is no error.
        assert_eq!(Others::fixed("forja", Found::default()).open(3), Ok(()));
        assert_eq!(others.open_file(99), Ok(()));
    }
}
