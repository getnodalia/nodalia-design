// SPDX-License-Identifier: MIT
//! Blocking operations for native Office clients. Run on a worker, never on a UI thread.
//! No refresh tokens, file paths, e-mail scopes or Nodalia account required.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod auth;
mod drive;
mod excel;
mod transport;

pub use auth::SignIn;
pub use drive::{Document, Format};
pub use excel::{Cell, Edit, Grid, Sheet, Workbook};
use std::sync::Arc;
use std::time::{Duration, Instant};
use transport::{Api, Http};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error {
    Config,
    Link,
    Cancelled,
    Callback,
    Expired,
    AdminConsent,
    ConsentDenied,
    Permission,
    Offline,
    Invalid,
    TooLarge,
    WrongType,
    Changed,
    Locked,
    Busy(u64),
    Unsupported,
    Address,
    Value,
    Unconfirmed,
    Missing,
}
pub type Result<T> = std::result::Result<T, Error>;

/// The token is process-local, not printable or serializable. Clones share a single grant.
#[derive(Clone)]
pub struct Client(Arc<Grant>);
struct Grant {
    token: String,
    until: Instant,
    api: Box<dyn Api>,
}
impl Client {
    fn new(token: String, seconds: u64) -> Result<Self> {
        if token.is_empty()
            || token.len() > 32_768
            || !token.bytes().all(|b| b.is_ascii_graphic())
            || seconds <= 30
        {
            return Err(Error::Invalid);
        }
        Ok(Self(Arc::new(Grant {
            token,
            until: Instant::now() + Duration::from_secs(seconds.min(86400) - 30),
            api: Box::new(Http::new()),
        })))
    }
    pub fn expired(&self) -> bool {
        Instant::now() >= self.0.until
    }
}

#[cfg(test)]
mod tests;
