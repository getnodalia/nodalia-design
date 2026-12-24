// SPDX-License-Identifier: MIT
//! The app menu and the dock on Linux and the BSDs, which read an app's icon from its desktop entry.
//!
//! The package's own entry belongs to the system, so the choice goes in the person's folder, where
//! the desktop looks first:
//!
//! - If the person already has an entry there (the Nodalia Launcher writes one for each AppImage),
//!   only its `Icon` changes, and the one it had is kept in [`WAS`].
//! - If not, the system's entry is copied there and marked with [`COPY`]. The copy is made again at
//!   every start, so it follows the package's updates, and names the program in `TryExec`, so the
//!   desktop hides it once the package is gone.
//!
//! Going back to the official icon undoes either. An app that has no entry at all (run from a
//! folder), or whose entry is a link that something else manages, is left alone. Inside Flatpak the
//! person's folder is not the desktop's, so nothing is written there.

use std::io;
use std::path::{Path, PathBuf};

use crate::{AppIcon, Style};

/// The key that keeps the icon an entry had. Empty when it had none.
pub const WAS: &str = "X-Nodalia-Icon";
/// The key that marks an entry as a copy made here.
pub const COPY: &str = "X-Nodalia-Icon-Copy";

const GROUP: &str = "[Desktop Entry]";
/// Far more than any entry with every translation; a bigger file is not one.
const MAX_ENTRY: u64 = 1 << 20;

/// Where the desktop looks for entries.
#[derive(Clone, Debug)]
pub struct Dirs {
    /// The person's data folder, `$XDG_DATA_HOME`.
    pub home: PathBuf,
    /// The system's, `$XDG_DATA_DIRS`, first the one that wins.
    pub system: Vec<PathBuf>,
}

impl Dirs {
    /// The desktop's folders, or `None` inside a sandbox or with no home folder.
    pub fn from_env() -> Option<Self> {
        if Path::new("/.flatpak-info").exists() {
            return None;
        }
        // The specification ignores relative paths.
        let absolute = |path: PathBuf| path.is_absolute().then_some(path);
        let var = |name| std::env::var_os(name).filter(|value| !value.is_empty());
        let home = var("XDG_DATA_HOME")
            .and_then(|dir| absolute(dir.into()))
            .or_else(|| absolute(PathBuf::from(var("HOME")?).join(".local/share")))?;
        let system = var("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into());
        let system = std::env::split_paths(&system)
            .filter_map(absolute)
            .filter(|dir| *dir != home)
            .collect();
        Some(Self { home, system })
    }
}

/// Shows `style` in the app menu and the dock. Returns whether the desktop has an entry for the app.
///
/// # Errors
/// When the person's folder cannot be read or written.
pub fn show(dirs: &Dirs, icon: &AppIcon, style: Style) -> io::Result<bool> {
    let name = format!("{}.desktop", icon.app_id);
    let own = dirs.home.join("applications").join(&name);
    let mut entry = match std::fs::symlink_metadata(&own) {
        Ok(meta) if !meta.is_file() => return Ok(false),
        Ok(_) => Some(read(&own)?),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    let from_system = || {
        let folders = dirs.system.iter();
        folders
            .filter_map(|dir| read(&dir.join("applications").join(&name)).ok())
            .next()
    };

    let copy = entry
        .as_deref()
        .is_some_and(|text| value(text, COPY).is_some());
    if copy {
        entry = None;
    }
    let drawing = |style: Style| {
        let file = format!("{}-{}.png", icon.id, style.key());
        dirs.home.join("nodalia/app-icons").join(file)
    };
    // Entries this function did not touch, for an app with the official icon, stay untouched.
    if style == Style::default() {
        if copy {
            std::fs::remove_file(&own)?;
        } else if let Some(restored) = entry.as_deref().and_then(without_icon) {
            write(&own, restored.as_bytes())?;
        }
        for style in Style::ALL {
            let _ = std::fs::remove_file(drawing(style));
        }
        return Ok(entry.is_some() || from_system().is_some());
    }

    let source = match entry {
        Some(text) => text,
        None => match from_system() {
            Some(text) => marked_as_copy(&text),
            None => {
                // The package this copy came from is gone.
                if copy {
                    std::fs::remove_file(&own)?;
                }
                return Ok(false);
            }
        },
    };
    let file = drawing(style);
    let path = file
        .to_str()
        .filter(|path| !path.contains(char::is_control));
    let path = path.ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    let Some(text) = with_icon(&source, path) else {
        return Ok(false);
    };
    let picture = icon
        .desktop_png(style)
        .ok_or_else(|| io::Error::other("the icon could not be drawn"))?;
    write(&file, &picture)?;
    write(&own, text.as_bytes())?;
    Ok(true)
}

fn read(path: &Path) -> io::Result<String> {
    if std::fs::metadata(path)?.len() > MAX_ENTRY {
        return Err(io::ErrorKind::InvalidData.into());
    }
    std::fs::read_to_string(path)
}

/// Replaces the file in one step, so the desktop never reads half of it, and only if it changes, so
/// the desktop does not reload its menu at every start.
fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if std::fs::read(path).is_ok_and(|now| now == bytes) {
        return Ok(());
    }
    let dir = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    std::fs::create_dir_all(dir)?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let new = dir.join(format!(".{name}.{}.new", std::process::id()));
    std::fs::write(&new, bytes)
        .and_then(|()| std::fs::rename(&new, path))
        .inspect_err(|_| {
            let _ = std::fs::remove_file(&new);
        })
}

/// The lines of the entry's main group with whether each belongs to it, and each line's key.
fn lines(text: &str) -> impl Iterator<Item = (bool, &str, &str)> {
    let mut inside = false;
    text.lines().map(move |line| {
        let heading = line.trim_end();
        if heading.starts_with('[') {
            inside = heading == GROUP;
            return (false, "", line);
        }
        (inside, line.split('=').next().unwrap_or("").trim(), line)
    })
}

fn value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let line = lines(text).find(|(inside, k, _)| *inside && *k == key)?.2;
    Some(line.split_once('=')?.1.trim())
}

