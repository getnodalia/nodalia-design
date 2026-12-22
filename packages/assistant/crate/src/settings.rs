//! What the person chose in Preferences, kept in one small JSON file shared by the Nodalia apps,
//! so the provider and model are picked once. The file holds no secret.
//!
//! The shared file is `nodalia/assistant.json` in the person's configuration folder, and the
//! keys are in the system keychain under the service `Nodalia Assistant`, one account per
//! provider id. Anything that writes both (an app's Preferences, or Nodalia Launcher as the one
//! place to manage accounts) sets the assistant up for every app. An app whose person wants it
//! different keeps its own `nodalia/assistant-<app>.json`, which wins over the shared file for
//! that app alone ([`Store`]). Fields this version does not know are kept when the file is
//! written, so a newer app or the Launcher can add to it.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::{json, Value};

use crate::provider::Provider;

/// Whether the model's changes to the document wait for a click.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Approval {
    /// Show what a tool is about to do and wait for Apply or Skip.
    Ask,
    /// Work through the whole request; the turn can still be undone as a whole.
    #[default]
    Auto,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub provider: Provider,
    /// The model chosen for each provider.
    pub models: HashMap<Provider, String>,
    /// The server address chosen for the providers that allow one.
    pub addresses: HashMap<Provider, String>,
    pub approval: Approval,
    /// Whether the person turned the assistant on. Off hides the button.
    pub enabled: bool,
    /// Whether agents outside the app may work in it ([`crate::live`]). Off until the person
    /// turns it on.
    pub agents: bool,
    /// Whether the model is shown pictures of the document, where the person said so; without
    /// an entry the provider's usual answer holds ([`Provider::sees_pictures`]).
    pub pictures: HashMap<Provider, bool>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            provider: Provider::Claude,
            models: HashMap::new(),
            addresses: HashMap::new(),
            approval: Approval::Auto,
            enabled: true,
            agents: false,
            pictures: HashMap::new(),
        }
    }
}

impl Settings {
    pub fn model(&self) -> String {
        self.models
            .get(&self.provider)
            .cloned()
            .filter(|m| !m.trim().is_empty())
            .unwrap_or_else(|| self.provider.default_model().to_string())
    }

    pub fn set_model(&mut self, model: &str) {
        self.models.insert(self.provider, model.trim().to_string());
    }

    pub fn address(&self) -> String {
        self.addresses
            .get(&self.provider)
            .cloned()
            .filter(|a| !a.trim().is_empty())
            .unwrap_or_else(|| self.provider.default_base_url().to_string())
    }

    pub fn set_address(&mut self, address: &str) {
        self.addresses.insert(
            self.provider,
            address.trim().trim_end_matches('/').to_string(),
        );
    }

    /// Whether the tools that render a page for the model to look at are offered.
    pub fn pictures(&self) -> bool {
        self.pictures
            .get(&self.provider)
            .copied()
            .unwrap_or_else(|| self.provider.sees_pictures())
    }

    pub fn set_pictures(&mut self, on: bool) {
        self.pictures.insert(self.provider, on);
    }

    pub fn to_json(&self) -> Value {
        let mut models: Vec<_> = self.models.iter().collect();
        models.sort_by_key(|(p, _)| p.id());
        let mut addresses: Vec<_> = self.addresses.iter().collect();
        addresses.sort_by_key(|(p, _)| p.id());
        let mut pictures: Vec<_> = self.pictures.iter().collect();
        pictures.sort_by_key(|(p, _)| p.id());
        json!({
            "provider": self.provider.id(),
            "models": models.into_iter().map(|(p, m)| (p.id().to_string(), json!(m))).collect::<serde_json::Map<_, _>>(),
            "addresses": addresses.into_iter().map(|(p, a)| (p.id().to_string(), json!(a))).collect::<serde_json::Map<_, _>>(),
            "autonomy": match self.approval { Approval::Ask => "ask", Approval::Auto => "auto" },
            "pictures": pictures.into_iter().map(|(p, on)| (p.id().to_string(), json!(on))).collect::<serde_json::Map<_, _>>(),
            "enabled": self.enabled,
            "agents": self.agents,
        })
    }

