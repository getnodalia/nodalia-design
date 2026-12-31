// SPDX-License-Identifier: MIT
//! Explicit copies and conditional document saves. No implicit sync.
use crate::{secrets, Account, Accounts, Backend, CloudPath, Error, Kind, Precondition, Result};
use std::io::{self, Write};
use std::sync::Arc;

/// In-memory transfers only. Larger projects can use the mounted folder.
pub const MAX_BYTES: usize = 64_000_000;

/// The UI shows this exact account before each request. Folder accounts stay in the OS picker.
pub fn selected(app: &str) -> Option<Account> {
    Accounts::load()
        .for_app(app)
        .filter(|a| a.kind == Kind::WebDav)
        .cloned()
}

/// Only a worker may open the keychain. Do not silently redirect a pending operation.
pub fn connect(app: &str, shown: &Account) -> Result<Arc<dyn Backend>> {
    if selected(app).as_ref() != Some(shown) {
        return Err(Error::Unauthorized);
    }
    let key = secrets::password(&shown.id)?;
    if selected(app).as_ref() != Some(shown) {
        return Err(Error::Unauthorized);
    }
    shown.connect(key.as_deref())
}

pub fn supported(path: &CloudPath, extension: &str) -> bool {
    path.name()
        .rsplit_once('.')
        .is_some_and(|(stem, ext)| !stem.is_empty() && ext.eq_ignore_ascii_case(extension))
}

pub fn destination(dir: &CloudPath, input: &str, extension: &str) -> Result<CloudPath> {
    let name = input.trim();
    if name.is_empty() || name.starts_with('.') || name.contains(':') {
        return Err(Error::Invalid("invalid file name".into()));
    }
    let path = dir.join(name)?;
    if supported(&path, extension) {
        Ok(path)
    } else {
        dir.join(&format!("{name}.{extension}"))
    }
}

struct Buffer(Vec<u8>);

impl Write for Buffer {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        if data.len() > MAX_BYTES.saturating_sub(self.0.len()) {
            return Err(io::Error::other("file exceeds 64 MB"));
        }
        self.0.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub fn download(backend: &dyn Backend, path: &CloudPath) -> Result<Vec<u8>> {
    download_version(backend, path).map(|(bytes, _)| bytes)
}

fn strong(tag: &str) -> bool {
    tag.len() > 2
        && tag.starts_with('"')
        && tag.ends_with('"')
        && tag.as_bytes()[1..tag.len() - 1]
            .iter()
            .all(|b| matches!(b, b'!' | b'#'..=b'~'))
}

pub fn download_version(
    backend: &dyn Backend,
    path: &CloudPath,
) -> Result<(Vec<u8>, Option<String>)> {
    let info = backend.stat(path)?.ok_or(Error::NotFound)?;
    if info.is_dir || info.size > MAX_BYTES as u64 {
        return Err(Error::Invalid("not a document of up to 64 MB".into()));
    }
    let mut buffer = Buffer(Vec::new());
    let file = backend.download(path, &mut buffer)?;
    if file.size != buffer.0.len() as u64 || info.size != file.size {
        return Err(Error::Conflict);
    }
    Ok((buffer.0, file.etag.filter(|tag| strong(tag))))
}

pub fn update(
    backend: &dyn Backend,
    path: &CloudPath,
    tag: &str,
    mut bytes: &[u8],
) -> Result<String> {
    if !strong(tag) || bytes.is_empty() || bytes.len() > MAX_BYTES {
        return Err(Error::Invalid("invalid version or size".into()));
    }
    let size = bytes.len() as u64;
    let guard = Precondition::Matches(tag.to_owned());
    let saved = backend.upload(path, &mut bytes, size, &guard)?;
    saved.etag.filter(|tag| strong(tag)).ok_or(Error::Conflict)
}

pub fn upload_new(backend: &dyn Backend, path: &CloudPath, mut bytes: &[u8]) -> Result<()> {
    if bytes.is_empty() || bytes.len() > MAX_BYTES {
        return Err(Error::Invalid("empty file or over 64 MB".into()));
    }
    if backend.stat(path)?.is_some() {
        return Err(Error::Conflict);
    }
    let size = bytes.len() as u64;
    backend.upload(path, &mut bytes, size, &Precondition::Absent)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_single_document_name_can_be_supplied() -> Result<()> {
        let dir = CloudPath::parse("/Trabajo")?;
        for name in ["", "  ", "../x", "/x", "a/b", "a\\b", "C:x", ".hidden"] {
            assert!(destination(&dir, name, "docx").is_err());
        }
        for ext in ["docx", "xlsx", "pptx"] {
            let path = destination(&dir, "Diseño 1", ext)?;
            assert_eq!(path.parent(), Some(dir.clone()));
            assert_eq!(path.name(), format!("Diseño 1.{ext}"));
            assert!(supported(&path, ext));
        }
        let name = destination(&dir, "Informe.DOCX", "docx")?;
        assert_eq!(name.name(), "Informe.DOCX");
        assert!(!supported(&name, "xlsx"));
        Ok(())
    }
}
