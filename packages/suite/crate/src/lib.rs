// SPDX-License-Identifier: MIT
//! What the apps of a Nodalia suite know of each other: which are installed, how to open one (with
//! a file or without), and the files each opened last. Everything stays on this computer.
//!
//! Home in every app of a suite lists the others ([`ENGINEERING`]) and the suite's recent files
//! ([`recent`]).

pub mod others;
pub mod recent;

use std::path::{Path, PathBuf};

/// One app: its machine name, the name people see and the name of its bundle and folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct App {
    /// The binary, package and icon name, such as `abaco`.
    pub id: &'static str,
    /// Such as `Ábaco`.
    pub name: &'static str,
    /// The name without accents that installers use, such as `Abaco`.
    pub folder: &'static str,
}

const fn app(id: &'static str, name: &'static str, folder: &'static str) -> App {
    App { id, name, folder }
}

/// The Engineering suite, in the order its apps list it.
pub const ENGINEERING: [App; 6] = [
    app("torno", "Torno", "Torno"),
    app("forja", "Forja", "Forja"),
    app("vortia", "Vortia", "Vortia"),
    app("abaco", "Ábaco", "Abaco"),
    app("circuito", "Circuito", "Circuito"),
    app("codigo", "Código", "Codigo"),
];

impl App {
    /// The app of the Engineering suite called `id`.
    pub fn engineering(id: &str) -> Option<Self> {
        ENGINEERING.into_iter().find(|app| app.id == id)
    }

    /// The id of its windows and its desktop entry, such as `dev.danielmiguelt.Abaco`.
    pub fn app_id(&self) -> String {
        format!("dev.danielmiguelt.{}", self.folder)
    }

    /// Where the app is, or `None` when it is not installed. It looks at the disk: ask once when
    /// Home opens, off the window's thread.
    pub fn find(&self) -> Option<PathBuf> {
        system::find(self)
    }

    /// Opens the app found at `at`, with `file` if there is one.
    ///
    /// # Errors
    /// When the system cannot start it.
    pub fn open(&self, at: &Path, file: Option<&Path>) -> std::io::Result<()> {
        let mut child = system::command(at, file).spawn()?;
        // Nobody waits for the app, but a finished child has to be collected.
        std::thread::Builder::new()
            .name("nodalia-suite".to_owned())
            .spawn(move || drop(child.wait()))
            .map(drop)
    }
}

#[cfg(any(target_os = "macos", windows, test))]
fn first_there(places: impl IntoIterator<Item = PathBuf>) -> Option<PathBuf> {
    places.into_iter().find(|place| place.exists())
}

/// macOS: `<App>.app` in the system's and the person's Applications.
#[cfg(target_os = "macos")]
mod system {
    use super::{first_there, App};
    use std::path::{Path, PathBuf};
    use std::process::Command;

    pub fn find(app: &App) -> Option<PathBuf> {
        let bundle = format!("{}.app", app.folder);
        let own = std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Applications"));
        first_there(
            [Some(PathBuf::from("/Applications")), own]
                .into_iter()
                .flatten()
                .map(|folder| folder.join(&bundle)),
        )
    }

    pub fn command(at: &Path, file: Option<&Path>) -> Command {
        let mut command = Command::new("open");
        command.arg("-a").arg(at).args(file);
        command
    }
}

/// Windows: `<App>\<app>.exe` in Program Files or in the person's Programs.
#[cfg(windows)]
mod system {
    use super::{first_there, App};
    use std::path::{Path, PathBuf};
    use std::process::Command;

    pub fn find(app: &App) -> Option<PathBuf> {
        let system = std::env::var_os("ProgramFiles").map(PathBuf::from);
        let own =
            std::env::var_os("LOCALAPPDATA").map(|local| PathBuf::from(local).join("Programs"));
        let exe = format!("{}.exe", app.id);
        first_there(
            [own, system]
                .into_iter()
                .flatten()
                .flat_map(|root| [app.name, app.folder].map(|folder| root.join(folder).join(&exe))),
        )
    }

    pub fn command(at: &Path, file: Option<&Path>) -> Command {
        let mut command = Command::new(at);
        command.args(file);
        command
    }
}

/// Linux and the BSDs: the desktop entry the package or the Launcher installed, a program on the
/// path, or an AppImage in one of the folders people keep them in.
#[cfg(all(unix, not(target_os = "macos")))]
mod system {
    use super::App;
    use std::ffi::OsString;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    /// What an AppImage sets for itself and would break another program.
    const APPIMAGE: [&str; 9] = [
        "LD_LIBRARY_PATH",
        "LD_PRELOAD",
        "APPDIR",
        "APPIMAGE",
        "ARGV0",
        "OWD",
        "GDK_PIXBUF_MODULE_FILE",
        "GIO_MODULE_DIR",
        "GTK_PATH",
    ];

    pub fn find(app: &App) -> Option<PathBuf> {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        let path: Vec<PathBuf> = std::env::var_os("PATH")
            .map(|path| std::env::split_paths(&path).collect())
            .unwrap_or_default();
        find_in(app, home.as_deref(), &data_folders(home.as_deref()), &path)
    }

