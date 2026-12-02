//! The menus over a real (private) D-Bus daemon: a stand-in Nodalix registrar, the app's menus,
//! a client that reads them the way the top bar does.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use nodalia_global_menu::{Action, Entry, GlobalMenu, Menu};
use zbus::blocking::connection::Builder;
use zbus::blocking::Connection;
use zbus::zvariant::{ObjectPath, OwnedValue, Value};

struct Daemon {
    child: Child,
    address: String,
}

impl Daemon {
    fn start() -> Option<Daemon> {
        let mut child = Command::new("dbus-daemon")
            .args(["--session", "--nofork", "--print-address"])
            .stdout(Stdio::piped())
            .spawn()
            .ok()?;
        let mut line = String::new();
        BufReader::new(child.stdout.take()?)
            .read_line(&mut line)
            .ok()?;
        Some(Daemon {
            child,
            address: line.trim().to_string(),
        })
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What the top bar's registrar would do: take `RegisterWindow` calls.
struct Registrar(Arc<Mutex<Vec<(u32, String)>>>);

#[zbus::interface(name = "com.canonical.AppMenu.Registrar")]
impl Registrar {
    fn register_window(&self, window: u32, path: ObjectPath<'_>) {
        self.0.lock().unwrap().push((window, path.to_string()));
    }
}

fn wait_for(what: &str, mut ok: impl FnMut() -> bool) {
    let until = Instant::now() + Duration::from_secs(10);
    while !ok() {
        assert!(Instant::now() < until, "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(25));
    }
}

fn menus(grid_on: bool) -> Vec<Menu> {
    vec![
        Menu::new(
            "App",
            vec![
                Entry::action("about", "About"),
                Entry::Separator,
                Entry::action("quit", "Quit"),
            ],
        ),
        Menu::new(
            "View",
            vec![Entry::Action(Action::new("grid", "Grid").checked(grid_on))],
        ),
    ]
}

type Layout = (u32, (i32, HashMap<String, OwnedValue>, Vec<OwnedValue>));

fn layout(client: &Connection) -> Layout {
    client
        .call_method(
            Some(&*unique_name(client)),
            "/com/getnodalia/GlobalMenu",
            Some("com.canonical.dbusmenu"),
            "GetLayout",
            &(0i32, -1i32, Vec::<String>::new()),
        )
        .unwrap()
        .body()
        .deserialize()
        .unwrap()
}

fn unique_name(_client: &Connection) -> String {
    APP_NAME.with(|n| n.borrow().clone())
}

thread_local! {
    static APP_NAME: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

#[test]
fn the_menus_cross_a_real_bus_and_register_with_nodalix() {
    let Some(daemon) = Daemon::start() else {
        eprintln!("skipped: no dbus-daemon on this machine");
        return;
    };
    let woken = Arc::new(AtomicUsize::new(0));
    let w = woken.clone();
    let menu = GlobalMenu::start_on(
        Builder::address(daemon.address.as_str()).unwrap(),
        &menus(false),
        move || {
            w.fetch_add(1, Ordering::SeqCst);
        },
    )
    .expect("the menus are served");
    assert!(!menu.shown(), "no registrar yet");

    // The desktop's top bar appears after the app: it owns both names Nodalix's does.
    let calls = Arc::new(Mutex::new(Vec::new()));
    let registrar = Builder::address(daemon.address.as_str())
        .unwrap()
        .name("com.canonical.AppMenu.Registrar")
        .unwrap()
        .name("space.unmade.GlobalMenu")
        .unwrap()
        .serve_at("/com/canonical/AppMenu/Registrar", Registrar(calls.clone()))
        .unwrap()
        .build()
        .unwrap();
    wait_for("the registration", || menu.shown());
    let registered = calls.lock().unwrap().clone();
    assert_eq!(
        registered,
        vec![(std::process::id(), "/com/getnodalia/GlobalMenu".to_string())]
    );

    // The top bar reads the menus.
    let client = Connection::session_like(&daemon.address);
    let app = zbus::blocking::fdo::DBusProxy::new(&client)
        .unwrap()
        .list_names()
        .unwrap();
    let app_name = app
        .iter()
        .map(|n| n.to_string())
        .find(|n| n.starts_with(':') && owns_menu(&client, n))
        .expect("the app's unique name");
    APP_NAME.with(|n| *n.borrow_mut() = app_name);
    let (revision, root) = layout(&client);
    assert_eq!(revision, 1);
    assert_eq!(root.2.len(), 2, "App and View");
    let first = Value::from(root.2[0].try_clone().unwrap());
    let Value::Structure(first) = first else {
        panic!("a menu is a structure")
    };
    assert_eq!(first.fields().len(), 3);

    // A click comes back to the app, and wakes it.
    client
        .call_method(
            Some(&*unique_name(&client)),
            "/com/getnodalia/GlobalMenu",
            Some("com.canonical.dbusmenu"),
            "Event",
            &(2i32, "clicked", Value::from(0i32), 0u32),
        )
        .unwrap();
    wait_for("the wake", || woken.load(Ordering::SeqCst) == 1);
    assert_eq!(menu.take(), vec!["about"]);
    assert!(menu.take().is_empty());

    // A changed state reaches the shell as a new revision; an unchanged one does not.
    menu.update(&menus(false));
    assert_eq!(layout(&client).0, 1);
    menu.update(&menus(true));
    assert_eq!(layout(&client).0, 2);

    // The top bar goes away: the app draws its menus in the window again.
    drop(registrar);
    wait_for("the registrar to go", || !menu.shown());
}

fn owns_menu(client: &Connection, name: &str) -> bool {
    client
        .call_method(
            Some(name),
            "/com/getnodalia/GlobalMenu",
            Some("org.freedesktop.DBus.Peer"),
            "Ping",
            &(),
        )
        .is_ok()
}

trait SessionLike {
    fn session_like(address: &str) -> Connection;
}

impl SessionLike for Connection {
    fn session_like(address: &str) -> Connection {
        Builder::address(address).unwrap().build().unwrap()
    }
}
