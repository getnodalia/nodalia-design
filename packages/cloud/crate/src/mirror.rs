// SPDX-License-Identifier: MIT
//! The local working copy of a cloud.
//!
//! An app never waits for the network to open or save: it works on a file in the cache, and the
//! mirror brings that file down when the cloud has a newer one and sends it up after a save.
//!
//! * [`Mirror::open`] downloads only when the cloud's mark of the file changed.
//! * [`Mirror::save`] marks the file as waiting and tries to upload it with the mark it was
//!   opened with. With no connection it stays queued; [`Mirror::flush`] sends the queue later.
//! * When someone else changed the file meanwhile nothing is overwritten: the local version
//!   goes up beside it as a conflict copy and the cache takes the cloud's version.
//!
//! The index of what is cached (`index.json`) is kept beside the files, so the queue and the
//! last listing of each folder survive a restart and show at once, even offline.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{json, Value};

use crate::account::write_json;
use crate::backend::{Backend, Entry, Precondition};
use crate::{Account, CloudPath, Error, Result};

/// The ending of a download that is not finished.
const PART: &str = ".nodalia-part";
/// Folder listings remembered for offline use; past this the oldest knowledge is dropped whole.
const MAX_REMEMBERED_DIRS: usize = 512;
/// Conflict names tried before giving up.
const MAX_CONFLICT_NAMES: u32 = 50;
const MAX_NAME_BYTES: usize = 255;

/// Where a file stands between this computer and the cloud.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Only in the cloud: not opened here yet.
    Remote,
    /// The cache holds the version the cloud had when last asked.
    Synced,
    /// Saved here and waiting to go up.
    Pending,
}

/// A file made ready to work on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opened {
    /// The file on this computer the app reads and writes.
    pub local: PathBuf,
    /// The cloud could not be reached; this is the last version this computer had.
    pub offline: bool,
    /// The file has changes that have not gone up yet.
    pub pending: bool,
}

/// What happened to a save.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Saved {
    /// It is in the cloud.
    Uploaded(Entry),
    /// The cloud could not be reached; it waits in the queue.
    Queued(String),
    /// Someone else changed the file. This version went up as `copy`, and `local` is where the
    /// app should carry on; the original path now holds the other person's version.
    Conflict { copy: CloudPath, local: PathBuf },
}

/// One row of a folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub entry: Entry,
    pub state: State,
}

/// A folder's contents, folders first, then by name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listing {
    pub items: Vec<Listed>,
    /// The cloud could not be reached; this is what it held when last asked.
    pub offline: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Record {
    /// The cloud's mark of the version in the cache.
    etag: Option<String>,
    /// The file has been in the cloud at least once, as far as this computer knows.
    known: bool,
    pending: bool,
    /// The mirror whose save this is; empty when the file came from the cloud.
    saver: String,
}

type Index = (BTreeMap<CloudPath, Record>, BTreeMap<CloudPath, Vec<Entry>>);

pub struct Mirror {
    backend: Arc<dyn Backend>,
    dir: PathBuf,
    files: BTreeMap<CloudPath, Record>,
    /// `files` as the index on disk last had them: what differs is this mirror's own change.
    seen: BTreeMap<CloudPath, Record>,
    /// The version each file had when this mirror opened it: what its next save is based on,
    /// whatever another app does with the same file meanwhile.
    opened: BTreeMap<CloudPath, Record>,
    dirs: BTreeMap<CloudPath, Vec<Entry>>,
    id: String,
    who: String,
    conflict_word: String,
}

impl Mirror {
    /// A mirror of `backend` whose cache is `dir`.
    pub fn new(backend: Arc<dyn Backend>, dir: &Path) -> Result<Mirror> {
        fs::create_dir_all(dir.join("files"))?;
        let mut mirror = Mirror {
            backend,
            dir: dir.to_path_buf(),
            files: BTreeMap::new(),
            seen: BTreeMap::new(),
            opened: BTreeMap::new(),
            dirs: BTreeMap::new(),
            id: crate::account::new_id(),
            who: String::new(),
            conflict_word: "conflict".into(),
        };
        let (files, dirs) = mirror.read_index().unwrap_or_default();
        mirror.seen = files.clone();
        mirror.opened = files.clone();
        mirror.files = files;
        mirror.dirs = dirs;
        Ok(mirror)
    }