    fn data_folders(home: Option<&Path>) -> Vec<PathBuf> {
        let own = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| home.map(|home| home.join(".local/share")));
        let shared = std::env::var_os("XDG_DATA_DIRS")
            .filter(|dirs| !dirs.is_empty())
            .unwrap_or_else(|| OsString::from("/usr/local/share:/usr/share"));
        own.into_iter()
            .chain(std::env::split_paths(&shared))
            .collect()
    }

    pub fn find_in(
        app: &App,
        home: Option<&Path>,
        data: &[PathBuf],
        path: &[PathBuf],
    ) -> Option<PathBuf> {
        let on_path = |program: &str| {
            path.iter()
                .map(|folder| folder.join(program))
                .find(|place| place.is_file())
        };
        let entry = format!("applications/{}.desktop", app.app_id());
        let from_entry = data
            .iter()
            .filter_map(|folder| std::fs::read_to_string(folder.join(&entry)).ok())
            .find_map(|text| {
                let program = exec_program(&text)?;
                if program.contains('/') {
                    Some(PathBuf::from(program)).filter(|place| place.is_file())
                } else {
                    on_path(&program)
                }
            });
        from_entry
            .or_else(|| on_path(app.id))
            .or_else(|| appimage(app, home?))
    }

    /// The program of a desktop entry's `Exec` line, its quotes and escapes undone.
    pub fn exec_program(entry: &str) -> Option<String> {
        let line = entry
            .lines()
            .map(str::trim)
            .find_map(|line| line.strip_prefix("Exec")?.trim_start().strip_prefix('='))?
            .trim();
        let Some(quoted) = line.strip_prefix('"') else {
            return line.split_whitespace().next().map(str::to_owned);
        };
        let mut program = String::new();
        let mut letters = quoted.chars();
        while let Some(letter) = letters.next() {
            match letter {
                '"' => return Some(program),
                '\\' => program.extend(letters.next()),
                other => program.push(other),
            }
        }
        None
    }

    /// The newest by name among `torno-*.AppImage` and `torno.AppImage`.
    fn appimage(app: &App, home: &Path) -> Option<PathBuf> {
        ["Applications", "AppImages", ".local/bin"]
            .iter()
            .find_map(|folder| {
                let files = std::fs::read_dir(home.join(folder)).ok()?;
                files
                    .flatten()
                    .map(|file| file.path())
                    .filter(|path| {
                        let name = path
                            .file_name()
                            .map(|name| name.to_string_lossy().to_lowercase())
                            .unwrap_or_default();
                        name.strip_suffix(".appimage").is_some_and(|stem| {
                            stem == app.id
                                || stem
                                    .strip_prefix(app.id)
                                    .is_some_and(|rest| rest.starts_with('-'))
                        })
                    })
                    .max()
            })
    }

    pub fn command(at: &Path, file: Option<&Path>) -> Command {
        let mut command = Command::new(at);
        command.args(file);
        if std::env::var_os("APPIMAGE").is_some() {
            for name in APPIMAGE {
                command.env_remove(name);
            }
        }
        command
    }
}

#[cfg(not(any(unix, windows)))]
mod system {
    use super::App;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    pub fn find(_: &App) -> Option<PathBuf> {
        None
    }

    pub fn command(at: &Path, _: Option<&Path>) -> Command {
        Command::new(at)
    }
}

#[cfg(test)]
pub(crate) fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("nodalia-suite-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a temporary folder");
    folder
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_suite_names_each_app_once() {
        for app in ENGINEERING {
            assert_eq!(App::engineering(app.id), Some(app));
            assert!(app.folder.is_ascii() && app.id.is_ascii(), "{app:?}");
        }
        assert_eq!(
            App::engineering("abaco").map(|app| app.app_id()).as_deref(),
            Some("dev.danielmiguelt.Abaco")
        );
        assert_eq!(App::engineering("lienzo"), None);
    }

    #[test]
    fn the_first_place_that_is_there_wins() {
        let root = folder("places");
        assert_eq!(first_there([root.join("no"), root.clone()]), Some(root));
        assert_eq!(first_there([PathBuf::from("/nowhere/at/all")]), None);
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn a_program_comes_from_its_entry_then_the_path_then_an_appimage() {
        let root = folder("find");
        let (home, data, bin) = (root.join("home"), root.join("share"), root.join("bin"));
        for folder in [
            home.join("Applications"),
            data.join("applications"),
            bin.clone(),
        ] {
            std::fs::create_dir_all(folder).unwrap();
        }
        let forja = App::engineering("forja").unwrap();
        let find = || {
            system::find_in(
                &forja,
                Some(&home),
                std::slice::from_ref(&data),
                std::slice::from_ref(&bin),
            )
        };
        assert_eq!(find(), None);

        for name in [
            "forja-0.9.0-linux-x86_64.AppImage",
            "forja-0.21.0-linux-x86_64.AppImage",
            "forjado.AppImage",
        ] {
            std::fs::write(home.join("Applications").join(name), "").unwrap();
        }
        assert!(find().is_some_and(|found| found.to_string_lossy().contains("Applications/forja-")));

        std::fs::write(bin.join("forja"), "").unwrap();
        assert_eq!(find(), Some(bin.join("forja")));

        let own = root.join("my forja");
        std::fs::write(&own, "").unwrap();
        let entry = data.join("applications/dev.danielmiguelt.Forja.desktop");
        std::fs::write(
            &entry,
            format!("[Desktop Entry]\nExec=\"{}\" %F\n", own.display()),
        )
        .unwrap();
        assert_eq!(find(), Some(own));
        // An entry left behind by an app that is gone does not hide one that is there.
        std::fs::write(&entry, "[Desktop Entry]\nExec=/gone/forja %F\n").unwrap();
        assert_eq!(find(), Some(bin.join("forja")));
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn an_exec_line_gives_its_program() {
        use system::exec_program;
        assert_eq!(
            exec_program("Name=x\nExec=forja %F").as_deref(),
            Some("forja")
        );
        assert_eq!(
            exec_program("Exec = \"/a b/\\$x\" %F").as_deref(),
            Some("/a b/$x")
        );
        for broken in ["", "Exec=", "Exec=\"/never closed", "ExecStart=x"] {
            assert_eq!(exec_program(broken), None, "{broken:?}");
        }
    }
}
