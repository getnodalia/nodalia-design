// SPDX-License-Identifier: MIT
//! A folder on this computer that another program keeps in sync (iCloud Drive, Dropbox,
//! OneDrive, Syncthing) or a mounted network share. There is no network code here.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::backend::{Backend, Entry, Precondition};
use crate::{CloudPath, Error, Result};

/// Most entries a listing returns: a folder with more is cut, never an unbounded allocation.
const MAX_LISTING: usize = 20_000;

/// The ending of a file that is still being written.
const PART: &str = ".nodalia-part";

pub struct Folder {
    root: PathBuf,
}

impl Folder {
    /// `root` must be an absolute path. It is made if it is not there.
    pub fn new(root: &Path) -> Result<Self> {
        if !root.is_absolute() {
            return Err(Error::Invalid("the folder must be a full path".into()));
        }
        fs::create_dir_all(root)?;
        Ok(Folder {
            root: root.to_path_buf(),
        })
    }

    fn local(&self, path: &CloudPath) -> PathBuf {
        let mut out = self.root.clone();
        for name in path.names() {
            out.push(name);
        }
        out
    }

    fn entry(path: CloudPath, meta: &fs::Metadata) -> Entry {
        let modified = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok());
        let is_dir = meta.is_dir();
        Entry {
            path,
            is_dir,
            size: if is_dir { 0 } else { meta.len() },
            modified: modified.and_then(|d| i64::try_from(d.as_secs()).ok()),
            // Size and time to the nanosecond: a rewrite of the file changes it.
            etag: (!is_dir).then(|| {
                format!(
                    "{:x}-{:x}",
                    meta.len(),
                    modified.map_or(0, |d| d.as_nanos())
                )
            }),
        }
    }
}

