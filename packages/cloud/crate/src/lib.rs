// SPDX-License-Identifier: MIT
//! Files in the person's own cloud, for every Nodalia app.
//!
//! The person connects a cloud once (a WebDAV server such as Nextcloud, ownCloud or a NAS, or a
//! folder another program already keeps in sync) and every app sees the same files. Nodalia has
//! no servers in between.
//!
//! * [`Accounts`] is the list of clouds, kept in one small file the whole suite shares
//!   (`…/nodalia/cloud.json`), so the Launcher and every app read and edit the same thing. It
//!   holds no secret; passwords live in the system keychain ([`secrets`]).
//! * [`Backend`] is what a cloud can do: list, read, write on a condition, rename, delete.
//!   [`WebDav`] and [`Folder`] implement it.
//! * [`Mirror`] is the local working copy: an app opens and saves a local file, the upload is
//!   queued, and a file someone else changed meanwhile is never overwritten: the local version
//!   goes up beside it as a conflict copy.
//!
//! Every call that touches a backend or the keychain can block: call it from a worker thread.
//!
//! ```no_run
//! use nodalia_cloud::{Accounts, CloudPath, Mirror};
//!
//! # fn demo() -> nodalia_cloud::Result<()> {
//! let accounts = Accounts::load();
//! let Some(account) = accounts.for_app("celdas") else { return Ok(()) };
//! let password = nodalia_cloud::secrets::password(&account.id).ok().flatten();
//! let mut mirror = Mirror::for_account(account, password.as_deref())?;
//! let path = CloudPath::parse("/Budget/2027.xlsx")?;
//! let opened = mirror.open(&path)?;
//! // … the app edits and saves `opened.local` …
//! let _ = mirror.save(&path)?;
//! # Ok(())
//! # }
//! ```

#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unimplemented,
    clippy::todo,
    clippy::unreachable
)]

pub mod account;
pub mod backend;
pub mod browser;
pub mod copies;
pub mod device;
pub mod folder;
pub mod mirror;
pub mod pairing;

pub mod path;
pub mod secrets;
mod time;
pub mod webdav;

#[cfg(test)]
mod testing;

pub use account::{Account, Accounts, Kind};
pub use backend::{Backend, Entry, Precondition};
pub use browser::{Browser, Event};
pub use folder::Folder;
pub use mirror::{Listed, Listing, Mirror, Opened, Saved, State};

pub use path::CloudPath;
pub use webdav::{address_safety, AddressSafety, WebDav};

/// Why a cloud call did not do what was asked. It never contains a password.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The cloud could not be reached: no network, a timeout, a server that is down.
    Offline(String),
    /// 401 or 403: the user name or password is wrong, or may not do this.
    Unauthorized,
    /// There is nothing at that path.
    NotFound,
    /// The condition of a write did not hold: someone else changed or created the file.
    Conflict,
    /// The password would travel unencrypted to a server that is not on this network.
    Insecure,
    /// The cloud answered something else that means no.
    Server(u16, String),
    /// This computer's disk said no.
    Io(String),
    /// The system keychain could not keep or give the password.
    Keychain(String),
    /// A path, an address or an answer that cannot be used.
    Invalid(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Offline(why) => write!(f, "the cloud could not be reached: {why}"),
            Error::Unauthorized => f.write_str("the cloud refused the user name or password"),
            Error::NotFound => f.write_str("there is no such file in the cloud"),
            Error::Conflict => f.write_str("the file was changed by someone else"),
            Error::Insecure => f.write_str(
                "the address must start with https:// unless the server is on this network",
            ),
            Error::Server(status, why) => write!(f, "the cloud answered {status}: {why}"),
            Error::Io(why) => write!(f, "this computer could not read or write the file: {why}"),
            Error::Keychain(why) => write!(f, "the system keychain said no: {why}"),
            Error::Invalid(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(short(&e.to_string()))
    }
}

pub type Result<T> = std::result::Result<T, Error>;

/// A message cut to a length fit for one line of interface.
pub(crate) fn short(text: &str) -> String {
    const MAX: usize = 200;
    if text.chars().count() <= MAX {
        return text.to_string();
    }
    let mut out: String = text.chars().take(MAX).collect();
    out.push('…');
    out
}
