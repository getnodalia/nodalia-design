//! The desktop's global menu.
//!
//! An app hands the shell its menus (the top bar shows "App · File · Edit …") the way macOS apps
//! do. This crate exports them over D-Bus as a `com.canonical.dbusmenu` object and registers that
//! object with the desktop's `com.canonical.AppMenu.Registrar`. It has no toolkit in it: the app
//! describes its menus as [`Menu`] values, gets the commands the person chose back from
//! [`GlobalMenu::take`], and passes a closure that wakes its event loop when one arrives.
//!
//! A window on Wayland has no global id, so the registration names this process instead, and only
//! a registrar that pairs a menu with its window by process can show it: Nodalix's, whose process
//! also owns `space.unmade.GlobalMenu`. With any other registrar, or none, nothing is registered
//! and the app keeps drawing its menus in the window ([`GlobalMenu::shown`] says which it is).
//! Keys stay with the window: shortcuts run as they do without a global menu.
//!
//! The shape of the menus is the app's; what changes at run time (labels, which commands are
//! enabled, which are checked) goes through [`GlobalMenu::update`], which tells the shell only
//! when something really changed.

#![forbid(unsafe_code)]

mod object;
mod tree;

use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use zbus::blocking::connection::Builder;
use zbus::blocking::Connection;

pub use tree::{Action, Entry, Menu};

use object::MenuObject;
use tree::Shared;

const REGISTRAR: &str = "com.canonical.AppMenu.Registrar";
const REGISTRAR_PATH: &str = "/com/canonical/AppMenu/Registrar";
/// The name only Nodalix's top bar owns, beside the registrar's.
const NODALIX_MENU: &str = "space.unmade.GlobalMenu";
/// Not `/MenuBar/N`: toolkits that export their own menu bars use those paths.
const MENU_PATH: &str = "/com/getnodalia/GlobalMenu";
const MENU_INTERFACE: &str = "com.canonical.dbusmenu";

/// The exported menus, kept alive with their connection.
pub struct GlobalMenu {
    conn: Connection,
    shared: Arc<Mutex<Shared>>,
}

impl GlobalMenu {
    /// Export `menus` on the session bus and register them with the desktop's registrar, now and
    /// whenever one appears. `wake` runs on another thread each time the person chooses a command,
    /// so the app can repaint and call [`GlobalMenu::take`]. `None` without a session bus.
    pub fn start(menus: &[Menu], wake: impl Fn() + Send + Sync + 'static) -> Option<GlobalMenu> {
        Self::start_on(Builder::session().ok()?, menus, wake)
    }

    /// [`GlobalMenu::start`] on a bus the caller names (tests use a private one).
    pub fn start_on(
        builder: Builder<'static>,
        menus: &[Menu],
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Option<GlobalMenu> {
        let shared = Arc::new(Mutex::new(Shared::of(menus)));
        let object = MenuObject::new(shared.clone(), Box::new(wake));
        let conn = builder.serve_at(MENU_PATH, object).ok()?.build().ok()?;
        // Listen before the first registration, so a registrar that appears in between is not missed.
        let changes = zbus::blocking::fdo::DBusProxy::new(&conn)
            .and_then(|dbus| dbus.receive_name_owner_changed());
        register(&conn, &shared);
        // The registrar may start after the app, or restart with the shell: register whenever it appears.
        if let Ok(changes) = changes {
            let watch = conn.clone();
            let watched = shared.clone();
            // A failed thread only means the menu is not re-registered; the first registration stands.
            let _ = thread::Builder::new()
                .name("global-menu".into())
                .spawn(move || watch_registrar(&watch, &watched, changes));
        }
        Some(GlobalMenu { conn, shared })
    }

    /// The commands chosen in the desktop's top bar since the last call, by [`Action::id`].
    pub fn take(&self) -> Vec<String> {
        std::mem::take(&mut self.lock().chosen)
    }

    /// Whether the desktop's registrar took the menus. The window then does not draw them.
    pub fn shown(&self) -> bool {
        self.lock().accepted
    }

    /// Replace the menus. The shell hears of it only when the labels, the enabled or checked
    /// states or the structure differ from what it was last given, so the app can call this every
    /// frame.
    pub fn update(&self, menus: &[Menu]) {
        let revision = {
            let mut s = self.lock();
            if !s.replace(menus) {
                return;
            }
            s.revision
        };
        // Nothing to do if the signal cannot be sent: the shell asks for the layout again when it opens a menu.
        let _ = self.conn.emit_signal(
            None::<&str>,
            MENU_PATH,
            MENU_INTERFACE,
            "LayoutUpdated",
            &(revision, 0i32),
        );
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Whether the registrar on the bus is Nodalix's, the one registrar that finds a Wayland
/// window's menu by its process.
fn nodalix_registrar(conn: &Connection) -> bool {
    let Ok(dbus) = zbus::blocking::fdo::DBusProxy::new(conn) else {
        return false;
    };
    let owner = |name: &str| {
        zbus::names::BusName::try_from(name)
            .ok()
            .and_then(|n| dbus.get_name_owner(n).ok())
            .map(|o| o.to_string())
    };
    matches!((owner(REGISTRAR), owner(NODALIX_MENU)), (Some(r), Some(n)) if r == n)
}

/// Hand the menus to the registrar, when it is Nodalix's.
fn register(conn: &Connection, shared: &Mutex<Shared>) {
    let path = zbus::zvariant::ObjectPath::from_static_str_unchecked(MENU_PATH);
    let accepted = nodalix_registrar(conn)
        && conn
            .call_method(
                Some(REGISTRAR),
                REGISTRAR_PATH,
                Some(REGISTRAR),
                "RegisterWindow",
                &(std::process::id(), path),
            )
            .is_ok();
    shared
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .accepted = accepted;
}

fn watch_registrar(
    conn: &Connection,
    shared: &Mutex<Shared>,
    changes: zbus::blocking::fdo::NameOwnerChangedIterator,
) {
    for change in changes {
        let Ok(args) = change.args() else { continue };
        if args.name().as_str() != REGISTRAR && args.name().as_str() != NODALIX_MENU {
            continue;
        }
        if args.new_owner().is_some() {
            register(conn, shared);
        } else {
            // The top bar went away: the window draws its menus again.
            shared
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .accepted = false;
        }
    }
}