    /// Reads settings, ignoring anything that is not understood: a file from a newer version, or
    /// one edited by hand, never stops the app.
    pub fn from_json(v: &Value) -> Settings {
        let mut s = Settings::default();
        if let Some(p) = v
            .get("provider")
            .and_then(Value::as_str)
            .and_then(Provider::from_id)
        {
            s.provider = p;
        }
        let read = |key: &str| -> HashMap<Provider, String> {
            v.get(key)
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
                .filter_map(|(id, val)| Some((Provider::from_id(id)?, val.as_str()?.to_string())))
                .collect()
        };
        s.models = read("models");
        s.addresses = read("addresses");
        // `autonomy` is the person's choice. Files from before it existed said `approval: ask`
        // whether or not anyone had chosen, so that older field is not read.
        if v.get("autonomy").and_then(Value::as_str) == Some("ask") {
            s.approval = Approval::Ask;
        }
        s.pictures = v
            .get("pictures")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
            .filter_map(|(id, val)| Some((Provider::from_id(id)?, val.as_bool()?)))
            .collect();
        if let Some(e) = v.get("enabled").and_then(Value::as_bool) {
            s.enabled = e;
        }
        if let Some(on) = v.get("agents").and_then(Value::as_bool) {
            s.agents = on;
        }
        s
    }

    pub fn load_from(path: &Path) -> Settings {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .map(|v| Settings::from_json(&v))
            .unwrap_or_default()
    }

    /// Writes the file whole or not at all.
    pub fn save_to(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        // What another writer put in the file and this version does not know stays there.
        let mut whole = std::fs::read_to_string(path)
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .filter(Value::is_object)
            .unwrap_or_else(|| json!({}));
        if let (Some(o), Value::Object(mine)) = (whole.as_object_mut(), self.to_json()) {
            // The field older versions read, so they do not start asking again.
            o.remove("approval");
            o.extend(mine);
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(&whole)?)?;
        std::fs::rename(&tmp, path)
    }

    pub fn load() -> Settings {
        default_path().map_or_else(Settings::default, |p| Settings::load_from(&p))
    }

    pub fn save(&self) -> std::io::Result<()> {
        match default_path() {
            Some(p) => self.save_to(&p),
            None => Ok(()),
        }
    }
}

/// Where an app's assistant settings live: the file every Nodalia app shares, or the app's own
/// when the person wants this app different.
#[derive(Clone, Debug)]
pub struct Store {
    dir: Option<PathBuf>,
    app: Option<String>,
    own: bool,
    seen: Option<SystemTime>,
}

impl Store {
    /// The shared file only, as before apps had a choice.
    pub fn shared() -> Store {
        Store::in_dir(default_dir(), None)
    }

    /// The store of `app` (a lowercase machine name: `letra`, `celdas`, `lamina`). It uses the
    /// app's own file when there is one.
    pub fn for_app(app: &str) -> Store {
        Store::in_dir(default_dir(), Some(app))
    }

    pub fn in_dir(dir: Option<PathBuf>, app: Option<&str>) -> Store {
        let app = app
            .map(|a| {
                a.chars()
                    .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
                    .collect::<String>()
            })
            .filter(|a| !a.is_empty());
        let mut s = Store {
            dir,
            app,
            own: false,
            seen: None,
        };
        s.own = s.own_path().is_some_and(|p| p.is_file());
        s
    }

    fn shared_path(&self) -> Option<PathBuf> {
        self.dir.as_ref().map(|d| d.join("assistant.json"))
    }

    fn own_path(&self) -> Option<PathBuf> {
        let app = self.app.as_ref()?;
        self.dir
            .as_ref()
            .map(|d| d.join(format!("assistant-{app}.json")))
    }

    /// The file in use.
    pub fn path(&self) -> Option<PathBuf> {
        if self.own {
            self.own_path()
        } else {
            self.shared_path()
        }
    }