    /// The mirror of an account, in the person's cache folder.
    pub fn for_account(account: &Account, password: Option<&str>) -> Result<Mirror> {
        let dir = account
            .cache_dir()
            .ok_or_else(|| Error::Io("this computer has no cache folder".into()))?;
        Mirror::new(account.connect(password)?, &dir)
    }

    /// The name put in a conflict copy, so people can tell whose it is, and the word for
    /// "conflict" in the person's language.
    pub fn set_identity(&mut self, who: &str, conflict_word: &str) {
        self.who = clean_label(who);
        let word = clean_label(conflict_word);
        if !word.is_empty() {
            self.conflict_word = word;
        }
    }

    pub fn backend(&self) -> &Arc<dyn Backend> {
        &self.backend
    }

    /// Where the working copy of `path` is, or would be, on this computer.
    pub fn local(&self, path: &CloudPath) -> PathBuf {
        path.under(&self.dir.join("files"))
    }

    pub fn state(&self, path: &CloudPath) -> State {
        match self.files.get(path) {
            Some(r) if r.pending => State::Pending,
            Some(_) if self.local(path).is_file() => State::Synced,
            _ => State::Remote,
        }
    }

    /// The files waiting to go up.
    pub fn pending(&self) -> Vec<CloudPath> {
        self.files
            .iter()
            .filter(|(_, r)| r.pending)
            .map(|(p, _)| p.clone())
            .collect()
    }

    /// What `dir` holds. Offline, it is what the folder held when last asked.
    pub fn list(&mut self, dir: &CloudPath) -> Result<Listing> {
        self.refresh();
        let (mut entries, offline) = match self.backend.list(dir) {
            Ok(entries) => {
                if self.dirs.len() >= MAX_REMEMBERED_DIRS && !self.dirs.contains_key(dir) {
                    self.dirs.clear();
                }
                self.dirs.insert(dir.clone(), entries.clone());
                self.save_index()?;
                (entries, false)
            }
            Err(Error::Offline(why)) => match self.dirs.get(dir) {
                Some(entries) => (entries.clone(), true),
                None => return Err(Error::Offline(why)),
            },
            Err(e) => return Err(e),
        };
        entries.retain(|e| !e.name().ends_with(PART));
        // A file saved here that the cloud has not seen yet still shows.
        for (path, record) in &self.files {
            let here = record.pending && path.parent().as_ref() == Some(dir);
            if here && !entries.iter().any(|e| &e.path == path) {
                let size = fs::metadata(self.local(path)).map_or(0, |m| m.len());
                entries.push(Entry {
                    path: path.clone(),
                    is_dir: false,
                    size,
                    modified: None,
                    etag: None,
                });
            }
        }
        entries.sort_by(|a, b| {
            b.is_dir
                .cmp(&a.is_dir)
                .then_with(|| a.name().to_lowercase().cmp(&b.name().to_lowercase()))
                .then_with(|| a.name().cmp(b.name()))
        });
        let items = entries
            .into_iter()
            .map(|entry| Listed {
                state: self.state(&entry.path),
                entry,
            })
            .collect();
        Ok(Listing { items, offline })
    }

    /// Makes the file ready to work on and says where it is.
    pub fn open(&mut self, path: &CloudPath) -> Result<Opened> {
        self.refresh();
        let local = self.local(path);
        let record = self.files.get(path).cloned();
        let cached = local.is_file();
        // Changes that have not gone up are never replaced by a download.
        if cached && record.as_ref().is_some_and(|r| r.pending) {
            self.note_opened(path);
            return Ok(Opened {
                local,
                offline: false,
                pending: true,
            });
        }
        let remote = match self.backend.stat(path) {
            Ok(remote) => remote,
            Err(Error::Offline(_)) if cached && record.is_some() => {
                self.note_opened(path);
                return Ok(Opened {
                    local,
                    offline: true,
                    pending: false,
                });
            }
            Err(e) => return Err(e),
        };
        let Some(remote) = remote else {
            self.files.remove(path);
            self.save_index()?;
            return Err(Error::NotFound);
        };
        if remote.is_dir {
            return Err(Error::Invalid("that is a folder, not a file".into()));
        }
        let same = cached
            && remote.etag.is_some()
            && record.as_ref().and_then(|r| r.etag.as_ref()) == remote.etag.as_ref();
        if !same {
            let got = self.fetch(path, &local)?;
            self.files.insert(
                path.clone(),
                Record {
                    etag: got.etag.or(remote.etag),
                    known: true,
                    pending: false,
                    saver: String::new(),
                },
            );
            self.save_index()?;
        }
        self.note_opened(path);
        Ok(Opened {
            local,
            offline: false,
            pending: false,
        })
    }

