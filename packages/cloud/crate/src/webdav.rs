// SPDX-License-Identifier: MIT
//! A WebDAV server (RFC 4918): Nextcloud, ownCloud, a NAS, any server that speaks it.
//!
//! Listings are one `PROPFIND` of depth 1 per folder, never the whole tree. Files stream in both
//! directions, so a large video or model is never held in memory. A write carries `If-Match` or
//! `If-None-Match`, so the server refuses it when someone else got there first.

use std::io::{Read, Write};
use std::time::Duration;

use quick_xml::events::Event;
use quick_xml::Reader;

use crate::backend::{Backend, Entry, Precondition};
use crate::path::percent_decode;
use crate::{short, CloudPath, Error, Result};

const USER_AGENT: &str = "Nodalia-Cloud";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
const ANSWER_TIMEOUT: Duration = Duration::from_secs(60);
/// The longest listing read. A folder of 20,000 files answers about 8 MB.
const MAX_LISTING_BYTES: u64 = 16 * 1024 * 1024;
const MAX_LISTING: usize = 20_000;

const PROPFIND_BODY: &str = r#"<?xml version="1.0" encoding="utf-8"?><d:propfind xmlns:d="DAV:"><d:prop><d:resourcetype/><d:getcontentlength/><d:getlastmodified/><d:getetag/></d:prop></d:propfind>"#;

/// Whether a password may be sent to an address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddressSafety {
    /// `https://`: encrypted.
    Encrypted,
    /// `http://` to this computer or this network: allowed, and the interface says it is not
    /// encrypted.
    LocalPlain,
    /// Anything else: refused.
    Refused,
}

/// Judges an address before any password goes to it.
pub fn address_safety(url: &str) -> AddressSafety {
    let lower = url.trim().to_ascii_lowercase();
    if lower.starts_with("https://") {
        return AddressSafety::Encrypted;
    }
    let Some(rest) = lower.strip_prefix("http://") else {
        return AddressSafety::Refused;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = authority.rsplit('@').next().unwrap_or("");
    let host = match host.strip_prefix('[') {
        Some(v6) => v6.split(']').next().unwrap_or(""),
        None => host.split(':').next().unwrap_or(""),
    };
    let local = match host.parse::<std::net::IpAddr>() {
        Ok(std::net::IpAddr::V4(ip)) => ip.is_loopback() || ip.is_private() || ip.is_link_local(),
        Ok(std::net::IpAddr::V6(ip)) => {
            ip.is_loopback() || (ip.segments()[0] & 0xfe00) == 0xfc00 // unique local
                || (ip.segments()[0] & 0xffc0) == 0xfe80 // link local
        }
        Err(_) => host == "localhost" || host.ends_with(".local") || host.ends_with(".lan"),
    };
    if local {
        AddressSafety::LocalPlain
    } else {
        AddressSafety::Refused
    }
}

/// The WebDAV address of a person's files on a Nextcloud or ownCloud server.
pub fn nextcloud_address(server: &str, user: &str) -> String {
    format!(
        "{}/remote.php/dav/files/{}",
        server.trim().trim_end_matches('/'),
        crate::path::percent_encode(user.trim())
    )
}

pub struct WebDav {
    /// The address of the account's root folder, without a trailing slash.
    base: String,
    /// The `Authorization` header, when there is a user.
    auth: Option<String>,
    agent: ureq::Agent,
}

impl std::fmt::Debug for WebDav {
    // Never prints the credentials.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebDav").field("base", &self.base).finish()
    }
}

