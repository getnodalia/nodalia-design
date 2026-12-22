// SPDX-License-Identifier: MIT
//! What the banner does with the app's settings folder: how long the person wants it on screen, a
//! note of launches that never finished, so the next one can offer the default settings, and how
//! long the last launches took.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Counts the launches that were started and not finished yet.
const PENDING: &str = "start-pending";
/// One line per launch: version, milliseconds to the banner, milliseconds to the app.
const TIMES: &str = "start-times";
/// What a settings file set aside by a reset is called: its name with this added.
pub const RESET_SUFFIX: &str = ".before-reset";
/// Unfinished launches in a row before the banner asks. One can be a power cut or a forced quit.
const ASK_AFTER: u32 = 2;
/// Launches kept in the times file.
const KEPT: usize = 20;

/// The app's settings folder as the banner uses it. See [`crate::Splash::with_home`].
#[derive(Clone, Debug)]
pub(crate) struct Home {
    dir: PathBuf,
    settings: Vec<String>,
}

/// How long one launch took.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartTime {
    pub version: String,
    /// From creating the window to the banner's first frame.
    pub banner: Duration,
    /// From creating the window to the app taking over.
    pub app: Duration,
}

/// The last launches with a banner, oldest first. Unreadable lines are skipped.
pub fn start_times(dir: &Path) -> Vec<StartTime> {
    let text = std::fs::read_to_string(dir.join(TIMES)).unwrap_or_default();
    let parse = |line: &str| {
        let mut parts = line.split('\t');
        let version = parts.next()?.to_owned();
        let mut ms = || parts.next()?.parse().ok().map(Duration::from_millis);
        Some(StartTime {
            version,
            banner: ms()?,
            app: ms()?,
        })
    };
    text.lines().filter_map(parse).collect()
}

impl Home {
    /// `settings` are file names inside `dir`; anything that is not a plain name is left out.
    pub(crate) fn new(dir: PathBuf, settings: &[&str]) -> Self {
        let plain = |name: &&&str| {
            Path::new(name)
                .file_name()
                .is_some_and(|file| file == **name)
        };
        let settings = settings
            .iter()
            .filter(plain)
            .map(|s| (*s).to_owned())
            .collect();
        Self { dir, settings }
    }

    /// Notes that a launch begins, and answers whether the ones before it kept failing and there are
    /// settings to put aside. A folder that cannot be written just never asks.
    pub(crate) fn begin(&self) -> bool {
        let file = self.dir.join(PENDING);
        let before = std::fs::read_to_string(&file)
            .ok()
            .and_then(|n| n.trim().parse::<u32>().ok())
            .unwrap_or(0);
        if self.dir.is_dir() {
            let _ = std::fs::write(&file, before.saturating_add(1).to_string());
        }
        before >= ASK_AFTER && self.settings.iter().any(|s| self.dir.join(s).is_file())
    }

    /// The app is up and answering, or was closed in good order.
    pub(crate) fn finished(&self) {
        let _ = std::fs::remove_file(self.dir.join(PENDING));
    }

    /// Puts the settings files aside under [`RESET_SUFFIX`], so the next launch starts from the
    /// defaults and nothing is lost.
    pub(crate) fn reset_settings(&self) -> std::io::Result<()> {
        for name in &self.settings {
            let copy = self.dir.join(format!("{name}{RESET_SUFFIX}"));
            match std::fs::rename(self.dir.join(name), copy) {
                Err(e) if e.kind() != ErrorKind::NotFound => return Err(e),
                _ => {}
            }
        }
        self.finished();
        Ok(())
    }

    pub(crate) fn record(&self, version: &str, banner: Duration, app: Duration) {
        if !self.dir.is_dir() {
            return;
        }
        let mut times = start_times(&self.dir);
        times.push(StartTime {
            version: version.replace(['\t', '\n', '\r'], " "),
            banner,
            app,
        });
        let first = times.len().saturating_sub(KEPT);
        let text: String = times
            .iter()
            .skip(first)
            .map(|t| {
                format!(
                    "{}\t{}\t{}\n",
                    t.version,
                    t.banner.as_millis(),
                    t.app.as_millis()
                )
            })
            .collect();
        let _ = std::fs::write(self.dir.join(TIMES), text);
    }
}

/// Starts the app again with the same arguments, for after a reset. Inside an AppImage the file to
/// start is the image, not the program in its mount, which goes away with this process.
pub(crate) fn relaunch() -> std::io::Result<()> {
    let program = match std::env::var_os("APPIMAGE") {
        Some(image) => PathBuf::from(image),
        None => std::env::current_exe()?,
    };
    std::process::Command::new(program)
        .args(std::env::args_os().skip(1))
        .spawn()
        .map(|_| ())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("nodalia-home-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn asks_only_after_two_launches_that_never_finished() {
        let dir = scratch("ask");
        std::fs::write(dir.join("prefs.json"), "{}").unwrap();
        let home = Home::new(dir.clone(), &["prefs.json"]);
        assert!(!home.begin(), "first launch");
        assert!(!home.begin(), "one failure can be a forced quit");
        assert!(home.begin(), "two in a row");
        home.finished();
        assert!(!home.begin(), "a good launch clears the count");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn never_asks_without_settings_or_without_a_folder() {
        let dir = scratch("nothing");
        let home = Home::new(dir.clone(), &["prefs.json"]);
        for _ in 0..4 {
            assert!(!home.begin());
        }
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!home.begin());
        assert!(!dir.exists(), "the banner does not create the folder");
    }

    #[test]
    fn a_reset_keeps_the_old_settings_as_a_copy() {
        let dir = scratch("reset");
        std::fs::write(dir.join("prefs.json"), "mine").unwrap();
        let home = Home::new(dir.clone(), &["prefs.json", "missing.json", "../outside"]);
        assert_eq!(home.settings, ["prefs.json", "missing.json"]);
        home.begin();
        home.reset_settings().unwrap();
        assert!(!dir.join("prefs.json").exists());
        let copy = std::fs::read_to_string(dir.join("prefs.json.before-reset")).unwrap();
        assert_eq!(copy, "mine");
        assert!(!dir.join(PENDING).exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn keeps_the_last_launches_and_skips_damaged_lines() {
        let dir = scratch("times");
        std::fs::write(dir.join(TIMES), "rubbish\n1.0\tx\t3\n").unwrap();
        let home = Home::new(dir.clone(), &[]);
        for n in 0..30 {
            home.record("1.0", Duration::from_millis(n), Duration::from_millis(500));
        }
        let times = start_times(&dir);
        assert_eq!(times.len(), KEPT);
        assert_eq!(times.last().unwrap().banner, Duration::from_millis(29));
        let _ = std::fs::remove_dir_all(dir);
    }
}
