// SPDX-License-Identifier: MIT
//! The person's clouds, kept in one small JSON file the whole suite shares
//! (`…/nodalia/cloud.json`). The Launcher and every app read and write the same file, so a cloud
//! is connected once. The file holds no secret: passwords are in the keychain ([`crate::secrets`]).
//!
//! An app can be pointed at another cloud, or at none, without touching the others:
//! `…/nodalia/apps/<app>.json` holds that app's own choice.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use serde_json::{json, Value};

use crate::backend::Backend;
use crate::{CloudPath, Error, Folder, Result, WebDav};

/// Most accounts read from the file: one edited by hand never makes an app slow.
const MAX_ACCOUNTS: usize = 32;

/// What kind of storage an account is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A WebDAV server: Nextcloud, ownCloud, a NAS.
    WebDav,
    /// A folder on this computer that another program keeps in sync.
    Folder,
}

impl Kind {
    pub fn id(self) -> &'static str {
        match self {
            Kind::WebDav => "webdav",
            Kind::Folder => "folder",
        }
    }

    pub fn from_id(id: &str) -> Option<Kind> {
        match id {
            "webdav" => Some(Kind::WebDav),
            "folder" => Some(Kind::Folder),
            _ => None,
        }
    }
}

/// One cloud the person connected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    /// Stable, made once; the keychain and the local cache are filed under it.
    pub id: String,
    /// What the person called it: "Home NAS".
    pub name: String,
    pub kind: Kind,
    /// The server's WebDAV address, or the folder's full path.
    pub address: String,
    /// The user name on the server; empty for a folder.
    pub user: String,
    /// A folder inside the account to use instead of all of it.
    pub root: CloudPath,
}

static COUNTER: AtomicU64 = AtomicU64::new(0);

pub(crate) fn new_id() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("c{nanos:x}{:x}{n:x}", std::process::id())
}

impl Account {
    pub fn new(kind: Kind, name: &str, address: &str, user: &str) -> Account {
        Account {
            id: new_id(),
            name: name.trim().to_string(),
            kind,
            address: address.trim().trim_end_matches('/').to_string(),
            user: user.trim().to_string(),
            root: CloudPath::root(),
        }
    }

    /// The storage behind the account. Nothing is sent yet.
    pub fn connect(&self, password: Option<&str>) -> Result<Arc<dyn Backend>> {
        Ok(match self.kind {
            Kind::WebDav => Arc::new(WebDav::new(
                &self.address,
                &self.root,
                &self.user,
                password,
            )?),
            Kind::Folder => {
                let mut dir = PathBuf::from(&self.address);
                for name in self.root.names() {
                    dir.push(name);
                }
                Arc::new(Folder::new(&dir)?)
            }
        })
    }

    /// Where this account's working copies live on this computer.
    pub fn cache_dir(&self) -> Option<PathBuf> {
        Some(cache_root()?.join(file_safe(&self.id)))
    }

    fn to_json(&self) -> Value {
        json!({
            "id": self.id,
            "name": self.name,
            "kind": self.kind.id(),
            "address": self.address,
            "user": self.user,
            "root": self.root.to_string(),
        })
    }

    fn from_json(v: &Value) -> Option<Account> {
        let text = |key: &str| v.get(key).and_then(Value::as_str).map(str::trim);
        let id = text("id").filter(|id| !id.is_empty() && id.len() <= 64)?;
        let address = text("address").filter(|a| !a.is_empty())?;
        Some(Account {
            id: id.to_string(),
            name: text("name").unwrap_or("").to_string(),
            kind: Kind::from_id(text("kind")?)?,
            address: address.to_string(),
            user: text("user").unwrap_or("").to_string(),
            root: text("root")
                .and_then(|r| CloudPath::parse(r).ok())
                .unwrap_or_default(),
        })
    }
}

/// Every cloud the person connected, and which one a new file goes to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Accounts {
    pub accounts: Vec<Account>,
    /// The id of the default account. `None`, or an id that is gone, means the first one.
    pub default: Option<String>,
}

impl Accounts {
    pub fn get(&self, id: &str) -> Option<&Account> {
        self.accounts.iter().find(|a| a.id == id)
    }

