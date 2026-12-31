// SPDX-License-Identifier: MIT
//! Account entry points for desktop apps. Only open links on an explicit user action.
//! Use link_device and working_copy on a worker thread, never the UI thread.
use crate::{account, secrets, Account, Accounts, CloudPath, Error, Kind, Mirror, Result};

pub const SIGN_IN: &str = "https://cuenta.getnodalia.com/cuenta/";
pub const CREATE_ACCOUNT: &str = "https://cuenta.getnodalia.com/cuenta/#crear";
pub const HOSTED_DAV: &str = "https://cuenta.getnodalia.com/dav/";

/// The endpoint always comes from a user's explicit hosted or custom choice.
pub fn link_device(endpoint: &str, user: &str, key: &str) -> Result<Account> {
    link_named(endpoint, user, key, "Nodalia Cloud")
}

pub(crate) fn link_named(endpoint: &str, user: &str, key: &str, name: &str) -> Result<Account> {
    let endpoint = endpoint.trim().trim_end_matches('/');
    let authority = endpoint
        .split_once("://")
        .map_or("", |(_, rest)| rest.split('/').next().unwrap_or_default());
    let local = authority.split(':').next().unwrap_or_default();
    if authority.is_empty()
        || authority.contains(['@', '\\'])
        || endpoint.contains(['?', '#'])
        || !(endpoint.starts_with("https://")
            || (endpoint.starts_with("http://") && matches!(local, "127.0.0.1" | "localhost")))
    {
        return Err(Error::Insecure);
    }
    if key.is_empty() || user.trim().is_empty() || user.contains(':') {
        return Err(Error::Unauthorized);
    }
    if account::default_path().is_none() {
        return Err(Error::Io("no configuration directory".into()));
    }
    let linked = Account::new(Kind::WebDav, name, endpoint, user);
    let backend = linked.connect(Some(key))?;
    let root = backend.stat(&CloudPath::root())?;
    if !root.is_some_and(|entry| entry.is_dir) {
        return Err(Error::NotFound);
    }
    let mut list = Accounts::load();
    if list.accounts.len() >= 32 {
        return Err(Error::Invalid("too many accounts".into()));
    }
    secrets::set_password(&linked.id, key)?;
    list.upsert(linked.clone());
    if let Err(error) = list.save() {
        secrets::forget(&linked.id)?;
        return Err(error);
    }
    Ok(linked)
}

/// None preserves offline operation and explicit per-app opt-outs.
pub fn working_copy(app: &str) -> Result<Option<Mirror>> {
    let accounts = Accounts::load();
    let Some(account) = accounts.for_app(app) else {
        return Ok(None);
    };
    let key = if account.kind == Kind::WebDav {
        secrets::password(&account.id)?
    } else {
        None
    };
    Mirror::for_account(account, key.as_deref()).map(Some)
}

#[test]
fn rejects_unsafe_addresses_before_contacting_the_server() {
    for endpoint in ["http://cloud.test/dav", "https://a@b/dav", "file:///dav"] {
        let result = link_device(endpoint, "demo", "key");
        assert!(matches!(result, Err(Error::Insecure)));
    }
}
