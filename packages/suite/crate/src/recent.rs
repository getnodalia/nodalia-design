// SPDX-License-Identifier: MIT
//! The files the Nodalia apps opened last, in one small file they share, so that Home can show the
//! suite's beside its own. Names and dates only, kept on this computer.

use std::io::{self, Read as _};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The most files that are kept.
pub const MOST: usize = 60;
/// A list larger than this was not written by us.
const LARGEST: u64 = 1024 * 1024;

/// A file an app opened or saved.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Opened {
    /// The app's machine name, such as `forja`.
    pub app: String,
    pub path: PathBuf,
    /// Seconds since 1970.
    pub at: u64,
}

/// Where the list is, or `None` on a system with no folder for it.
pub fn place() -> Option<PathBuf> {
    let set = |name: &str| {
        std::env::var_os(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    };
    let data = if cfg!(windows) {
        set("LOCALAPPDATA")
    } else if cfg!(target_os = "macos") {
        set("HOME").map(|home| home.join("Library/Application Support"))
    } else {
        set("XDG_DATA_HOME").or_else(|| set("HOME").map(|home| home.join(".local/share")))
    }?;
    Some(data.join("nodalia").join("recent.json"))
}

/// The list at `place`, newest first. A list that is missing or damaged is empty.
pub fn load(place: &Path) -> Vec<Opened> {
    let mut text = String::new();
    let read =
        std::fs::File::open(place).and_then(|file| file.take(LARGEST).read_to_string(&mut text));
    if read.is_err() {
        return Vec::new();
    }
    let mut list: Vec<Opened> = serde_json::from_str(&text).unwrap_or_default();
    list.sort_by_key(|file| std::cmp::Reverse(file.at));
    list.truncate(MOST);
    list
}

/// Puts `opened` first in the list at `place`, once.
///
/// # Errors
/// When the list cannot be written.
pub fn note(place: &Path, opened: Opened) -> io::Result<()> {
    let mut list = load(place);
    list.retain(|other| other.path != opened.path);
    list.insert(0, opened);
    list.truncate(MOST);
    write(place, &list)
}

/// Takes `path` off the list at `place`.
///
/// # Errors
/// When the list cannot be written.
pub fn forget(place: &Path, path: &Path) -> io::Result<()> {
    let mut list = load(place);
    let before = list.len();
    list.retain(|other| other.path != path);
    if list.len() == before {
        return Ok(());
    }
    write(place, &list)
}

/// Whole, then renamed over the old one: another app may be reading it.
fn write(place: &Path, list: &[Opened]) -> io::Result<()> {
    let folder = place.parent().ok_or(io::ErrorKind::InvalidInput)?;
    std::fs::create_dir_all(folder)?;
    let whole = folder.join(format!("recent.{}.tmp", std::process::id()));
    std::fs::write(&whole, serde_json::to_vec(list)?)?;
    std::fs::rename(&whole, place).inspect_err(|_| {
        let _ = std::fs::remove_file(&whole);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opened(app: &str, path: &str, at: u64) -> Opened {
        Opened {
            app: app.into(),
            path: path.into(),
            at,
        }
    }

    #[test]
    fn a_file_opened_again_moves_to_the_front() {
        let place = crate::folder("recent").join("nodalia/recent.json");
        assert!(load(&place).is_empty());
        note(&place, opened("forja", "/a.dwg", 1)).unwrap();
        note(&place, opened("vortia", "/b.vortia", 2)).unwrap();
        note(&place, opened("forja", "/a.dwg", 3)).unwrap();
        assert_eq!(
            load(&place),
            [
                opened("forja", "/a.dwg", 3),
                opened("vortia", "/b.vortia", 2)
            ]
        );
        forget(&place, Path::new("/a.dwg")).unwrap();
        assert_eq!(load(&place), [opened("vortia", "/b.vortia", 2)]);
        let left: Vec<_> = std::fs::read_dir(place.parent().unwrap())
            .unwrap()
            .flatten()
            .map(|file| file.file_name())
            .collect();
        assert_eq!(left, ["recent.json"], "nothing half written stays");
    }

    #[test]
    fn a_long_or_damaged_list_does_no_harm() {
        let place = crate::folder("damaged").join("recent.json");
        for at in 0..(MOST as u64 + 5) {
            note(&place, opened("torno", &format!("/{at}.torno"), at)).unwrap();
        }
        let list = load(&place);
        assert_eq!(
            (list.len(), list.first().map(|first| first.at)),
            (MOST, Some(MOST as u64 + 4))
        );
        std::fs::write(&place, "[{\"app\":").unwrap();
        assert!(load(&place).is_empty());
        note(&place, opened("torno", "/x.torno", 9)).unwrap();
        assert_eq!(load(&place).len(), 1);
    }
}
