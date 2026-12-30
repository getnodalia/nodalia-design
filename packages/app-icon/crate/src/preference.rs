// SPDX-License-Identifier: MIT
//! The choice, kept in a file named `app-icon` in the app's settings folder: `main` reads it before
//! the window and the app's own settings exist. No file, no folder or anything else in it means the
//! official icon.

use std::path::Path;

use crate::Style;

/// The file's name; it holds [`Style::key`].
pub const FILE: &str = "app-icon";

pub fn style(dir: Option<&Path>) -> Style {
    dir.and_then(|dir| std::fs::read_to_string(dir.join(FILE)).ok())
        .and_then(|text| Style::from_key(text.trim()))
        .unwrap_or_default()
}

/// Saves the choice. The official icon is saved as no file at all.
///
/// # Errors
/// When the settings folder cannot be written.
pub fn set_style(dir: &Path, style: Style) -> std::io::Result<()> {
    let file = dir.join(FILE);
    if style == Style::default() {
        return match std::fs::remove_file(file) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
    }
    std::fs::create_dir_all(dir)?;
    std::fs::write(file, style.key())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn the_choice_round_trips_and_a_damaged_file_means_the_official_icon() {
        let dir =
            std::env::temp_dir().join(format!("nodalia-app-icon-pref-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(style(None), Style::Face);
        assert_eq!(style(Some(&dir)), Style::Face);
        // Choosing the official icon where nothing was saved is not an error.
        set_style(&dir, Style::Face).unwrap();
        for chosen in Style::ALL {
            set_style(&dir, chosen).unwrap();
            assert_eq!(style(Some(&dir)), chosen);
        }
        for damaged in ["", "portrait", "\u{0}"] {
            std::fs::write(dir.join(FILE), damaged).unwrap();
            assert_eq!(style(Some(&dir)), Style::Face, "{damaged:?}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