    /// Call after the app wrote the working copy at [`Mirror::local`]: the file is queued and
    /// sent. A file that is not in the cloud yet is created there.
    pub fn save(&mut self, path: &CloudPath) -> Result<Saved> {
        if path.is_root() {
            return Err(Error::Invalid("a file needs a name".into()));
        }
        if !self.local(path).is_file() {
            return Err(Error::Io("there is no working copy to save".into()));
        }
        self.refresh();
        // Another app may have saved the file since it was opened here. Then this save is still
        // based on the older version, and the cloud's answer keeps both.
        let base = match self.files.get(path) {
            Some(record) if record.saver == self.id => record.clone(),
            _ => self.opened.get(path).cloned().unwrap_or_default(),
        };
        self.files.insert(
            path.clone(),
            Record {
                pending: true,
                saver: self.id.clone(),
                ..base
            },
        );
        // The queue is on disk before the network is tried: a crash now loses nothing.
        self.save_index()?;
        self.push(path)
    }

    fn note_opened(&mut self, path: &CloudPath) {
        if let Some(record) = self.files.get(path) {
            self.opened.insert(path.clone(), record.clone());
        }
    }

    /// Sends what is waiting. It stops at the first file the cloud cannot be reached for.
    pub fn flush(&mut self) -> Vec<(CloudPath, Result<Saved>)> {
        self.refresh();
        let mut out = Vec::new();
        for path in self.pending() {
            let result = self.push(&path);
            let stop = matches!(result, Ok(Saved::Queued(_)));
            out.push((path, result));
            if stop {
                break;
            }
        }
        out
    }

    /// Makes a folder in the cloud.
    pub fn make_dir(&mut self, path: &CloudPath) -> Result<()> {
        self.backend.make_dir(path)
    }

    /// Removes a file or a folder from the cloud and from the cache.
    pub fn remove(&mut self, path: &CloudPath) -> Result<()> {
        self.refresh();
        self.backend.delete(path)?;
        let local = self.local(path);
        if local.is_dir() {
            let _ = fs::remove_dir_all(&local);
        } else {
            let _ = fs::remove_file(&local);
        }
        self.files.retain(|p, _| !p.starts_with(path));
        self.opened.retain(|p, _| !p.starts_with(path));
        self.dirs.retain(|p, _| !p.starts_with(path));
        self.save_index()
    }

    /// Moves or renames in the cloud and in the cache. A file waiting to go up must go first.
    pub fn rename(&mut self, from: &CloudPath, to: &CloudPath) -> Result<()> {
        self.refresh();
        if self
            .files
            .iter()
            .any(|(p, r)| r.pending && p.starts_with(from))
        {
            return Err(Error::Invalid(
                "the file has changes waiting to go up; try again when they are sent".into(),
            ));
        }
        self.backend.rename(from, to)?;
        let (old, new) = (self.local(from), self.local(to));
        if old.exists() {
            if let Some(dir) = new.parent() {
                fs::create_dir_all(dir)?;
            }
            // The cache is only a copy: if it cannot follow, it is dropped and fetched again.
            if fs::rename(&old, &new).is_err() {
                let _ = fs::remove_dir_all(&old);
                let _ = fs::remove_file(&old);
            }
        }
        let moved: Vec<_> = self
            .files
            .keys()
            .filter(|p| p.starts_with(from))
            .cloned()
            .collect();
        for path in moved {
            let Some(record) = self.files.remove(&path) else {
                continue;
            };
            let mut target = to.clone();
            let mut ok = true;
            for name in path.names().iter().skip(from.names().len()) {
                match target.join(name) {
                    Ok(next) => target = next,
                    Err(_) => ok = false,
                }
            }
            if ok {
                if let Some(opened) = self.opened.remove(&path) {
                    self.opened.insert(target.clone(), opened);
                }
                self.files.insert(target, record);
            }
        }
        self.dirs.retain(|p, _| !p.starts_with(from));
        self.save_index()
    }

    fn fetch(&self, path: &CloudPath, local: &Path) -> Result<Entry> {
        if let Some(dir) = local.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = with_suffix(local, PART);
        let result = (|| {
            let mut file = fs::File::create(&tmp)?;
            let entry = self.backend.download(path, &mut file)?;
            file.sync_all()?;
            Ok(entry)
        })();
        match result {
            Ok(entry) => {
                fs::rename(&tmp, local)?;
                Ok(entry)
            }
            Err(e) => {
                let _ = fs::remove_file(&tmp);
                Err(e)
            }
        }
    }