impl WebDav {
    /// `address` is the folder that holds the person's files; `root` a folder inside it to use
    /// instead. The password goes only in a header, and only where [`address_safety`] allows.
    pub fn new(
        address: &str,
        root: &CloudPath,
        user: &str,
        password: Option<&str>,
    ) -> Result<Self> {
        let address = address.trim().trim_end_matches('/');
        if address_safety(address) == AddressSafety::Refused {
            return Err(Error::Insecure);
        }
        if address.contains(['?', '#']) || address.chars().any(char::is_whitespace) {
            return Err(Error::Invalid(
                "the address cannot have a query or spaces".into(),
            ));
        }
        let base = if root.is_root() {
            address.to_string()
        } else {
            format!("{address}/{}", root.encoded())
        };
        let user = user.trim();
        let auth = (!user.is_empty()).then(|| {
            let pair = format!("{user}:{}", password.unwrap_or(""));
            format!("Basic {}", base64(pair.as_bytes()))
        });
        let agent = ureq::Agent::config_builder()
            .timeout_connect(Some(CONNECT_TIMEOUT))
            .timeout_recv_response(Some(ANSWER_TIMEOUT))
            // A redirect could carry the password to another server.
            .max_redirects(0)
            // PROPFIND, MKCOL and MOVE are WebDAV's own verbs.
            .allow_non_standard_methods(true)
            .http_status_as_error(false)
            .build()
            .into();
        Ok(WebDav { base, auth, agent })
    }

    fn url(&self, path: &CloudPath, dir: bool) -> String {
        match (path.is_root(), dir) {
            (true, _) => format!("{}/", self.base),
            (false, true) => format!("{}/{}/", self.base, path.encoded()),
            (false, false) => format!("{}/{}", self.base, path.encoded()),
        }
    }

    fn request(&self, method: &str, url: &str) -> ureq::http::request::Builder {
        let builder = ureq::http::Request::builder()
            .method(method)
            .uri(url)
            .header("User-Agent", USER_AGENT);
        match &self.auth {
            Some(auth) => builder.header("Authorization", auth),
            None => builder,
        }
    }

    fn run<B: ureq::AsSendBody>(
        &self,
        builder: ureq::http::request::Builder,
        body: B,
    ) -> Result<ureq::http::Response<ureq::Body>> {
        let request = builder
            .body(body)
            .map_err(|e| Error::Invalid(short(&e.to_string())))?;
        self.agent
            .run(request)
            .map_err(|e| Error::Offline(short(&e.to_string())))
    }

    fn propfind(&self, path: &CloudPath, depth: &str, dir: bool) -> Result<Option<Vec<Found>>> {
        let url = self.url(path, dir);
        let builder = self
            .request("PROPFIND", &url)
            .header("Depth", depth)
            .header("Content-Type", "application/xml; charset=utf-8");
        let mut response = self.run(builder, PROPFIND_BODY.as_bytes())?;
        let status = response.status().as_u16();
        if status == 404 {
            return Ok(None);
        }
        if status != 207 {
            return Err(refusal(status, &mut response));
        }
        let text = response
            .body_mut()
            .with_config()
            .limit(MAX_LISTING_BYTES)
            .read_to_string()
            .map_err(|e| Error::Offline(short(&e.to_string())))?;
        parse_multistatus(&text).map(Some)
    }

    /// The path of `url` as the server would write it in a listing: decoded, no trailing slash.
    fn href_of(&self, path: &CloudPath) -> String {
        let url = self.url(path, false);
        let after_scheme = url.split_once("://").map_or(url.as_str(), |(_, r)| r);
        let path = after_scheme.find('/').map_or("", |i| &after_scheme[i..]);
        percent_decode(path).trim_end_matches('/').to_string()
    }
}

/// One `<response>` of a listing.
#[derive(Debug, Default, PartialEq)]
struct Found {
    /// Decoded path, without a trailing slash.
    href: String,
    is_dir: bool,
    size: u64,
    modified: Option<i64>,
    etag: Option<String>,
}

fn local(name: &[u8]) -> &[u8] {
    name.rsplit(|&b| b == b':').next().unwrap_or(name)
}