    /// Whether this app can keep settings of its own.
    pub fn can_own(&self) -> bool {
        self.app.is_some()
    }

    /// Whether this app uses its own settings instead of the shared ones.
    pub fn own(&self) -> bool {
        self.own
    }

    pub fn load(&mut self) -> Settings {
        let path = self.path();
        self.seen = path.as_deref().and_then(modified);
        path.map_or_else(Settings::default, |p| Settings::load_from(&p))
    }

    pub fn save(&mut self, settings: &Settings) -> std::io::Result<()> {
        let Some(path) = self.path() else {
            return Ok(());
        };
        settings.save_to(&path)?;
        self.seen = modified(&path);
        Ok(())
    }

    /// Switches between the app's own settings and the shared ones. Going own starts from
    /// `current`; going back removes the app's file and returns the shared settings.
    pub fn set_own(&mut self, own: bool, current: &Settings) -> std::io::Result<Settings> {
        if !self.can_own() || own == self.own {
            return Ok(current.clone());
        }
        if own {
            self.own = true;
            self.save(current)?;
            Ok(current.clone())
        } else {
            if let Some(p) = self.own_path() {
                match std::fs::remove_file(&p) {
                    Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
                    _ => {}
                }
            }
            self.own = false;
            Ok(self.load())
        }
    }

    /// The settings, when the file changed since this store last read or wrote it: another
    /// Nodalia app, or the Launcher, set something.
    pub fn reload_if_changed(&mut self) -> Option<Settings> {
        let now = self.path().as_deref().and_then(modified);
        (now != self.seen).then(|| self.load())
    }
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).ok()?.modified().ok()
}

/// `…/nodalia/assistant.json` in the person's configuration folder.
pub fn default_path() -> Option<PathBuf> {
    default_dir().map(|d| d.join("assistant.json"))
}

