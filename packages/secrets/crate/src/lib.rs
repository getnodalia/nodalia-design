// SPDX-License-Identifier: MIT
//! Where a Nodalia app keeps a secret (an API key, a token) on macOS.
//!
//! # The problem this solves
//!
//! A Keychain item made by an app can be read by that app without asking, and by any other
//! program only after the person types their login password. "That app" is the app's *code
//! identity*. Nodalia's macOS builds are signed ad hoc (there is no paid Developer ID), and an
//! ad hoc identity is the hash of that exact build, so every update is a different app to the
//! Keychain: after each update macOS asks "Código wants to use confidential information stored
//! in your keychain" and wants the password. The Keychain also pins each item to the code hash
//! of its creator (the partition ID) whatever the access list says, and that cannot be changed
//! afterwards without the password either. A macOS runner showed both.
//!
//! # What this crate does instead
//!
//! The item is made and read by Apple's own `/usr/bin/security`, whose identity never changes.
//! It is saved with `-A` (no application restriction) and so carries the `apple-tool:`
//! partition, which `security` itself satisfies, so a new build of an app reads it by asking
//! `security`, silently. The secret travels to `security` on its standard input, never in an
//! argument list. What this costs is stated plainly: any program running as the same person,
//! while the login Keychain is unlocked, can read the item without a prompt. That is the
//! protection a `0600` file has. What is kept is the encryption at rest by the login Keychain
//! (an offline copy of the disk reveals nothing) and that the secret is never written to a file,
//! a log or an error.
//!
//! Items made by older builds through `keyring` are migrated the first time they are read: the
//! person is asked once more, the secret moves to the new item (stored under the service name
//! plus `.secrets`, so the two never meet) and the old one is deleted if the Keychain lets us.
//!
//! Other systems are not handled here: Linux (Secret Service) and Windows (Credential Manager)
//! have no per-build identity and the apps keep using `keyring` there.
//!
//! Every call can block (a locked Keychain, a prompt): call it from a worker thread.

#![forbid(unsafe_code)]

use std::fmt;

/// What went wrong, in words fit for a Preferences line. It never contains the secret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    message: String,
    unsupported: bool,
}

impl Error {
    #[cfg(any(target_os = "macos", test))]
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Error {
            message: message.into(),
            unsupported: false,
        }
    }

    /// The error every system without a macOS Keychain answers.
    pub fn unsupported() -> Self {
        Error {
            message: "the macOS Keychain is not available on this system".into(),
            unsupported: true,
        }
    }

    /// True on a system that is not macOS.
    pub fn is_unsupported(&self) -> bool {
        self.unsupported
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

#[cfg(any(target_os = "macos", test))]
mod text;

#[cfg(target_os = "macos")]
mod macos;

/// The secret saved for `service` and `account`, or `None` when there is none.
///
/// An item made by an older build is migrated on the way (see the crate documentation); that
/// is the only case that can ask the person for their password.
pub fn get(service: &str, account: &str) -> Result<Option<String>> {
    #[cfg(target_os = "macos")]
    return macos::get(service, account);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (service, account);
        Err(Error::unsupported())
    }
}

/// Saves `secret`, replacing what was there.
pub fn set(service: &str, account: &str, secret: &str) -> Result<()> {
    #[cfg(target_os = "macos")]
    return macos::set(service, account, secret);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (service, account, secret);
        Err(Error::unsupported())
    }
}

/// Forgets the secret. Nothing saved is not an error.
pub fn delete(service: &str, account: &str) -> Result<()> {
    #[cfg(target_os = "macos")]
    return macos::delete(service, account);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (service, account);
        Err(Error::unsupported())
    }
}

#[cfg(all(test, not(target_os = "macos")))]
mod tests {
    use super::*;

    #[test]
    fn other_systems_say_so_instead_of_pretending() {
        let e = get("s", "a").unwrap_err();
        assert!(e.is_unsupported());
        assert!(set("s", "a", "k").unwrap_err().is_unsupported());
        assert!(delete("s", "a").unwrap_err().is_unsupported());
        assert!(!Error::new("x").is_unsupported());
    }
}
