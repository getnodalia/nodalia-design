// SPDX-License-Identifier: MIT
//! The "Show the loading banner" preference. It is a marker file named `no-splash` in the app's
//! settings folder: `main` reads it before the window and the app's own settings exist, and a
//! missing folder, an unreadable file or any other doubt means "show it" (the default).

use std::path::{Path, PathBuf};

/// The marker's name; present means the banner is off.
pub const MARKER: &str = "no-splash";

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
}
