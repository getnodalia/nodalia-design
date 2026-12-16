// SPDX-License-Identifier: MIT
//! The passwords of the person's clouds, in the system keychain under one service the whole
//! suite shares, so a cloud added in the Launcher or in one app works in every other.
//!
//! A password is never written to disk by this crate, never logged and never put in an error.
//! The keychain can be slow (an unlock prompt) or missing (a bare Linux session): call these
//! from a worker thread and expect [`crate::Error::Keychain`].

use crate::{short, Error, Result};

const SERVICE: &str = "Nodalia Cloud";

/// The password saved for the account, or `None`.
pub fn password(account_id: &str) -> Result<Option<String>> {
    store::read(account_id)
}

/// Saves the password, replacing what was there.
pub fn set_password(account_id: &str, password: &str) -> Result<()> {
    store::write(account_id, password)
}

/// Forgets the password. Nothing saved is not an error.
pub fn forget(account_id: &str) -> Result<()> {
    store::delete(account_id)
}

fn describe(text: &str) -> Error {
    Error::Keychain(short(text))
}

/// macOS asks for the login password whenever the app that made a Keychain item is a different
/// build, and every update of an ad hoc signed app is one. `nodalia-secrets` saves the item so
/// that a new build, and every other Nodalia app, reads it silently.
#[cfg(target_os = "macos")]
mod store {
    use super::{describe, Result, SERVICE};

    pub fn read(id: &str) -> Result<Option<String>> {
        nodalia_secrets::get(SERVICE, id).map_err(|e| describe(&e.to_string()))
    }

    pub fn write(id: &str, password: &str) -> Result<()> {
        nodalia_secrets::set(SERVICE, id, password).map_err(|e| describe(&e.to_string()))
    }

    pub fn delete(id: &str) -> Result<()> {
        nodalia_secrets::delete(SERVICE, id).map_err(|e| describe(&e.to_string()))
    }
}

#[cfg(not(target_os = "macos"))]
mod store {
    use super::{describe, Result, SERVICE};

    // The keychain's own variants carry platform messages only, never the secret.
    fn entry(id: &str) -> Result<keyring::Entry> {
        keyring::Entry::new(SERVICE, id).map_err(|e| describe(&e.to_string()))
    }

    pub fn read(id: &str) -> Result<Option<String>> {
        match entry(id)?.get_password() {
            Ok(k) => Ok(Some(k)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(describe(&e.to_string())),
        }
    }

    pub fn write(id: &str, password: &str) -> Result<()> {
        entry(id)?
            .set_password(password)
            .map_err(|e| describe(&e.to_string()))
    }

    pub fn delete(id: &str) -> Result<()> {
        match entry(id)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(describe(&e.to_string())),
        }
    }
}
