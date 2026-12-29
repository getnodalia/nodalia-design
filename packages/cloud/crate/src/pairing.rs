// SPDX-License-Identifier: MIT
//! Browser consent for the desktop clients. No passwords, keys or codes in URLs.
//! All network methods block and must run off the UI thread.
use crate::{device, Account, Error, Result};
use serde_json::{json, Value};
use std::time::{Duration, Instant};

/// No Debug or serialization: the private half must stay in the initiating process.
pub struct Pairing {
    origin: String,
    secret: String,
    code: String,
    approved: Option<String>,
    since: Instant,
}

/// Accept a bare origin or the server's WebDAV endpoint. No redirects, user info
/// or remote plaintext. Build all request and browser links locally.
pub fn origin(address: &str) -> Result<String> {
    let text = address.trim().trim_end_matches('/');
    let base = text.strip_suffix("/dav").unwrap_or(text);
    let (scheme, host) = base.split_once("://").ok_or(Error::Insecure)?;
    let domain = if let Some((domain, port)) = host.split_once(':') {
        if !matches!(port.parse::<u16>(), Ok(1..)) || !port.bytes().all(|c| c.is_ascii_digit()) {
            return Err(Error::Insecure);
        }
        domain
    } else {
        host
    };
    let loopback = matches!(domain, "localhost" | "127.0.0.1");
    let allowed = scheme == "https" || (scheme == "http" && loopback);
    if !allowed || domain.len() > 253 || !domain.split('.').all(valid_label) {
        return Err(Error::Insecure);
    }
    Ok(base.to_owned())
}

fn valid_label(label: &str) -> bool {
    !label.is_empty()
        && label.len() <= 63
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-')
}

fn post(origin: &str, action: &str, data: Value) -> Result<Value> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .max_redirects(0)
        .http_status_as_error(false)
        .build()
        .into();
    let mut response = agent
        .post(format!("{origin}/cuenta/api/link/{action}"))
        .header("Content-Type", "application/json")
        .header("Origin", origin)
        .send(data.to_string().as_bytes())
        .map_err(|_| Error::Offline("device connection failed".into()))?;
    match response.status().as_u16() {
        200 => {}
        401 | 403 => return Err(Error::Unauthorized),
        status => return Err(Error::Server(status, "device link unavailable".into())),
    }
    let text = response
        .body_mut()
        .with_config()
        .limit(4096)
        .read_to_string()
        .map_err(|_| Error::Invalid("invalid link response".into()))?;
    serde_json::from_str(&text).map_err(|_| Error::Invalid("invalid link data".into()))
}

fn field(data: &Value, key: &str, len: std::ops::RangeInclusive<usize>) -> Result<String> {
    let value = data.get(key).and_then(Value::as_str).unwrap_or_default();
    if !len.contains(&value.len())
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
    {
        return Err(Error::Invalid("invalid device field".into()));
    }
    Ok(value.to_string())
}

impl Pairing {
    pub fn begin(address: &str, app: &str) -> Result<Self> {
        let origin = origin(address)?;
        let since = Instant::now();
        let data = post(&origin, "begin", json!({"app": app}))?;
        Ok(Self {
            origin,
            secret: field(&data, "device_code", 43..=43)?,
            code: field(&data, "user_code", 11..=11)?,
            approved: None,
            since,
        })
    }

    pub fn code(&self) -> &str {
        &self.code
    }

    pub fn url(&self) -> String {
        format!("{}/cuenta/#vincular", self.origin)
    }

    pub fn expired(&self) -> bool {
        self.since.elapsed() >= Duration::from_secs(300)
    }

    pub fn approved(&self) -> Option<&str> {
        self.approved.as_deref()
    }

    /// Show the verified account name before allowing finish.
    pub fn check(&mut self) -> Result<()> {
        self.approved = None;
        let reply = post(&self.origin, "check", json!({"device_code": self.secret}))?;
        match reply.get("state").and_then(Value::as_str) {
            Some("pending") => Ok(()),
            Some("approved") => {
                self.approved = Some(field(&reply, "name", 3..=40)?);
                Ok(())
            }
            _ => Err(Error::Unauthorized),
        }
    }

    pub fn cancel(self) -> Result<()> {
        post(&self.origin, "cancel", json!({"device_code": self.secret}))?;
        Ok(())
    }

