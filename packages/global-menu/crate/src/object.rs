//! The `com.canonical.dbusmenu` object.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use zbus::zvariant::OwnedValue;

use crate::tree::{LayoutItem, Row, Shared};

pub(crate) struct MenuObject {
    shared: Arc<Mutex<Shared>>,
    wake: Box<dyn Fn() + Send + Sync>,
}

impl MenuObject {
    pub fn new(shared: Arc<Mutex<Shared>>, wake: Box<dyn Fn() + Send + Sync>) -> MenuObject {
        MenuObject { shared, wake }
    }

    fn lock(&self) -> MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A click on an enabled command queues its id and wakes the app; every other event does nothing.
    pub fn chosen(&self, id: i32, kind: &str) {
        if kind != "clicked" {
            return;
        }
        let mut s = self.lock();
        let command = match s.rows.get(&id) {
            Some(Row::Item(a)) if a.enabled => a.id.clone(),
            _ => return,
        };
        s.chosen.push(command);
        drop(s);
        (self.wake)();
    }
}

#[zbus::interface(name = "com.canonical.dbusmenu")]
impl MenuObject {
    #[zbus(property)]
    fn version(&self) -> u32 {
        3
    }
    #[zbus(property)]
    fn text_direction(&self) -> String {
        "ltr".into()
    }
    #[zbus(property)]
    fn status(&self) -> String {
        "normal".into()
    }
    #[zbus(property)]
    fn icon_theme_path(&self) -> Vec<String> {
        Vec::new()
    }

    fn get_layout(
        &self,
        parent_id: i32,
        recursion_depth: i32,
        _property_names: Vec<String>,
    ) -> (u32, LayoutItem) {
        let s = self.lock();
        (s.revision, s.layout_item(parent_id, recursion_depth))
    }

    fn get_group_properties(
        &self,
        ids: Vec<i32>,
        _property_names: Vec<String>,
    ) -> Vec<(i32, HashMap<String, OwnedValue>)> {
        let s = self.lock();
        // An empty list asks for every item (the dbusmenu contract).
        let ids = if ids.is_empty() {
            s.rows.keys().copied().collect()
        } else {
            ids
        };
        ids.into_iter()
            .filter(|id| s.rows.contains_key(id))
            .map(|id| (id, s.properties(id)))
            .collect()
    }

    fn get_property(&self, id: i32, name: String) -> OwnedValue {
        self.lock()
            .properties(id)
            .remove(&name)
            .unwrap_or_else(|| OwnedValue::from(0i32))
    }

    fn event(&self, id: i32, event_id: String, _data: OwnedValue, _timestamp: u32) {
        self.chosen(id, &event_id);
    }

    fn event_group(&self, events: Vec<(i32, String, OwnedValue, u32)>) -> Vec<i32> {
        for (id, kind, _, _) in events {
            self.chosen(id, &kind);
        }
        Vec::new()
    }

    fn about_to_show(&self, _id: i32) -> bool {
        false
    }

    fn about_to_show_group(&self, ids: Vec<i32>) -> (Vec<i32>, Vec<i32>) {
        let s = self.lock();
        let unknown = ids
            .into_iter()
            .filter(|id| *id != 0 && !s.rows.contains_key(id))
            .collect();
        (Vec::new(), unknown)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::{Action, Entry, Menu};
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn a_click_queues_the_command_and_other_events_nothing() {
        let shared = Arc::new(Mutex::new(Shared::of(&[Menu::new(
            "App",
            vec![
                Entry::action("about", "About"),
                Entry::Separator,
                Entry::Action(Action::new("quit", "Quit").enabled(false)),
                Entry::action("prefs", "Preferences"),
            ],
        )])));
        let woken = Arc::new(AtomicUsize::new(0));
        let w = woken.clone();
        let object = MenuObject::new(
            shared.clone(),
            Box::new(move || {
                w.fetch_add(1, Ordering::SeqCst);
            }),
        );
        object.chosen(2, "clicked");
        object.chosen(2, "hovered");
        object.chosen(3, "clicked"); // a separator
        object.chosen(4, "clicked"); // disabled
        object.chosen(1, "clicked"); // a menu, not a command
        object.chosen(99, "clicked"); // unknown
        object.chosen(5, "clicked");
        let chosen = std::mem::take(&mut shared.lock().unwrap().chosen);
        assert_eq!(chosen, vec!["about", "prefs"]);
        assert_eq!(woken.load(Ordering::SeqCst), 2);
    }
}