/// Reads a `207 Multi-Status` body. Prefixes differ between servers (`d:`, `D:`, none), so only
/// local names are looked at. Anything not understood is skipped.
fn parse_multistatus(text: &str) -> Result<Vec<Found>> {
    let mut reader = Reader::from_str(text);
    let mut out = Vec::new();
    let mut current: Option<Found> = None;
    let mut field: Vec<u8> = Vec::new();
    let mut value = String::new();
    loop {
        match reader.read_event() {
            Err(e) => {
                return Err(Error::Invalid(short(&format!(
                    "the listing is not XML: {e}"
                ))))
            }
            Ok(Event::Eof) => break,
            Ok(Event::Start(tag)) => {
                let name = local(tag.name().as_ref()).to_ascii_lowercase();
                match name.as_slice() {
                    b"response" => current = Some(Found::default()),
                    b"collection" => {
                        if let Some(found) = current.as_mut() {
                            found.is_dir = true;
                        }
                    }
                    _ => {}
                }
                field = name;
                value.clear();
            }
            Ok(Event::Empty(tag)) => {
                if local(tag.name().as_ref()).eq_ignore_ascii_case(b"collection") {
                    if let Some(found) = current.as_mut() {
                        found.is_dir = true;
                    }
                }
            }
            Ok(Event::Text(t)) => {
                if let Ok(piece) = t.decode() {
                    value.push_str(&piece);
                }
            }
            Ok(Event::GeneralRef(r)) => {
                // `&amp;` and friends inside a name.
                let name = r.decode().unwrap_or_default();
                match name.as_ref() {
                    "amp" => value.push('&'),
                    "lt" => value.push('<'),
                    "gt" => value.push('>'),
                    "quot" => value.push('"'),
                    "apos" => value.push('\''),
                    other => {
                        let code = other
                            .strip_prefix("#x")
                            .and_then(|h| u32::from_str_radix(h, 16).ok())
                            .or_else(|| other.strip_prefix('#').and_then(|d| d.parse().ok()));
                        if let Some(c) = code.and_then(char::from_u32) {
                            value.push(c);
                        }
                    }
                }
            }
            Ok(Event::CData(t)) => value.push_str(&String::from_utf8_lossy(&t)),
            Ok(Event::End(tag)) => {
                let name = local(tag.name().as_ref()).to_ascii_lowercase();
                if name == b"response" {
                    if let Some(found) = current.take() {
                        if out.len() < MAX_LISTING {
                            out.push(found);
                        }
                    }
                } else if name == field {
                    if let Some(found) = current.as_mut() {
                        let text = value.trim();
                        match name.as_slice() {
                            b"href" => found.href = href_path(text),
                            b"getcontentlength" => found.size = text.parse().unwrap_or(0),
                            b"getlastmodified" => {
                                found.modified = crate::time::parse_http_date(text)
                            }
                            b"getetag" if !text.is_empty() => found.etag = Some(text.to_string()),
                            _ => {}
                        }
                    }
                }
                field.clear();
                value.clear();
            }
            Ok(_) => {}
        }
    }
    Ok(out)
}

/// The decoded path of an href, which may be a full URL or a path.
fn href_path(href: &str) -> String {
    let path = match href.split_once("://") {
        Some((_, rest)) => rest.find('/').map_or("", |i| &rest[i..]),
        None => href,
    };
    percent_decode(path).trim_end_matches('/').to_string()
}

fn refusal(status: u16, response: &mut ureq::http::Response<ureq::Body>) -> Error {
    match status {
        401 | 403 => Error::Unauthorized,
        404 => Error::NotFound,
        // 412: the condition failed. 423: someone holds a lock.
        412 | 423 => Error::Conflict,
        _ => {
            let reason = response
                .status()
                .canonical_reason()
                .unwrap_or("")
                .to_string();
            Error::Server(status, reason)
        }
    }
}