    /// The account files go to unless the app says otherwise.
    pub fn default_account(&self) -> Option<&Account> {
        self.default
            .as_deref()
            .and_then(|id| self.get(id))
            .or_else(|| self.accounts.first())
    }

    /// Adds the account, or replaces the one with the same id.
    pub fn upsert(&mut self, account: Account) {
        match self.accounts.iter_mut().find(|a| a.id == account.id) {
            Some(slot) => *slot = account,
            None => self.accounts.push(account),
        }
    }

    /// Takes the account out of the list. Its password and cache are the caller's to remove.
    pub fn remove(&mut self, id: &str) -> Option<Account> {
        let at = self.accounts.iter().position(|a| a.id == id)?;
        if self.default.as_deref() == Some(id) {
            self.default = None;
        }
        Some(self.accounts.remove(at))
    }

    pub fn to_json(&self) -> Value {
        json!({
            "version": 1,
            "default": self.default,
            "accounts": self.accounts.iter().map(Account::to_json).collect::<Vec<_>>(),
        })
    }

    /// Reads accounts, skipping anything not understood: a file from a newer version, or one
    /// edited by hand, never stops an app.
    pub fn from_json(v: &Value) -> Accounts {
        let mut accounts: Vec<Account> = Vec::new();
        for item in v
            .get("accounts")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if accounts.len() >= MAX_ACCOUNTS {
                break;
            }
            if let Some(account) = Account::from_json(item) {
                if !accounts.iter().any(|a| a.id == account.id) {
                    accounts.push(account);
                }
            }
        }
        let default = v
            .get("default")
            .and_then(Value::as_str)
            .filter(|id| accounts.iter().any(|a| a.id == *id))
            .map(str::to_string);
        Accounts { accounts, default }
    }

    pub fn load_from(path: &Path) -> Accounts {
        read_json(path).map_or_else(Accounts::default, |v| Accounts::from_json(&v))
    }

    /// Writes the file whole or not at all.
    pub fn save_to(&self, path: &Path) -> Result<()> {
        write_json(path, &self.to_json())
    }

    pub fn load() -> Accounts {
        default_path().map_or_else(Accounts::default, |p| Accounts::load_from(&p))
    }

    pub fn save(&self) -> Result<()> {
        match default_path() {
            Some(p) => self.save_to(&p),
            None => Ok(()),
        }
    }

    /// The account `app` should use: its own choice when it made one, else the default.
    pub fn for_app(&self, app: &str) -> Option<&Account> {
        match config_dir().map(|dir| AppChoice::load_from(&app_path(&dir, app))) {
            Some(choice) => self.resolve(&choice),
            None => self.default_account(),
        }
    }

    /// What `choice` means with these accounts.
    pub fn resolve(&self, choice: &AppChoice) -> Option<&Account> {
        match choice {
            AppChoice::Shared => self.default_account(),
            AppChoice::None => None,
            // Removing a pinned account must never redirect writes to another provider.
            AppChoice::Account(id) => self.get(id),
        }
    }
}

/// What one app decided for itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum AppChoice {
    /// Whatever the suite uses. This is what no file means.
    #[default]
    Shared,
    /// No cloud in this app.
    None,
    /// This account in this app.
    Account(String),
}

impl AppChoice {
    pub fn load_from(path: &Path) -> AppChoice {
        match read_json(path).as_ref().and_then(|v| v.get("cloud")) {
            Some(Value::String(id)) if !id.trim().is_empty() => AppChoice::Account(id.clone()),
            Some(Value::Bool(false)) => AppChoice::None,
            _ => AppChoice::Shared,
        }
    }

    /// Keeps the app's other keys (the assistant's choice lives in the same file).
    pub fn save_to(&self, path: &Path) -> Result<()> {
        let mut file = read_json(path)
            .filter(Value::is_object)
            .unwrap_or_else(|| json!({}));
        if let Some(map) = file.as_object_mut() {
            match self {
                AppChoice::Shared => {
                    map.remove("cloud");
                }
                AppChoice::None => {
                    map.insert("cloud".into(), json!(false));
                }
                AppChoice::Account(id) => {
                    map.insert("cloud".into(), json!(id));
                }
            }
        }
        write_json(path, &file)
    }