    fn exchange(self) -> Result<(String, String, String, String)> {
        let name = self.approved.ok_or(Error::Unauthorized)?;
        let data = post(
            &self.origin,
            "finish",
            json!({"device_code": self.secret, "name": name}),
        )?;
        let login = field(&data, "user", 22..=22)?;
        let key = field(&data, "token", 43..=43)?;
        let dav = format!("{}/dav", self.origin);
        Ok((dav, login, key, name))
    }

    pub fn finish(self) -> Result<Account> {
        let (dav, login, key, name) = self.exchange()?;
        device::link_named(&dav, &login, &key, &format!("Nodalia Cloud · {name}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_private_origin_or_its_dav_root() {
        let local = "http://127.0.0.1:8787";
        assert_eq!(origin(&format!("{local}/dav/")).as_deref(), Ok(local));
        assert!(origin("https://nas.example:8443/").is_ok());
        for url in [
            "https://a@b",
            "http://localhost.test",
            "http://10.0.0.1",
            "https://a?x",
            "https://a/b",
            "https://a:0",
            "https://a#x",
        ] {
            assert!(origin(url).is_err());
        }
    }

    #[test]
    fn hostile_responses_cannot_supply_extra_fields_in_a_device_identifier() {
        assert!(field(&json!({"name":"bad:header"}), "name", 3..=40).is_err());
        assert!(field(&json!({"name":"ok_user"}), "name", 3..=40).is_ok());
        assert!(field(&json!({}), "user", 22..=22).is_err());
    }
}

#[cfg(all(test, target_os = "linux"))]
#[test]
fn desktop_round_trip() -> std::result::Result<(), Box<dyn std::error::Error>> {
    use crate::{Backend, CloudPath, Precondition, WebDav};
    use std::io::{BufRead, BufReader, Write};
    use std::process::{Command, Stdio};

    // Isolated browser session and database. Do not write to the real OS keychain.
    let script = r#"
from test_accounts import Accounts
case = Accounts()
case.setUp()
try:
    case.register()
    print(case.app.origin, flush=True)
    case.post("link/approve", {"code":input()})
    print("ready", flush=True)
    user = input()
    case.post("revoke", {"user":user})
finally:
    case.doCleanups()
"#;
    let mut child = Command::new("python3")
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../server"))
        .args(["-c", script])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut lines = BufReader::new(child.stdout.take().ok_or("no output")?).lines();
    let mut input = child.stdin.take().ok_or("no input")?;
    let base = lines.next().ok_or("no server")??;
    let mut link = Pairing::begin(&base, "letra")?;
    link.check()?;
    assert_eq!(link.approved(), None);
    writeln!(input, "{}", link.code())?;
    assert_eq!(lines.next().ok_or("no consent")??, "ready");
    link.check()?;
    assert_eq!(link.approved(), Some("demo"));
    let (url, user, key, _) = link.exchange()?;
    let dav = WebDav::new(&url, &CloudPath::root(), &user, Some(&key))?;
    assert!(dav.stat(&CloudPath::root())?.is_some_and(|e| e.is_dir));
    let path = CloudPath::parse("/Práctica 1.docx")?;
    let bytes = b"desktop round trip";
    let len = bytes.len() as u64;
    dav.upload(&path, &mut &bytes[..], len, &Precondition::Absent)?;
    assert_eq!(dav.list(&CloudPath::root())?[0].path, path);
    let mut copy = Vec::new();
    dav.download(&path, &mut copy)?;
    assert_eq!(copy.as_slice(), bytes);
    use crate::copies::{destination, download, download_version, update, upload_new};
    let root = CloudPath::root();
    for ext in ["docx", "xlsx", "pptx"] {
        let doc = destination(&root, "Medición", ext)?;
        upload_new(&dav, &doc, bytes)?;
        assert_eq!(upload_new(&dav, &doc, b"other"), Err(Error::Conflict));
        let (_, tag) = download_version(&dav, &doc)?;
        let tag = tag.ok_or("missing validator")?;
        let next = update(&dav, &doc, &tag, b"saved")?;
        assert_eq!(update(&dav, &doc, &tag, bytes), Err(Error::Conflict));
        assert_eq!(download(&dav, &doc)?.as_slice(), b"saved");
        update(&dav, &doc, &next, bytes)?;
    }
    writeln!(input, "{user}")?;
    assert!(child.wait()?.success());
    Ok(())
}