fn header(response: &ureq::http::Response<ureq::Body>, name: &str) -> Option<String> {
    response
        .headers()
        .get(name)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

impl Found {
    fn entry(self, path: CloudPath) -> Entry {
        Entry {
            path,
            is_dir: self.is_dir,
            size: if self.is_dir { 0 } else { self.size },
            modified: self.modified,
            etag: if self.is_dir { None } else { self.etag },
        }
    }
}

impl Backend for WebDav {
    fn list(&self, dir: &CloudPath) -> Result<Vec<Entry>> {
        let found = self.propfind(dir, "1", true)?.ok_or(Error::NotFound)?;
        let own = self.href_of(dir);
        let mut out = Vec::new();
        for item in found {
            // The folder itself comes first in its own listing.
            if item.href == own {
                continue;
            }
            // Only direct children, by their last name: a server cannot place an entry elsewhere.
            let name = item.href.rsplit('/').next().unwrap_or("");
            if let Ok(path) = dir.join(name) {
                out.push(item.entry(path));
            }
        }
        Ok(out)
    }

    fn stat(&self, path: &CloudPath) -> Result<Option<Entry>> {
        let Some(found) = self.propfind(path, "0", false)? else {
            return Ok(None);
        };
        Ok(found.into_iter().next().map(|f| f.entry(path.clone())))
    }

    fn download(&self, path: &CloudPath, to: &mut dyn Write) -> Result<Entry> {
        let url = self.url(path, false);
        let mut response = self.run(self.request("GET", &url), ())?;
        let status = response.status().as_u16();
        if status != 200 {
            return Err(refusal(status, &mut response));
        }
        let etag = header(&response, "etag");
        let modified =
            header(&response, "last-modified").and_then(|v| crate::time::parse_http_date(&v));
        let mut body = response.body_mut().as_reader();
        let size =
            std::io::copy(&mut body, to).map_err(|e| Error::Offline(short(&e.to_string())))?;
        Ok(Entry {
            path: path.clone(),
            is_dir: false,
            size,
            modified,
            etag,
        })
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
        let url = self.url(path, false);
        let mut builder = self
            .request("PUT", &url)
            .header("Content-Type", "application/octet-stream")
            .header("Content-Length", len.to_string());
        builder = match when {
            Precondition::Any => builder,
            Precondition::Absent => builder.header("If-None-Match", "*"),
            Precondition::Matches(mark) => builder.header("If-Match", mark.as_str()),
        };
        let mut limited = from.take(len);
        let mut response = self.run(builder, ureq::SendBody::from_reader(&mut limited))?;
        let status = response.status().as_u16();
        // 409: the folder above is missing. Make it and let the caller try again.
        if !(200..300).contains(&status) {
            return Err(refusal(status, &mut response));
        }
        // Many servers answer the new mark; ask when they do not.
        if let Some(etag) = header(&response, "etag") {
            return Ok(Entry {
                path: path.clone(),
                is_dir: false,
                size: len,
                modified: Some(crate::time::now()),
                etag: Some(etag),
            });
        }
        // A later stat might identify a different writer's bytes. Never adopt its
        // validator for a chain of conditional saves.
        if matches!(when, Precondition::Matches(_)) {
            return Err(Error::Conflict);
        }
        self.stat(path)?.ok_or(Error::NotFound)
    }

    fn make_dir(&self, path: &CloudPath) -> Result<()> {
        let mut at = CloudPath::root();
        for name in path.names() {
            at = at.join(name)?;
            let url = self.url(&at, true);
            let mut response = self.run(self.request("MKCOL", &url), ())?;
            let status = response.status().as_u16();
            // 405: it is already there.
            if !(200..300).contains(&status) && status != 405 {
                return Err(refusal(status, &mut response));
            }
        }
        Ok(())
    }

    fn delete(&self, path: &CloudPath) -> Result<()> {
        if path.is_root() {
            return Err(Error::Invalid("the whole cloud cannot be deleted".into()));
        }
        let url = self.url(path, false);
        let mut response = self.run(self.request("DELETE", &url), ())?;
        let status = response.status().as_u16();
        if (200..300).contains(&status) || status == 404 {
            return Ok(());
        }
        Err(refusal(status, &mut response))
    }

    fn rename(&self, from: &CloudPath, to: &CloudPath) -> Result<()> {
        if from.is_root() || to.is_root() {
            return Err(Error::Invalid("the root cannot be moved".into()));
        }
        let builder = self
            .request("MOVE", &self.url(from, false))
            .header("Destination", self.url(to, false))
            .header("Overwrite", "F");
        let mut response = self.run(builder, ())?;
        let status = response.status().as_u16();
        if (200..300).contains(&status) {
            return Ok(());
        }
        Err(refusal(status, &mut response))
    }
}

/// Standard base64, for the `Authorization` header.
fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk.first().copied().unwrap_or(0),
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        let pick = |shift: u32| {
            let index = usize::try_from((n >> shift) & 63).unwrap_or(0);
            char::from(TABLE.get(index).copied().unwrap_or(b'A'))
        };
        out.push(pick(18));
        out.push(pick(12));
        out.push(if chunk.len() > 1 { pick(6) } else { '=' });
        out.push(if chunk.len() > 2 { pick(0) } else { '=' });
    }
    out
}

#[cfg(test)]
mod tests;
