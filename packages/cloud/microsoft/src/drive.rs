// SPDX-License-Identifier: MIT
use super::transport::{field, Call, FILE_LIMIT};
use super::{Client, Error, Result};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use serde_json::Value;
use url::Url;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Docx,
    Xlsx,
    Pptx,
}
impl Format {
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_ascii_lowercase().as_str() {
            "docx" => Some(Self::Docx),
            "xlsx" => Some(Self::Xlsx),
            "pptx" => Some(Self::Pptx),
            _ => None,
        }
    }
}

fn host_is(h: &str, name: &str) -> bool {
    h == name || h.strip_suffix(name).is_some_and(|p| p.ends_with('.'))
}
pub(crate) fn safe_url(raw: &str, download: bool) -> bool {
    if raw.len() > 16384
        || raw.contains('\\')
        || raw.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return false;
    }
    let Ok(url) = Url::parse(raw) else {
        return false;
    };
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
        || url.path() == "/" && url.query().is_none()
    {
        return false;
    }
    let h = url.host_str().unwrap_or_default();
    host_is(h, "sharepoint.com")
        || host_is(h, "onedrive.live.com")
        || if download {
            host_is(h, "files.1drv.com")
                || host_is(h, "storage.live.com")
                || host_is(h, "sharepointonline.com")
        } else {
            h == "1drv.ms"
        }
}
pub(crate) fn share(raw: &str) -> Result<String> {
    let s = raw.trim();
    if !safe_url(s, false) {
        return Err(Error::Link);
    }
    Ok(format!("shares/u!{}/driveItem", B64.encode(s.as_bytes())))
}
fn key(id: &str) -> Result<&str> {
    if id.len() > 512
        || id.is_empty()
        || !id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"!_-".contains(&c))
    {
        return Err(Error::Invalid);
    }
    Ok(id)
}

#[derive(Clone)]
pub struct Document {
    pub(crate) client: Client,
    pub(crate) path: String,
    name: String,
    tag: String,
    format: Format,
    personal: bool,
}

fn version(v: &Value) -> Result<&str> {
    field(v, "eTag")
}
fn item_path(v: &Value) -> Result<String> {
    let drive = key(field(&v["parentReference"], "driveId")?)?;
    let item = key(field(v, "id")?)?;
    Ok(format!("drives/{drive}/items/{item}"))
}
fn file(v: &Value, fmt: Format) -> Result<&str> {
    if !v["file"].is_object() || v.get("deleted").is_some() || v.get("folder").is_some() {
        return Err(Error::WrongType);
    }
    let name = field(v, "name")?;
    if name.contains(['/', '\\', ':'])
        || name.len() > 1024
        || name
            .chars()
            .any(|c| matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
        || name
            .rsplit_once('.')
            .and_then(|(_, e)| Format::from_extension(e))
            != Some(fmt)
    {
        return Err(Error::WrongType);
    }
    if v["size"].as_u64().ok_or(Error::Invalid)? > FILE_LIMIT {
        return Err(Error::TooLarge);
    }
    Ok(name)
}
impl Client {
    pub fn resolve(&self, url: &str, format: Format) -> Result<Document> {
        let r = self.request("GET", &share(url)?, None, None)?;
        let item = r.get("remoteItem").filter(|x| x.is_object()).unwrap_or(&r);
        let path = item_path(item)?;
        // A shared reference can point to another user's drive. Never fall back to /me/drive.
        let actual = self.request("GET", &path, None, None)?;
        if item_path(&actual)? != path {
            return Err(Error::Changed);
        }
        Ok(Document {
            client: self.clone(),
            path,
            name: file(&actual, format)?.into(),
            format,
            tag: version(&actual)?.into(),
            personal: actual["parentReference"]["driveType"] == "personal",
        })
    }
}

impl Document {
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn supports_workbook(&self) -> bool {
        !self.personal && self.format == Format::Xlsx
    }
    fn checked(&self) -> Result<Value> {
        let v = self.client.request("GET", &self.path, None, None)?;
        if item_path(&v)? != self.path
            || version(&v)? != self.tag
            || file(&v, self.format)? != self.name
        {
            return Err(Error::Changed);
        }
        Ok(v)
    }
    /// A snapshot has no save binding to the original. Never put its URL in recent documents.
    pub fn snapshot(&self) -> Result<Vec<u8>> {
        let v = self.checked()?;
        let url = v["@microsoft.graph.downloadUrl"]
            .as_str()
            .ok_or(Error::Permission)?;
        if !safe_url(url, true) {
            return Err(Error::Invalid);
        }
        let bytes = self.client.0.api.send(Call {
            url,
            method: "GET",
            mime: "application/octet-stream",
            bearer: None,
            session: None,
            body: &[],
            limit: FILE_LIMIT,
        })?;
        if Some(bytes.len() as u64) != v["size"].as_u64() || !bytes.starts_with(b"PK\x03\x04") {
            return Err(Error::Invalid);
        }
        self.checked()?;
        Ok(bytes)
    }
}