fn missing_is_none<T>(result: std::io::Result<T>) -> Result<Option<T>> {
    match result {
        Ok(v) => Ok(Some(v)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

impl Backend for Folder {
    fn list(&self, dir: &CloudPath) -> Result<Vec<Entry>> {
        let Some(read) = missing_is_none(fs::read_dir(self.local(dir)))? else {
            return Err(Error::NotFound);
        };
        let mut out = Vec::new();
        for item in read.take(MAX_LISTING) {
            let item = item?;
            // A name the suite cannot address (not Unicode, a control character) is left out.
            let name = item.file_name();
            let Some(name) = name.to_str().filter(|n| !n.ends_with(PART)) else {
                continue;
            };
            let Ok(path) = dir.join(name) else {
                continue;
            };
            if let Ok(meta) = item.metadata() {
                out.push(Folder::entry(path, &meta));
            }
        }
        Ok(out)
    }

    fn stat(&self, path: &CloudPath) -> Result<Option<Entry>> {
        Ok(missing_is_none(fs::metadata(self.local(path)))?
            .map(|meta| Folder::entry(path.clone(), &meta)))
    }

    fn download(&self, path: &CloudPath, to: &mut dyn Write) -> Result<Entry> {
        let Some(mut file) = missing_is_none(fs::File::open(self.local(path)))? else {
            return Err(Error::NotFound);
        };
        let meta = file.metadata()?;
        if meta.is_dir() {
            return Err(Error::Invalid("that is a folder, not a file".into()));
        }
        std::io::copy(&mut file, to)?;
        Ok(Folder::entry(path.clone(), &meta))
    }

    fn upload(
        &self,
        path: &CloudPath,
        from: &mut dyn Read,
        len: u64,
        when: &Precondition,
    ) -> Result<Entry> {
        if path.is_root() {
            return Err(Error::Invalid("a file needs a name".into()));
        }
        let now = self.stat(path)?;
        let holds = match (when, &now) {
            (Precondition::Any, _) | (Precondition::Absent, None) => true,
            (Precondition::Absent, Some(_)) | (Precondition::Matches(_), None) => false,
            (Precondition::Matches(mark), Some(e)) => e.etag.as_deref() == Some(mark.as_str()),
        };
        if !holds {
            return Err(Error::Conflict);
        }
        let target = self.local(path);
        if let Some(dir) = target.parent() {
            fs::create_dir_all(dir)?;
        }
        // Whole or not at all: a sync program never sees half a file.
        let tmp = target.with_file_name(format!(".{}{PART}", path.name()));
        let written = (|| -> std::io::Result<u64> {
            let mut file = fs::File::create(&tmp)?;
            let n = std::io::copy(&mut from.take(len), &mut file)?;
            file.sync_all()?;
            Ok(n)
        })();
        match written {
            Ok(n) if n == len => fs::rename(&tmp, &target)?,
            Ok(_) => {
                let _ = fs::remove_file(&tmp);
                return Err(Error::Io("the file ended before all of it was read".into()));
            }
            Err(e) => {
                let _ = fs::remove_file(&tmp);
                return Err(e.into());
            }
        }
        self.stat(path)?.ok_or(Error::NotFound)
    }

    fn make_dir(&self, path: &CloudPath) -> Result<()> {
        Ok(fs::create_dir_all(self.local(path))?)
    }

    fn delete(&self, path: &CloudPath) -> Result<()> {
        if path.is_root() {
            return Err(Error::Invalid("the whole cloud cannot be deleted".into()));
        }
        let local = self.local(path);
        let Some(meta) = missing_is_none(fs::symlink_metadata(&local))? else {
            return Ok(());
        };
        if meta.is_dir() {
            fs::remove_dir_all(&local)?;
        } else {
            fs::remove_file(&local)?;
        }
        Ok(())
    }

    fn rename(&self, from: &CloudPath, to: &CloudPath) -> Result<()> {
        if from.is_root() || to.is_root() {
            return Err(Error::Invalid("the root cannot be moved".into()));
        }
        if self.stat(from)?.is_none() {
            return Err(Error::NotFound);
        }
        if self.stat(to)?.is_some() {
            return Err(Error::Conflict);
        }
        let target = self.local(to);
        if let Some(dir) = target.parent() {
            fs::create_dir_all(dir)?;
        }
        Ok(fs::rename(self.local(from), target)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::temp_dir;

    fn put(f: &Folder, path: &str, text: &str, when: &Precondition) -> Result<Entry> {
        let p = CloudPath::parse(path).unwrap();
        f.upload(&p, &mut text.as_bytes(), text.len() as u64, when)
    }

    #[test]
    fn files_are_written_listed_read_and_removed() {
        let dir = temp_dir("folder-basic");
        let f = Folder::new(&dir).unwrap();
        let e = put(&f, "Docs/a.txt", "hello", &Precondition::Absent).unwrap();
        assert_eq!((e.size, e.is_dir), (5, false));
        assert!(e.etag.is_some());
        let listed = f.list(&CloudPath::parse("Docs").unwrap()).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].name(), "a.txt");
        let root = f.list(&CloudPath::root()).unwrap();
        assert!(root[0].is_dir && root[0].etag.is_none());
        let mut out = Vec::new();
        f.download(&e.path, &mut out).unwrap();
        assert_eq!(out, b"hello");
        f.rename(&e.path, &CloudPath::parse("Docs/b.txt").unwrap())
            .unwrap();
        assert!(f.stat(&e.path).unwrap().is_none());
        f.delete(&CloudPath::parse("Docs").unwrap()).unwrap();
        f.delete(&CloudPath::parse("Docs").unwrap()).unwrap();
        assert!(f.list(&CloudPath::root()).unwrap().is_empty());
        assert_eq!(
            f.list(&CloudPath::parse("nope").unwrap()),
            Err(Error::NotFound)
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_write_holds_its_condition() {
        let dir = temp_dir("folder-cond");
        let f = Folder::new(&dir).unwrap();
        let first = put(&f, "a.txt", "one", &Precondition::Absent).unwrap();
        assert_eq!(
            put(&f, "a.txt", "two", &Precondition::Absent),
            Err(Error::Conflict)
        );
        let mark = Precondition::Matches(first.etag.clone().unwrap());
        let second = put(&f, "a.txt", "second", &mark).unwrap();
        assert_ne!(second.etag, first.etag);
        // The old mark no longer holds, and the file keeps what the winner wrote.
        assert_eq!(put(&f, "a.txt", "late", &mark), Err(Error::Conflict));
        let mut out = Vec::new();
        f.download(&second.path, &mut out).unwrap();
        assert_eq!(out, b"second");
        assert_eq!(put(&f, "new.txt", "x", &mark), Err(Error::Conflict));
        assert!(put(&f, "a.txt", "any", &Precondition::Any).is_ok());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_short_source_leaves_the_file_as_it_was() {
        let dir = temp_dir("folder-short");
        let f = Folder::new(&dir).unwrap();
        put(&f, "a.txt", "kept", &Precondition::Any).unwrap();
        let p = CloudPath::parse("a.txt").unwrap();
        assert!(f
            .upload(&p, &mut "ab".as_bytes(), 10, &Precondition::Any)
            .is_err());
        let mut out = Vec::new();
        f.download(&p, &mut out).unwrap();
        assert_eq!(out, b"kept");
        assert_eq!(f.list(&CloudPath::root()).unwrap().len(), 1);
        assert!(Folder::new(Path::new("relative")).is_err());
        let _ = fs::remove_dir_all(dir);
    }
}