    fn upload(&self, local: &Path, to: &CloudPath, when: &Precondition) -> Result<Entry> {
        let mut file = fs::File::open(local)?;
        let len = file.metadata()?.len();
        self.backend.upload(to, &mut file, len, when)
    }

    fn push(&mut self, path: &CloudPath) -> Result<Saved> {
        let local = self.local(path);
        let record = self.files.get(path).cloned().unwrap_or_default();
        let when = match (&record.etag, record.known) {
            (Some(mark), _) => Precondition::Matches(mark.clone()),
            // A cloud that gives no marks cannot say who was first.
            (None, true) => Precondition::Any,
            (None, false) => Precondition::Absent,
        };
        let mut result = self.upload(&local, path, &when);
        // A new file in a folder the cloud does not have yet.
        let folder_missing = matches!(result, Err(Error::Server(409, _)) | Err(Error::NotFound));
        if folder_missing && !record.known {
            if let Some(parent) = path.parent().filter(|p| !p.is_root()) {
                self.backend.make_dir(&parent)?;
                result = self.upload(&local, path, &when);
            }
        }
        match result {
            Ok(entry) => {
                self.files.insert(
                    path.clone(),
                    Record {
                        etag: entry.etag.clone(),
                        known: true,
                        pending: false,
                        saver: record.saver.clone(),
                    },
                );
                if let Some(parent) = path.parent() {
                    self.dirs.remove(&parent);
                }
                self.save_index()?;
                Ok(Saved::Uploaded(entry))
            }
            Err(Error::Offline(why)) => Ok(Saved::Queued(why)),
            Err(Error::Conflict) => self.keep_both(path, &local),
            Err(e) => Err(e),
        }
    }

    /// Someone else changed `path`: this version goes up under a new name and the cache takes
    /// theirs.
    fn keep_both(&mut self, path: &CloudPath, local: &Path) -> Result<Saved> {
        let parent = path.parent().unwrap_or_default();
        let date = crate::time::iso_date(crate::time::now());
        let mut made = None;
        for attempt in 1..=MAX_CONFLICT_NAMES {
            let name = conflict_name(path.name(), &self.conflict_word, &self.who, &date, attempt);
            let copy = parent.join(&name)?;
            match self.upload(local, &copy, &Precondition::Absent) {
                Ok(entry) => {
                    made = Some((copy, entry));
                    break;
                }
                Err(Error::Conflict) => continue,
                // Offline now: the file stays queued and the next flush comes back here.
                Err(Error::Offline(why)) => return Ok(Saved::Queued(why)),
                Err(e) => return Err(e),
            }
        }
        let Some((copy, entry)) = made else {
            return Err(Error::Conflict);
        };
        let copy_local = self.local(&copy);
        if let Some(dir) = copy_local.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::copy(local, &copy_local)?;
        self.files.insert(
            copy.clone(),
            Record {
                etag: entry.etag,
                known: true,
                pending: false,
                saver: String::new(),
            },
        );
        // The original path now shows what the other person saved. If that cannot be fetched
        // this minute, the stale working copy goes and the next open brings it.
        match self.fetch(path, local) {
            Ok(theirs) => {
                self.files.insert(
                    path.clone(),
                    Record {
                        etag: theirs.etag,
                        known: true,
                        pending: false,
                        saver: String::new(),
                    },
                );
            }
            Err(_) => {
                let _ = fs::remove_file(local);
                self.files.remove(path);
            }
        }
        self.note_opened(path);
        self.note_opened(&copy);
        self.dirs.remove(&parent);
        self.save_index()?;
        Ok(Saved::Conflict {
            copy,
            local: copy_local,
        })
    }

    fn index_path(&self) -> PathBuf {
        self.dir.join("index.json")
    }

    /// Held while the index is read and written back. Every app on the account shares the file.
    /// Where the disk has no locks the index is still written, unlocked.
    fn lock_index(&self) -> Option<fs::File> {
        let file = fs::File::create(self.dir.join("index.lock")).ok()?;
        file.lock().ok()?;
        Some(file)
    }

    /// Takes in what the other apps on this account wrote since, keeping this mirror's changes.
    fn refresh(&mut self) {
        let Some((disk, _)) = self.read_index() else {
            return;
        };
        self.merge(disk);
    }

