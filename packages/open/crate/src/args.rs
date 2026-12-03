//! The files a launch names.
//!
//! A file manager starts an app with the document's path as its only argument (Windows, Linux) or,
//! on macOS, with nothing at all: the open-documents Apple event carries the paths
//! ([`crate::Opener`]). This module reads the first case, and the `file://` URLs some Linux
//! launchers pass for `%U`.

use std::ffi::{OsStr, OsString};
use std::path::PathBuf;

/// The paths among `args` (without the program name): every argument that is not an option, `file://`
/// URLs turned into paths, relative paths made absolute, repeats dropped. Nothing is checked on disk.
pub fn files_from_args<I, S>(args: I) -> Vec<PathBuf>
where
    I: IntoIterator<Item = S>,
    S: Into<OsString>,
{
    let mut files: Vec<PathBuf> = Vec::new();
    for arg in args {
        let arg: OsString = arg.into();
        if is_option(&arg) {
            continue;
        }
        let Some(path) = path_of(&arg) else { continue };
        if !files.contains(&path) {
            files.push(path);
        }
    }
    files
}

/// The paths of a launch that only opens files: `Some` when every argument is a path or a
/// `file://` URL (no arguments gives an empty list), `None` as soon as there is an option. Only
/// such a launch is handed to an app already running; `--control`, `--screenshot` and the like
/// always start an app of their own.
pub fn only_files<I, S>(args: I) -> Option<Vec<PathBuf>>
where
    I: IntoIterator<Item = S>,
    S: Into<OsString>,
{
    let args: Vec<OsString> = args.into_iter().map(Into::into).collect();
    if args.iter().any(|a| is_option(a) && !is_launch_serial(a)) {
        return None;
    }
    Some(files_from_args(args))
}

/// An argument that starts with `-`; macOS's `-psn_0_12345` process serial number is not one.
fn is_option(arg: &OsStr) -> bool {
    arg.to_str().is_some_and(|a| a.starts_with('-')) && !is_launch_serial(arg)
}

/// What Finder passed before macOS 10.9 and LaunchServices still does for some launches.
fn is_launch_serial(arg: &OsStr) -> bool {
    arg.to_str().is_some_and(|a| a.starts_with("-psn_"))
}

fn path_of(arg: &OsStr) -> Option<PathBuf> {
    if is_launch_serial(arg) || arg.is_empty() {
        return None;
    }
    let path = match arg.to_str().and_then(file_url_path) {
        Some(p) => p,
        None => PathBuf::from(arg),
    };
    std::path::absolute(&path).ok().or(Some(path))
}

/// The path a `file://` URL names, `None` for anything else. The host must be empty or
/// `localhost`; `%20` and the other escapes are decoded.
pub(crate) fn file_url_path(url: &str) -> Option<PathBuf> {
    let rest = url.strip_prefix("file://")?;
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    if !rest.starts_with('/') {
        return None;
    }
    let decoded = percent_decode(rest)?;
    // `file:///C:/dir/a.txt` names `C:/dir/a.txt`.
    let bytes = decoded.as_bytes();
    let path =
        if bytes.len() > 2 && bytes[1].is_ascii_alphabetic() && bytes[2] == b':' && cfg!(windows) {
            decoded.get(1..).unwrap_or(&decoded).to_string()
        } else {
            decoded
        };
    Some(PathBuf::from(path))
}

fn percent_decode(s: &str) -> Option<String> {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while let Some(&b) = bytes.get(i) {
        if b == b'%' {
            let hex = s.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(b);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[cfg(unix)]
    fn strs(files: &[PathBuf]) -> Vec<String> {
        files
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn paths_are_kept_and_made_absolute() {
        let abs = std::env::temp_dir().join("a b.txt");
        let files = files_from_args([abs.clone().into_os_string(), OsString::from("rel.txt")]);
        assert_eq!(files.first(), Some(&abs));
        assert!(files
            .get(1)
            .is_some_and(|p| p.is_absolute() && p.ends_with("rel.txt")));
    }

    #[test]
    fn options_and_repeats_are_dropped() {
        let abs = std::env::temp_dir().join("x.txt");
        let a = abs.clone().into_os_string();
        let files = files_from_args([
            OsString::from("--control"),
            a.clone(),
            OsString::from("-psn_0_1"),
            a,
        ]);
        assert_eq!(files, vec![abs]);
    }

    #[test]
    fn a_launch_with_an_option_is_not_only_files() {
        assert!(only_files(["--control", "7979"]).is_none());
        assert!(only_files(["a.txt", "--screenshot", "x.png"]).is_none());
        assert_eq!(only_files(Vec::<OsString>::new()), Some(Vec::new()));
        assert!(only_files(["-psn_0_12345"]).is_some_and(|f| f.is_empty()));
        assert!(only_files(["a.txt"]).is_some_and(|f| f.len() == 1));
    }

    #[test]
    #[cfg(unix)]
    fn file_urls_become_paths() {
        assert_eq!(
            strs(&files_from_args(["file:///home/me/a%20b.dxf"])),
            ["/home/me/a b.dxf"]
        );
        assert_eq!(
            strs(&files_from_args(["file://localhost/tmp/x.step"])),
            ["/tmp/x.step"]
        );
    }

    #[test]
    #[cfg(windows)]
    fn file_urls_with_a_drive_become_paths() {
        assert_eq!(
            file_url_path("file:///C:/dir/a%20b.dxf"),
            Some(PathBuf::from("C:/dir/a b.dxf"))
        );
        assert_eq!(
            file_url_path("file://localhost/D:/x.step"),
            Some(PathBuf::from("D:/x.step"))
        );
    }

    #[test]
    fn foreign_or_broken_urls_are_not_paths() {
        assert_eq!(file_url_path("file://other-host/tmp/x"), None);
        assert_eq!(file_url_path("https://example.com/a.txt"), None);
        assert_eq!(file_url_path("file:///bad%zz"), None);
        assert_eq!(file_url_path("file:///truncated%2"), None);
    }

    #[test]
    fn non_utf8_names_survive_on_unix() {
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStringExt;
            let raw = OsString::from_vec(vec![b'/', b't', 0xff, b'.', b'x']);
            let files = files_from_args([raw.clone()]);
            assert_eq!(files, vec![PathBuf::from(raw)]);
        }
    }
}