    pub fn load(app: &str) -> AppChoice {
        config_dir().map_or(AppChoice::Shared, |dir| {
            AppChoice::load_from(&app_path(&dir, app))
        })
    }

    pub fn save(&self, app: &str) -> Result<()> {
        match config_dir() {
            Some(dir) => self.save_to(&app_path(&dir, app)),
            None => Ok(()),
        }
    }
}

fn read_json(path: &Path) -> Option<Value> {
    // A settings file is small; one that is not is not ours.
    let meta = std::fs::metadata(path).ok()?;
    if meta.len() > 1024 * 1024 {
        return None;
    }
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

pub(crate) fn write_json(path: &Path, value: &Value) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let text =
        serde_json::to_vec_pretty(value).map_err(|e| Error::Io(crate::short(&e.to_string())))?;
    // Several apps write these files: each through a temporary of its own, whole on the disk before
    // it takes the name, so neither another app nor a power cut leaves half a file.
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_extension(format!("json.{}-{n}.tmp", std::process::id()));
    let written = std::fs::File::create(&tmp)
        .and_then(|mut file| {
            file.write_all(&text)?;
            file.sync_all()
        })
        .and_then(|()| std::fs::rename(&tmp, path));
    if written.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    Ok(written?)
}

/// Letters, digits, `-` and `_` only, so an id or an app name is always one plain file name.
fn file_safe(text: &str) -> String {
    let out: String = text
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        .take(64)
        .collect();
    if out.is_empty() {
        "_".into()
    } else {
        out
    }
}

fn app_path(config: &Path, app: &str) -> PathBuf {
    config
        .join("apps")
        .join(format!("{}.json", file_safe(&app.to_ascii_lowercase())))
}

fn env_dir(key: &str) -> Option<PathBuf> {
    std::env::var_os(key)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}

/// `…/nodalia` in the person's configuration folder, where the suite's shared files live.
pub fn config_dir() -> Option<PathBuf> {
    let base = if cfg!(target_os = "windows") {
        env_dir("APPDATA")?
    } else if cfg!(target_os = "macos") {
        env_dir("HOME")?.join("Library").join("Application Support")
    } else {
        env_dir("XDG_CONFIG_HOME").or_else(|| env_dir("HOME").map(|h| h.join(".config")))?
    };
    Some(base.join("nodalia"))
}

/// `…/nodalia/cloud.json`.
pub fn default_path() -> Option<PathBuf> {
    Some(config_dir()?.join("cloud.json"))
}