    fn merge(&mut self, disk: BTreeMap<CloudPath, Record>) {
        let mut merged = disk.clone();
        for path in self.files.keys().chain(self.seen.keys()) {
            let mine = self.files.get(path);
            if mine == self.seen.get(path) {
                continue;
            }
            match mine {
                Some(record) => merged.insert(path.clone(), record.clone()),
                None => merged.remove(path),
            };
        }
        self.files = merged;
        self.seen = disk;
    }

    fn save_index(&mut self) -> Result<()> {
        let _lock = self.lock_index();
        self.refresh();
        let files: serde_json::Map<String, Value> = self
            .files
            .iter()
            .map(|(p, r)| {
                let v = json!({"etag": r.etag, "known": r.known, "pending": r.pending,
                               "saver": r.saver});
                (p.to_string(), v)
            })
            .collect();
        let dirs: serde_json::Map<String, Value> = self
            .dirs
            .iter()
            .map(|(p, entries)| {
                let rows = entries
                    .iter()
                    .map(|e| {
                        json!({"name": e.name(), "dir": e.is_dir, "size": e.size,
                               "modified": e.modified, "etag": e.etag})
                    })
                    .collect::<Vec<_>>();
                (p.to_string(), Value::Array(rows))
            })
            .collect();
        write_json(
            &self.index_path(),
            &json!({"version": 1, "files": files, "dirs": dirs}),
        )?;
        self.seen = self.files.clone();
        Ok(())
    }

    /// The index on disk, skipping what is not understood; `None` when it cannot be read.
    /// Losing it costs downloads, and forgets which files were waiting to go up.
    fn read_index(&self) -> Option<Index> {
        let v: Value = serde_json::from_str(&fs::read_to_string(self.index_path()).ok()?).ok()?;
        let (mut files, mut dirs) = Index::default();
        let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).map(str::to_string);
        let flag = |v: &Value, key: &str| v.get(key).and_then(Value::as_bool).unwrap_or(false);
        for (path, r) in v
            .get("files")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            if let Ok(path) = CloudPath::parse(path) {
                let record = Record {
                    etag: text(r, "etag"),
                    known: flag(r, "known"),
                    pending: flag(r, "pending"),
                    saver: text(r, "saver").unwrap_or_default(),
                };
                files.insert(path, record);
            }
        }
        for (dir, rows) in v
            .get("dirs")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            let Ok(dir) = CloudPath::parse(dir) else {
                continue;
            };
            if dirs.len() >= MAX_REMEMBERED_DIRS {
                break;
            }
            let entries = rows
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|e| {
                    Some(Entry {
                        path: dir.join(e.get("name")?.as_str()?).ok()?,
                        is_dir: flag(e, "dir"),
                        size: e.get("size").and_then(Value::as_u64).unwrap_or(0),
                        modified: e.get("modified").and_then(Value::as_i64),
                        etag: text(e, "etag"),
                    })
                })
                .collect();
            dirs.insert(dir, entries);
        }
        Some((files, dirs))
    }
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    name.push(suffix);
    path.with_file_name(name)
}

/// A name or a word fit to go inside a file name.
fn clean_label(text: &str) -> String {
    text.chars()
        .filter(|c| {
            !c.is_control()
                && !matches!(
                    c,
                    '/' | '\\' | '(' | ')' | ':' | '*' | '?' | '"' | '<' | '>' | '|'
                )
        })
        .take(40)
        .collect::<String>()
        .trim()
        .to_string()
}

/// `Budget (conflict Ana 2026-12-16).xlsx`, then `… 2).xlsx`, and never longer than a file
/// system takes.
fn conflict_name(name: &str, word: &str, who: &str, date: &str, attempt: u32) -> String {
    let (stem, ext) = match name.rfind('.') {
        Some(dot) if dot > 0 => name.split_at(dot),
        _ => (name, ""),
    };
    let mut tag = format!(" ({word}");
    if !who.is_empty() {
        tag.push(' ');
        tag.push_str(who);
    }
    tag.push(' ');
    tag.push_str(date);
    if attempt > 1 {
        tag.push_str(&format!(" {attempt}"));
    }
    tag.push(')');
    let room = MAX_NAME_BYTES.saturating_sub(tag.len() + ext.len());
    let mut cut = stem.len().min(room);
    while cut > 0 && !stem.is_char_boundary(cut) {
        cut -= 1;
    }
    format!("{}{tag}{ext}", stem.get(..cut).unwrap_or(""))
}

#[cfg(test)]
mod tests;
