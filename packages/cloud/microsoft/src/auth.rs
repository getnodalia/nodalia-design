// SPDX-License-Identifier: MIT
//! Public client. Register http://localhost as a desktop redirect in Microsoft Entra.
use crate::transport::{field, json, Api, Call, Http, LOGIN};
use crate::{Client, Error, Result};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use sha2::{Digest, Sha256};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::{Duration, Instant};
use url::{form_urlencoded, Url};

pub struct SignIn {
    id: String,
    verifier: String,
    state: String,
    port: u16,
    socket: TcpListener,
}
fn nonce() -> Result<String> {
    let mut b = [0u8; 32];
    getrandom::fill(&mut b).map_err(|_| Error::Config)?;
    Ok(B64.encode(b))
}
fn encode(v: &[(&str, &str)]) -> String {
    form_urlencoded::Serializer::new(String::new())
        .extend_pairs(v.iter().copied())
        .finish()
}

impl SignIn {
    pub fn configured() -> Option<String> {
        let runtime = match std::env::var("NODALIA_MICROSOFT_CLIENT_ID") {
            Ok(id) => Some(id),
            Err(std::env::VarError::NotPresent) => None,
            Err(std::env::VarError::NotUnicode(_)) => return None,
        };
        Self::resolve_id(runtime, option_env!("NODALIA_MICROSOFT_CLIENT_ID"))
    }
    pub(crate) fn resolve_id(runtime: Option<String>, build: Option<&str>) -> Option<String> {
        // Public desktop client ID also published at getnodalia.com/.well-known/.
        // An explicitly empty or invalid override must never select a different app.
        let id = runtime.unwrap_or_else(|| {
            build
                .unwrap_or("b9c50883-0237-4c59-a181-6f472e90824e")
                .to_owned()
        });
        Self::valid_id(&id).then_some(id)
    }
    pub fn valid_id(s: &str) -> bool {
        s.len() == 36
            && s != "00000000-0000-0000-0000-000000000000"
            && s.bytes().enumerate().all(|(i, b)| {
                if matches!(i, 8 | 13 | 18 | 23) {
                    b == b'-'
                } else {
                    b.is_ascii_hexdigit()
                }
            })
    }
    pub fn begin(id: String) -> Result<Self> {
        if !Self::valid_id(&id) {
            return Err(Error::Config);
        }
        let socket = TcpListener::bind(("127.0.0.1", 0)).map_err(|_| Error::Callback)?;
        socket.set_nonblocking(true).map_err(|_| Error::Callback)?;
        let port = socket.local_addr().map_err(|_| Error::Callback)?.port();
        Ok(Self {
            id,
            verifier: nonce()?,
            state: nonce()?,
            port,
            socket,
        })
    }
    fn redirect(&self) -> String {
        format!("http://localhost:{}/", self.port)
    }
    pub fn browser_url(&self) -> String {
        let challenge = B64.encode(Sha256::digest(self.verifier.as_bytes()));
        let query = encode(&[
            ("client_id", &self.id),
            ("response_type", "code"),
            ("response_mode", "query"),
            ("redirect_uri", &self.redirect()),
            ("scope", "https://graph.microsoft.com/Files.ReadWrite"),
            ("state", &self.state),
            ("code_challenge", &challenge),
            ("code_challenge_method", "S256"),
            ("prompt", "select_account"),
        ]);
        format!("{LOGIN}/authorize?{query}")
    }
    /// Consumes the single-use grant. No browser cookies or tokens are persisted.
    pub fn finish(self, cancelled: impl Fn() -> bool) -> Result<Client> {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(240) && !cancelled() {
            match self.socket.accept() {
                Ok((mut stream, _)) => {
                    if let Some(result) = self.read_callback(&mut stream) {
                        let _=stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\nNodalia Office - Return to the app. / Vuelve a la aplicacion.");
                        drop(stream);
                        if cancelled() {
                            return Err(Error::Cancelled);
                        }
                        return self.exchange(&result?);
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(70))
                }
                Err(_) => return Err(Error::Callback),
            }
        }
        Err(Error::Cancelled)
    }
    fn read_callback(&self, stream: &mut TcpStream) -> Option<Result<String>> {
        stream.set_nonblocking(false).ok()?;
        stream.set_read_timeout(Some(Duration::from_secs(1))).ok()?;
        stream
            .set_write_timeout(Some(Duration::from_secs(1)))
            .ok()?;
        let mut reader = BufReader::new(stream.take(16384));
        let mut line = String::new();
        let start = Instant::now();
        loop {
            if start.elapsed() > Duration::from_secs(2) {
                return None;
            }
            let n = reader.read_line(&mut line).ok()?;
            if n == 0 {
                return None;
            }
            if line.ends_with("\r\n\r\n") {
                break;
            }
        }
        parse_callback(&line, self.port, &self.state)
    }
    fn exchange(&self, code: &str) -> Result<Client> {
        let body = encode(&[
            ("client_id", &self.id),
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", &self.redirect()),
            ("code_verifier", &self.verifier),
        ]);
        let bytes = Http::new()
            .send(Call {
                method: "POST",
                url: &format!("{LOGIN}/token"),
                bearer: None,
                session: None,
                mime: "application/x-www-form-urlencoded",
                body: body.as_bytes(),
                limit: 65536,
            })
            .map_err(|e| {
                if e == Error::Unsupported {
                    Error::Permission
                } else {
                    e
                }
            })?;
        let j = json(&bytes)?;
        if !field(&j, "token_type")?.eq_ignore_ascii_case("bearer") {
            return Err(Error::Invalid);
        }
        Client::new(
            j["access_token"].as_str().ok_or(Error::Invalid)?.into(),
            j["expires_in"].as_u64().ok_or(Error::Invalid)?,
        )
    }
}

pub(crate) fn parse_callback(raw: &str, port: u16, state: &str) -> Option<Result<String>> {
    let mut lines = raw.lines();
    let mut first = lines.next()?.split_ascii_whitespace();
    if first.next()? != "GET" {
        return None;
    }
    let path = first.next()?;
    if !path.starts_with("/?") {
        return None;
    }
    let mut hosts = lines
        .filter_map(|l| l.split_once(':'))
        .filter(|(k, _)| k.eq_ignore_ascii_case("Host"));
    if hosts.next()?.1.trim() != format!("localhost:{port}") || hosts.next().is_some() {
        return None;
    }
    let u = Url::parse(&format!("http://localhost:{port}{path}")).ok()?;
    let mut states = u.query_pairs().filter(|(k, _)| k == "state");
    if states.next()?.1 != state || states.next().is_some() {
        return None;
    }
    if let Some((_, error)) = u.query_pairs().find(|(k, _)| k == "error") {
        // Never show, log or store the raw description. It can contain account data.
        let description = u.query_pairs().find(|(k, _)| k == "error_description");
        let code = description
            .as_ref()
            .and_then(|(_, s)| s.split_once(':'))
            .map(|(c, _)| c);
        return Some(Err(match code {
            Some("AADSTS90094" | "AADSTS90095") => Error::AdminConsent,
            Some("AADSTS65004") => Error::ConsentDenied,
            _ if error == "access_denied" => Error::ConsentDenied,
            _ => Error::Permission,
        }));
    }
    let mut codes = u.query_pairs().filter(|(k, _)| k == "code");
    let code = codes.next()?.1;
    if code.is_empty() || codes.next().is_some() {
        return None;
    }
    Some(Ok(code.into_owned()))
}