/// The entry with these lines right under its heading and without the keys they replace.
fn rewritten(text: &str, drop: &[&str], add: &[String]) -> Option<String> {
    let mut out = String::with_capacity(text.len() + 256);
    let mut found = false;
    for (inside, key, line) in lines(text) {
        if inside && drop.contains(&key) {
            continue;
        }
        out.push_str(line);
        out.push('\n');
        if !found && line.trim_end() == GROUP {
            found = true;
            for line in add {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    found.then_some(out)
}

/// The entry showing the picture at `path`, remembering the icon it had. `None` if it is no entry.
fn with_icon(text: &str, path: &str) -> Option<String> {
    let was = value(text, WAS).or(value(text, "Icon")).unwrap_or("");
    let add = [
        format!("Icon={}", path.replace('\\', "\\\\")),
        format!("{WAS}={was}"),
    ];
    rewritten(text, &["Icon", WAS], &add)
}

/// The entry with the icon it had, or `None` if [`with_icon`] never changed it.
fn without_icon(text: &str) -> Option<String> {
    let add = match value(text, WAS)? {
        "" => vec![],
        was => vec![format!("Icon={was}")],
    };
    rewritten(text, &["Icon", WAS], &add)
}

fn marked_as_copy(text: &str) -> String {
    let mut add = vec![format!("{COPY}=true")];
    if value(text, "TryExec").is_none() {
        add.extend(
            value(text, "Exec")
                .and_then(program)
                .map(|p| format!("TryExec={p}")),
        );
    }
    rewritten(text, &[COPY], &add).unwrap_or_default()
}

/// The program an `Exec` line runs. `None` for one that needs unescaping.
fn program(exec: &str) -> Option<&str> {
    let program = match exec.strip_prefix('"') {
        Some(quoted) => quoted.split('"').next(),
        None => exec.split_whitespace().next(),
    }?;
    (!program.is_empty() && !program.contains('\\')).then_some(program)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::apps::LIENZO;
    use crate::Pixels;

    const ENTRY: &str = "[Desktop Entry]\nType=Application\nName=Lienzo\nExec=lienzo %F\n\
        Icon=dev.danielmiguelt.Lienzo\nActions=new;\n\n[Desktop Action new]\nName=New\n\
        Icon=document-new\nExec=lienzo --new\n";
    const NAME: &str = "applications/dev.danielmiguelt.Lienzo.desktop";

    fn dirs(name: &str) -> Dirs {
        let root =
            std::env::temp_dir().join(format!("nodalia-app-icon-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dirs = Dirs {
            home: root.join("home"),
            system: vec![root.join("local"), root.join("usr")],
        };
        for dir in dirs.system.iter().chain([&dirs.home]) {
            std::fs::create_dir_all(dir.join("applications")).unwrap();
        }
        dirs
    }

    fn done(dirs: &Dirs) {
        let _ = std::fs::remove_dir_all(dirs.home.parent().unwrap());
    }

    fn own(dirs: &Dirs) -> String {
        std::fs::read_to_string(dirs.home.join(NAME)).unwrap()
    }

    #[test]
    fn a_packaged_app_gets_a_copy_and_loses_it_on_the_way_back() {
        let dirs = dirs("package");
        std::fs::write(dirs.system[1].join(NAME), ENTRY).unwrap();

        assert!(show(&dirs, &LIENZO, Style::Work).unwrap());
        let text = own(&dirs);
        let icon = value(&text, "Icon").unwrap();
        let drawn = Pixels::decode(&std::fs::read(icon).unwrap()).unwrap();
        assert_eq!(drawn, LIENZO.desktop_pixels(Style::Work).unwrap());
        assert_eq!(value(&text, WAS), Some("dev.danielmiguelt.Lienzo"));
        assert_eq!(value(&text, "TryExec"), Some("lienzo"));
        assert_eq!(value(&text, "Name"), Some("Lienzo"));
        // The actions' own icons are not the app's.
        assert!(
            text.contains("[Desktop Action new]\nName=New\nIcon=document-new\n"),
            "{text}"
        );

        // The next start after an update of the package.
        let newer = ENTRY.replace("lienzo %F", "/opt/lienzo/lienzo %F");
        std::fs::write(dirs.system[1].join(NAME), newer).unwrap();
        assert!(show(&dirs, &LIENZO, Style::Piece).unwrap());
        let text = own(&dirs);
        assert_eq!(value(&text, "Exec"), Some("/opt/lienzo/lienzo %F"));
        assert!(value(&text, "Icon")
            .unwrap()
            .ends_with("nodalia/app-icons/lienzo-piece.png"));

        assert!(show(&dirs, &LIENZO, Style::Face).unwrap());
        assert!(!dirs.home.join(NAME).exists());
        assert_eq!(
            std::fs::read_dir(dirs.home.join("nodalia/app-icons"))
                .unwrap()
                .count(),
            0
        );
        done(&dirs);
    }

    #[test]
    fn an_entry_the_person_already_had_only_changes_its_icon_and_comes_back_the_same() {
        let dirs = dirs("launcher");
        let launcher = format!("{ENTRY}\nX-Nodalia-Launcher=true\n");
        // The Launcher's mark sits in the main group in its own files.
        let launcher =
            launcher.replacen("Name=Lienzo\n", "Name=Lienzo\nX-Nodalia-Launcher=true\n", 1);
        std::fs::write(dirs.home.join(NAME), &launcher).unwrap();
        std::fs::write(
            dirs.system[1].join(NAME),
            ENTRY.replace("Name=Lienzo", "Name=Other"),
        )
        .unwrap();

        for style in [Style::Work, Style::Piece, Style::Piece] {
            assert!(show(&dirs, &LIENZO, style).unwrap());
            let text = own(&dirs);
            assert_eq!(value(&text, "Name"), Some("Lienzo"));
            assert_eq!(value(&text, "X-Nodalia-Launcher"), Some("true"));
            assert_eq!(value(&text, WAS), Some("dev.danielmiguelt.Lienzo"));
            assert_eq!(value(&text, COPY), None);
        }
        assert!(show(&dirs, &LIENZO, Style::Face).unwrap());
        let sorted = |text: &str| {
            let mut lines: Vec<_> = text.lines().map(str::to_owned).collect();
            lines.sort();
            lines
        };
        assert_eq!(sorted(&own(&dirs)), sorted(&launcher));
        done(&dirs);
    }

    #[test]
    fn the_official_icon_leaves_everything_as_it_was() {
        let dirs = dirs("untouched");
        assert!(!show(&dirs, &LIENZO, Style::Face).unwrap());
        assert!(!dirs.home.join("nodalia").exists());
        std::fs::write(dirs.home.join(NAME), ENTRY).unwrap();
        assert!(show(&dirs, &LIENZO, Style::Face).unwrap());
        assert_eq!(own(&dirs), ENTRY);
        done(&dirs);
    }

    #[test]
    fn an_app_with_no_entry_gets_none_and_a_copy_does_not_outlive_its_package() {
        let dirs = dirs("none");
        assert!(!show(&dirs, &LIENZO, Style::Work).unwrap());
        assert!(!dirs.home.join(NAME).exists());

        let package = dirs.system[0].join(NAME);
        std::fs::write(&package, ENTRY).unwrap();
        assert!(show(&dirs, &LIENZO, Style::Work).unwrap());
        std::fs::remove_file(package).unwrap();
        assert!(!show(&dirs, &LIENZO, Style::Work).unwrap());
        assert!(!dirs.home.join(NAME).exists());
        done(&dirs);
    }

    #[test]
    fn an_entry_managed_by_something_else_is_left_alone() {
        let dirs = dirs("link");
        let real = dirs.system[1].join(NAME);
        std::fs::write(&real, ENTRY).unwrap();
        std::os::unix::fs::symlink(&real, dirs.home.join(NAME)).unwrap();
        assert!(!show(&dirs, &LIENZO, Style::Work).unwrap());
        assert_eq!(std::fs::read_to_string(&real).unwrap(), ENTRY);
        assert!(dirs.home.join(NAME).is_symlink());
        done(&dirs);
    }

    #[test]
    fn odd_entries_do_no_harm() {
        assert_eq!(with_icon("", "/i.png"), None);
        assert_eq!(with_icon("Icon=x\n", "/i.png"), None);
        // No icon before: none after.
        let bare = "# a comment\n[Desktop Entry]\nName=A\n";
        let shown = with_icon(bare, "/a\\b.png").unwrap();
        assert_eq!(value(&shown, "Icon"), Some("/a\\\\b.png"));
        assert_eq!(without_icon(&shown).unwrap(), bare);
        assert_eq!(without_icon(bare), None);
        assert_eq!(program("\"/opt/my app/run\" --x"), Some("/opt/my app/run"));
        assert_eq!(program("\"/opt/a\\\\b\""), None);
        assert_eq!(program(""), None);
    }
}
