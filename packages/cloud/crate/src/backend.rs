// SPDX-License-Identifier: MIT
//! What a cloud can do. Every storage the suite supports implements [`Backend`].

use std::io::{Read, Write};

use crate::{CloudPath, Result};

/// A file or a folder in the cloud.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub path: CloudPath,
    pub is_dir: bool,
    /// Bytes; 0 for a folder.
    pub size: u64,
    /// Unix seconds of the last change, when the cloud says.
    pub modified: Option<i64>,
    /// The cloud's own mark of this version of the file. Two different versions never share
    /// one; that is what lets a write say "only if nobody changed it".
    pub etag: Option<String>,
}

impl Entry {
    pub fn name(&self) -> &str {
        self.path.name()
    }
}

/// When a write may happen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Precondition {
    /// Whatever is there.
    Any,
    /// Only if nothing is there.
    Absent,
    /// Only if what is there still has this mark.
    Matches(String),
}

/// A storage: the calls block, so they are made from a worker thread.
pub trait Backend: Send + Sync {
    /// What `dir` holds, folders and files, without the folder itself.
    fn list(&self, dir: &CloudPath) -> Result<Vec<Entry>>;

    /// What is at `path`, or `None`.
    fn stat(&self, path: &CloudPath) -> Result<Option<Entry>>;

    /// Streams the file into `to` and says which version it was.
    fn download(&self, path: &CloudPath, to: &mut dyn Write) -> Result<Entry>;

    /// Streams `len` bytes from `from` into the file. [`crate::Error::Conflict`] when `when`
    /// does not hold; nothing is written then.
    fn upload(
        &self,
        path: &CloudPath,
        from: &mut dyn Read,
        len: u64,
        when: &Precondition,
    ) -> Result<Entry>;

    /// Makes the folder and the ones above it. A folder that is already there is not an error.
    fn make_dir(&self, path: &CloudPath) -> Result<()>;

    /// Removes the file, or the folder with everything in it. Nothing there is not an error.
    fn delete(&self, path: &CloudPath) -> Result<()>;

    /// Moves or renames. [`crate::Error::Conflict`] when `to` already exists.
    fn rename(&self, from: &CloudPath, to: &CloudPath) -> Result<()>;
}
