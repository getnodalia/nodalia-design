// SPDX-License-Identifier: MIT
//! The banner's two preferences: whether it is shown, and how long it stays at least.
//!
//! "Show the loading banner" is a marker file named `no-splash` in the app's
//! settings folder: `main` reads it before the window and the app's own settings exist, and a
//! missing folder, an unreadable file or any other doubt means "show it" (the default). Apps with a
//! settings file of their own may keep that switch there instead.
//!
//! The time on screen is a number of seconds in a file named `splash-stay`, one of [`STAYS`]. The
//! wording of the choice, in every language, is in [`crate::texts`].

use std::path::{Path, PathBuf};
use std::time::Duration;

/// The marker's name; present means the banner is off.
pub const MARKER: &str = "no-splash";

/// The seconds Preferences offers to keep the banner at least; 0 means until the app is ready.
pub const STAYS: [u64; 5] = [0, 1, 2, 3, 5];
const STAY: &str = "splash-stay";

/// How many seconds the banner stays at least. Anything but one of [`STAYS`] is 0, so a damaged
/// file never holds the app back.
pub fn stay(dir: Option<&Path>) -> u64 {
    dir.and_then(|dir| std::fs::read_to_string(dir.join(STAY)).ok())
        .and_then(|text| text.trim().parse().ok())
        .filter(|seconds| STAYS.contains(seconds))
        .unwrap_or(0)
}

/// [`stay`] as a duration, for [`crate::Splash::with_min_visible`].
pub fn min_visible(dir: Option<&Path>) -> Duration {
    crate::MIN_VISIBLE.max(Duration::from_secs(stay(dir)))
}

/// Saves how long the banner stays. A value that is not in [`STAYS`] is refused.
pub fn set_stay(dir: &Path, seconds: u64) -> std::io::Result<()> {
    if !STAYS.contains(&seconds) {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    std::fs::create_dir_all(dir)?;
    std::fs::write(dir.join(STAY), seconds.to_string())
}

fn marker(dir: &Path) -> PathBuf {
    dir.join(MARKER)
}

/// Whether the banner should be shown. `None` (no settings folder) shows it.
pub fn enabled(dir: Option<&Path>) -> bool {
    dir.is_none_or(|dir| !marker(dir).exists())
}

/// Turns the banner on or off. Errors (a read-only folder) are returned for the Preferences page to
/// report; the in-memory choice of the app stays whatever it was.
pub fn set_enabled(dir: &Path, on: bool) -> std::io::Result<()> {
    let marker = marker(dir);
    if on {
        match std::fs::remove_file(&marker) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    } else {
        std::fs::create_dir_all(dir)?;
        std::fs::write(
            marker,
            b"The loading banner is switched off in Preferences.\n",
        )
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("nodalia-splash-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn on_by_default_and_without_a_folder() {
        assert!(enabled(None));
        assert!(enabled(Some(&scratch("default"))));
    }

    #[test]
    fn switching_off_and_on_round_trips() {
        let dir = scratch("round");
        set_enabled(&dir, false).unwrap();
        assert!(!enabled(Some(&dir)));
        set_enabled(&dir, true).unwrap();
        assert!(enabled(Some(&dir)));
        // Turning on twice is not an error.
        set_enabled(&dir, true).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_time_on_screen_is_one_of_the_choices() {
        let dir = scratch("stay");
        assert_eq!(stay(Some(&dir)), 0);
        assert_eq!(min_visible(None), crate::MIN_VISIBLE);
        set_stay(&dir, 3).unwrap();
        assert_eq!(min_visible(Some(&dir)), Duration::from_secs(3));
        assert!(set_stay(&dir, 3600).is_err());
        for damaged in ["3600", "-1", "", "three"] {
            std::fs::write(dir.join(STAY), damaged).unwrap();
            assert_eq!(stay(Some(&dir)), 0, "{damaged:?}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