/// `…/nodalia` in the person's configuration folder.
pub fn default_dir() -> Option<PathBuf> {
    let var = |k: &str| {
        std::env::var_os(k)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    let base = if cfg!(target_os = "windows") {
        var("APPDATA")?
    } else if cfg!(target_os = "macos") {
        var("HOME")?.join("Library").join("Application Support")
    } else {
        var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|h| h.join(".config")))?
    };
    Some(base.join("nodalia"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "nodalia-assistant-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        dir.join("assistant.json")
    }

    #[test]
    fn what_was_saved_is_read_back() {
        let path = temp("roundtrip");
        let mut s = Settings {
            provider: Provider::Ollama,
            approval: Approval::Auto,
            enabled: false,
            ..Settings::default()
        };
        s.set_model(" llama3 ");
        s.set_address("http://localhost:9999/v1/");
        s.save_to(&path).unwrap();
        let back = Settings::load_from(&path);
        assert_eq!(back, s);
        assert_eq!(back.model(), "llama3");
        assert_eq!(back.address(), "http://localhost:9999/v1");
        assert!(!std::fs::read_to_string(&path).unwrap().contains("key"));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn the_assistant_works_on_its_own_unless_the_person_says_ask() {
        assert_eq!(Settings::default().approval, Approval::Auto);
        // A file from before the choice existed always said `approval: ask`.
        assert_eq!(
            Settings::from_json(&json!({"approval": "ask"})).approval,
            Approval::Auto
        );
        assert_eq!(
            Settings::from_json(&json!({"autonomy": "ask"})).approval,
            Approval::Ask
        );
        let asked = Settings {
            approval: Approval::Ask,
            ..Settings::default()
        };
        assert_eq!(
            Settings::from_json(&asked.to_json()).approval,
            Approval::Ask
        );
    }

    #[test]
    fn pictures_follow_the_provider_until_the_person_chooses() {
        let mut s = Settings::default();
        assert!(s.pictures());
        s.provider = Provider::Ollama;
        assert!(!s.pictures());
        s.set_pictures(true);
        assert!(s.pictures());
        let back = Settings::from_json(&s.to_json());
        assert!(back.pictures());
        assert_eq!(back, s);
    }

    #[test]
    fn fields_another_writer_added_survive_a_save() {
        let path = temp("foreign");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            r#"{"managed_by": "launcher", "approval": "ask", "cloud": {"account": "a"}}"#,
        )
        .unwrap();
        let mut s = Settings::load_from(&path);
        s.set_model("claude-opus-5-5");
        s.save_to(&path).unwrap();
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(v["managed_by"], "launcher");
        assert_eq!(v["cloud"]["account"], "a");
        assert_eq!(v["models"]["claude"], "claude-opus-5-5");
        assert!(v.get("approval").is_none());
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn an_app_can_keep_its_own_settings_and_go_back_to_the_shared_ones() {
        let dir = temp("store").parent().unwrap().to_path_buf();
        let mut shared = Store::in_dir(Some(dir.clone()), None);
        let mut everyone = Settings::default();
        everyone.set_model("claude-opus-5-5");
        shared.save(&everyone).unwrap();

        let mut letra = Store::in_dir(Some(dir.clone()), Some("letra"));
        assert!(letra.can_own() && !letra.own());
        assert_eq!(letra.load(), everyone);
        let mut mine = letra.set_own(true, &everyone).unwrap();
        mine.provider = Provider::Ollama;
        mine.set_model("llama3");
        letra.save(&mine).unwrap();
        // The shared file is untouched, and a fresh store of the app finds its own.
        assert_eq!(shared.load(), everyone);
        let mut again = Store::in_dir(Some(dir.clone()), Some("letra"));
        assert!(again.own());
        assert_eq!(again.load(), mine);
        // Another app still reads the shared file.
        assert_eq!(
            Store::in_dir(Some(dir.clone()), Some("celdas")).load(),
            everyone
        );
        // Going back removes the app's file.
        assert_eq!(again.set_own(false, &mine).unwrap(), everyone);
        assert!(!Store::in_dir(Some(dir.clone()), Some("letra")).own());
        assert!(!shared.can_own());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_change_made_elsewhere_is_noticed() {
        let dir = temp("reload").parent().unwrap().to_path_buf();
        let mut a = Store::in_dir(Some(dir.clone()), Some("letra"));
        let first = a.load();
        assert!(a.reload_if_changed().is_none());
        let mut other = Store::in_dir(Some(dir.clone()), None);
        let mut changed = first.clone();
        changed.provider = Provider::Gemini;
        other.save(&changed).unwrap();
        assert_eq!(a.reload_if_changed(), Some(changed));
        assert!(a.reload_if_changed().is_none());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_app_name_cannot_leave_the_folder() {
        let s = Store::in_dir(Some(PathBuf::from("/cfg/nodalia")), Some("../../etc/x"));
        assert_eq!(
            s.own_path(),
            Some(PathBuf::from("/cfg/nodalia/assistant-etcx.json"))
        );
    }

    #[test]
    fn anything_unreadable_gives_the_defaults() {
        let path = temp("broken");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "{ not json").unwrap();
        assert_eq!(Settings::load_from(&path), Settings::default());
        std::fs::write(
            &path,
            r#"{"provider": 7, "models": {"x": "y"}, "approval": 3}"#,
        )
        .unwrap();
        assert_eq!(Settings::load_from(&path), Settings::default());
        assert_eq!(
            Settings::load_from(Path::new("/nonexistent/none.json")),
            Settings::default()
        );
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn the_default_model_and_address_come_from_the_provider() {
        let s = Settings::default();
        assert_eq!(s.model(), "claude-sonnet-5-5");
        assert_eq!(s.address(), "https://api.anthropic.com/v1");
        let mut s = s;
        s.set_model("   ");
        assert_eq!(s.model(), "claude-sonnet-5-5");
    }

    #[test]
    fn each_provider_remembers_its_own_model() {
        let mut s = Settings::default();
        s.set_model("claude-opus-5-5");
        s.provider = Provider::OpenAi;
        assert_eq!(s.model(), "");
        s.set_model("gpt-x");
        s.provider = Provider::Claude;
        assert_eq!(s.model(), "claude-opus-5-5");
    }
}