/// `…/nodalia/cloud` in the person's cache folder.
pub fn cache_root() -> Option<PathBuf> {
    let base = if cfg!(target_os = "windows") {
        env_dir("LOCALAPPDATA")?
    } else if cfg!(target_os = "macos") {
        env_dir("HOME")?.join("Library").join("Caches")
    } else {
        env_dir("XDG_CACHE_HOME").or_else(|| env_dir("HOME").map(|h| h.join(".cache")))?
    };
    Some(base.join("nodalia").join("cloud"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::temp_dir;

    fn two() -> Accounts {
        let mut nas = Account::new(
            Kind::WebDav,
            " Home NAS ",
            "https://nas.example/dav/",
            " ana ",
        );
        nas.root = CloudPath::parse("Nodalia").unwrap();
        let folder = Account::new(Kind::Folder, "Dropbox", "/home/ana/Dropbox", "");
        Accounts {
            default: Some(folder.id.clone()),
            accounts: vec![nas, folder],
        }
    }

    #[test]
    fn what_was_saved_is_read_back_and_holds_no_secret() {
        let dir = temp_dir("accounts");
        let path = dir.join("nodalia").join("cloud.json");
        let accounts = two();
        assert_eq!(accounts.accounts[0].name, "Home NAS");
        assert_eq!(accounts.accounts[0].address, "https://nas.example/dav");
        assert_eq!(accounts.accounts[0].user, "ana");
        assert_ne!(accounts.accounts[0].id, accounts.accounts[1].id);
        accounts.save_to(&path).unwrap();
        assert_eq!(Accounts::load_from(&path), accounts);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(!text.contains("password") && !text.contains("secret"));
        assert_eq!(accounts.default_account().unwrap().name, "Dropbox");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn anything_unreadable_is_skipped() {
        let dir = temp_dir("accounts-broken");
        let path = dir.join("cloud.json");
        assert_eq!(Accounts::load_from(&path), Accounts::default());
        std::fs::write(&path, "{ not json").unwrap();
        assert_eq!(Accounts::load_from(&path), Accounts::default());
        std::fs::write(
            &path,
            r#"{"default":"gone","accounts":[7,{"id":"a","kind":"ftp","address":"x"},
               {"id":"","kind":"folder","address":"/x"},{"id":"b","kind":"folder","address":""},
               {"id":"ok","kind":"folder","address":"/x","root":"../../etc"},
               {"id":"ok","kind":"folder","address":"/dup"}]}"#,
        )
        .unwrap();
        let read = Accounts::load_from(&path);
        assert_eq!(read.accounts.len(), 1);
        assert_eq!(read.accounts[0].root, CloudPath::root());
        assert_eq!(read.default, None);
        assert_eq!(read.default_account().unwrap().id, "ok");
        let many: Vec<_> = (0..100)
            .map(|i| json!({"id": format!("a{i}"), "kind": "folder", "address": "/x"}))
            .collect();
        assert_eq!(
            Accounts::from_json(&json!({"accounts": many}))
                .accounts
                .len(),
            32
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn accounts_are_added_replaced_and_removed() {
        let mut accounts = two();
        let mut nas = accounts.accounts[0].clone();
        nas.name = "NAS".into();
        accounts.upsert(nas);
        assert_eq!(accounts.accounts.len(), 2);
        assert_eq!(accounts.accounts[0].name, "NAS");
        let folder = accounts.accounts[1].id.clone();
        assert!(accounts.remove(&folder).is_some());
        assert_eq!(accounts.default, None);
        assert_eq!(accounts.default_account().unwrap().name, "NAS");
        assert!(accounts.remove("nothing").is_none());
    }

    #[test]
    fn an_app_can_choose_for_itself_without_losing_its_other_settings() {
        let dir = temp_dir("app-choice");
        let path = app_path(&dir, "Celdas/../x");
        assert_eq!(path, dir.join("apps").join("celdasx.json"));
        let accounts = two();
        let nas = accounts.accounts[0].id.clone();
        assert_eq!(AppChoice::load_from(&path), AppChoice::Shared);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, r#"{"assistant":{"provider":"ollama"}}"#).unwrap();

        AppChoice::Account(nas.clone()).save_to(&path).unwrap();
        let choice = AppChoice::load_from(&path);
        assert_eq!(accounts.resolve(&choice).unwrap().id, nas);
        assert!(std::fs::read_to_string(&path).unwrap().contains("ollama"));

        AppChoice::None.save_to(&path).unwrap();
        assert_eq!(accounts.resolve(&AppChoice::load_from(&path)), None);
        AppChoice::Shared.save_to(&path).unwrap();
        assert_eq!(AppChoice::load_from(&path), AppChoice::Shared);
        assert!(std::fs::read_to_string(&path).unwrap().contains("ollama"));
        // A disconnected private cloud is not consent to switch to a shared provider.
        let gone = AppChoice::Account("gone".into());
        assert_eq!(accounts.resolve(&gone), None);
        assert_eq!(
            accounts.resolve(&AppChoice::Shared).unwrap().name,
            "Dropbox"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_account_connects_to_its_kind_of_storage() {
        let dir = temp_dir("connect");
        let mut folder = Account::new(Kind::Folder, "F", &dir.to_string_lossy(), "");
        folder.root = CloudPath::parse("Sub").unwrap();
        let backend = folder.connect(None).unwrap();
        assert!(backend.list(&CloudPath::root()).unwrap().is_empty());
        assert!(dir.join("Sub").is_dir());
        let plain = Account::new(Kind::WebDav, "W", "http://cloud.example.com/dav", "u");
        assert_eq!(plain.connect(Some("p")).err(), Some(Error::Insecure));
        assert_eq!(file_safe("../..\\x"), "x");
        assert_eq!(file_safe("///"), "_");
        let _ = std::fs::remove_dir_all(dir);
    }
}
