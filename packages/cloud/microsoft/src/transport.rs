// SPDX-License-Identifier: MIT
use super::{Client, Error, Result};
use serde_json::Value;
use std::time::Duration;
use ureq::http::Request;

pub(crate) const GRAPH: &str = "https://graph.microsoft.com/v1.0";
pub(crate) const LOGIN: &str = "https://login.microsoftonline.com/common/oauth2/v2.0";
const JSON_LIMIT: u64 = 2 * 1024 * 1024;
pub(crate) const FILE_LIMIT: u64 = 64 * 1024 * 1024;

pub(crate) struct Call<'a> {
    pub method: &'static str,
    pub url: &'a str,
    pub bearer: Option<&'a str>,
    pub session: Option<&'a str>,
    pub mime: &'static str,
    pub body: &'a [u8],
    pub limit: u64,
}
pub(crate) trait Api: Send + Sync {
    fn send(&self, call: Call<'_>) -> Result<Vec<u8>>;
}

pub(crate) struct Http(ureq::Agent);
impl Http {
    pub(crate) fn new() -> Self {
        Self(
            ureq::Agent::config_builder()
                .max_redirects(0)
                .http_status_as_error(false)
                .timeout_global(Some(Duration::from_secs(60)))
                .timeout_connect(Some(Duration::from_secs(10)))
                .build()
                .into(),
        )
    }
}

pub(crate) fn failure(status: u16, body: &[u8], delay: Option<u64>) -> Error {
    // Do not surface server-provided messages, pre-authenticated links or tokens.
    let json: Value = serde_json::from_slice(body).unwrap_or_default();
    let err = &json["error"];
    let conflict = [
        err.get("code"),
        err.pointer("/innerError/code"),
        err.pointer("/innererror/code"),
    ]
    .into_iter()
    .flatten()
    .filter_map(Value::as_str)
    .any(|s| matches!(s, "accessConflict" | "invalidSessionAccessConflict"));
    match status {
        401 => Error::Expired,
        403 => Error::Permission,
        404 | 410 => Error::Missing,
        423 => Error::Locked,
        429 | 503 => Error::Busy(delay.unwrap_or(30).max(1)),
        _ if conflict => Error::Locked,
        409 | 412 => Error::Changed,
        _ if err["code"]
            .as_str()
            .is_some_and(|s| s.starts_with("invalidSession")) =>
        {
            Error::Expired
        }
        400 | 405 | 415 | 501 => Error::Unsupported,
        _ => Error::Offline,
    }
}

impl Api for Http {
    fn send(&self, call: Call<'_>) -> Result<Vec<u8>> {
        let mut builder = Request::builder()
            .method(call.method)
            .uri(call.url)
            .header("User-Agent", "Nodalia-Office")
            .header("Content-Type", call.mime);
        if let Some(token) = call.bearer {
            if !call.url.starts_with("https://graph.microsoft.com/v1.0/") {
                return Err(Error::Invalid);
            }
            builder = builder.header("Authorization", format!("Bearer {token}"));
        }
        if let Some(id) = call.session {
            builder = builder.header("workbook-session-id", id);
        }
        let req = builder.body(call.body).map_err(|_| Error::Invalid)?;
        let mut res = self.0.run(req).map_err(|_| Error::Offline)?;
        let status = res.status().as_u16();
        if !(200..300).contains(&status) {
            let delay = res
                .headers()
                .get("Retry-After")
                .and_then(|v| v.to_str().ok()?.parse().ok());
            let bytes = res
                .body_mut()
                .with_config()
                .limit(65536)
                .read_to_vec()
                .unwrap_or_default();
            return Err(failure(status, &bytes, delay));
        }
        if status == 202 {
            return Err(Error::Unconfirmed);
        }
        let body = res
            .body_mut()
            .with_config()
            .limit(call.limit + 1)
            .read_to_vec()
            .map_err(|_| Error::Invalid)?;
        if body.len() as u64 > call.limit {
            return Err(Error::TooLarge);
        }
        Ok(body)
    }
}

pub(crate) fn json(bytes: &[u8]) -> Result<Value> {
    serde_json::from_slice(bytes).map_err(|_| Error::Invalid)
}

pub(crate) fn field<'a>(v: &'a Value, key: &str) -> Result<&'a str> {
    v.get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty() && s.len() <= 4096 && !s.chars().any(char::is_control))
        .ok_or(Error::Invalid)
}

impl Client {
    pub(crate) fn request(
        &self,
        method: &'static str,
        path: &str,
        session: Option<&str>,
        body: Option<Value>,
    ) -> Result<Value> {
        if self.expired() {
            return Err(Error::Expired);
        }
        let url = format!("{GRAPH}/{path}");
        let bytes = body.map(|v| v.to_string()).unwrap_or_default();
        let data = self.0.api.send(Call {
            url: &url,
            method,
            session,
            bearer: Some(&self.0.token),
            mime: "application/json",
            body: bytes.as_bytes(),
            limit: JSON_LIMIT,
        })?;
        if data.is_empty() {
            Ok(Value::Null)
        } else {
            json(&data)
        }
    }
}
