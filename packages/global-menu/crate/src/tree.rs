//! The menus an app describes, and the numbered rows the shell reads.

use std::collections::HashMap;

use zbus::zvariant::{OwnedValue, StructureBuilder, Value};

/// A command in a menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    /// What [`crate::GlobalMenu::take`] reports when the person chooses it.
    pub id: String,
    /// The label as the person reads it. Underscores are literal, never mnemonics.
    pub label: String,
    pub enabled: bool,
    /// `Some` draws a check mark that is on or off.
    pub checked: Option<bool>,
}

impl Action {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Action {
        Action {
            id: id.into(),
            label: label.into(),
            enabled: true,
            checked: None,
        }
    }
    pub fn enabled(mut self, enabled: bool) -> Action {
        self.enabled = enabled;
        self
    }
    pub fn checked(mut self, checked: bool) -> Action {
        self.checked = Some(checked);
        self
    }
}

/// One entry of a menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Action(Action),
    Separator,
    Submenu(Menu),
}

impl Entry {
    /// A command with an id and a label.
    pub fn action(id: impl Into<String>, label: impl Into<String>) -> Entry {
        Entry::Action(Action::new(id, label))
    }
}

/// A menu of the bar, or a submenu: a title and its entries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Menu {
    pub title: String,
    pub entries: Vec<Entry>,
}

impl Menu {
    pub fn new(title: impl Into<String>, entries: Vec<Entry>) -> Menu {
        Menu {
            title: title.into(),
            entries,
        }
    }
}

/// One row of the exported menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Row {
    Item(Action),
    Separator,
    Submenu { label: String, children: Vec<i32> },
}

/// The menus as the shell reads them: rows by id (0 is the root, whose children are the top-level
/// menus), the items chosen since the app last looked, and whether a registrar took them.
#[derive(Default)]
pub(crate) struct Shared {
    pub rows: HashMap<i32, Row>,
    pub root: Vec<i32>,
    pub revision: u32,
    pub chosen: Vec<String>,
    pub accepted: bool,
}

impl Shared {
    pub fn of(menus: &[Menu]) -> Shared {
        // dbusmenu revisions start at 1 and only grow: the shell compares them.
        let mut s = Shared {
            revision: 1,
            ..Shared::default()
        };
        s.number(menus);
        s
    }

    /// Number the rows of `menus` depth first from 1: the same structure always gets the same ids.
    /// A separator first, last or doubled is left out, and so is a menu with nothing in it.
    fn number(&mut self, menus: &[Menu]) {
        fn level(entries: &[Entry], next: &mut i32, rows: &mut HashMap<i32, Row>) -> Vec<i32> {
            let mut ids: Vec<i32> = Vec::new();
            for entry in entries {
                match entry {
                    Entry::Separator => {
                        if ids
                            .last()
                            .is_none_or(|l| matches!(rows.get(l), Some(Row::Separator)))
                        {
                            continue;
                        }
                        let id = *next;
                        *next = next.saturating_add(1);
                        rows.insert(id, Row::Separator);
                        ids.push(id);
                    }
                    Entry::Action(action) => {
                        let id = *next;
                        *next = next.saturating_add(1);
                        rows.insert(id, Row::Item(action.clone()));
                        ids.push(id);
                    }
                    Entry::Submenu(menu) => {
                        let id = *next;
                        *next = next.saturating_add(1);
                        let children = level(&menu.entries, next, rows);
                        if children.is_empty() {
                            continue;
                        }
                        rows.insert(
                            id,
                            Row::Submenu {
                                label: menu.title.clone(),
                                children,
                            },
                        );
                        ids.push(id);
                    }
                }
            }
            // No separator last.
            if let Some(last) = ids.last().copied() {
                if matches!(rows.get(&last), Some(Row::Separator)) {
                    rows.remove(&last);
                    ids.pop();
                }
            }
            ids
        }
        let (mut rows, mut next) = (HashMap::new(), 1i32);
        let top = Entry::Submenu;
        let entries: Vec<Entry> = menus.iter().cloned().map(top).collect();
        let root = level(&entries, &mut next, &mut rows);
        self.rows = rows;
        self.root = root;
    }

    /// Swap in new menus; whether the shell has anything new to read.
    pub fn replace(&mut self, menus: &[Menu]) -> bool {
        let before = (
            std::mem::take(&mut self.rows),
            std::mem::take(&mut self.root),
        );
        self.number(menus);
        if (&self.rows, &self.root) == (&before.0, &before.1) {
            return false;
        }
        self.revision = self.revision.wrapping_add(1);
        true
    }

    pub fn children(&self, id: i32) -> &[i32] {
        match self.rows.get(&id) {
            _ if id == 0 => &self.root,
            Some(Row::Submenu { children, .. }) => children,
            _ => &[],
        }
    }

    /// `id`'s dbusmenu properties.
    pub fn properties(&self, id: i32) -> HashMap<String, OwnedValue> {
        let mut p = HashMap::new();
        let mut put = |k: &str, v: Value<'_>| {
            if let Ok(v) = v.try_to_owned() {
                p.insert(k.to_string(), v);
            }
        };
        match self.rows.get(&id) {
            None if id == 0 => put("children-display", Value::from("submenu")),
            None => {}
            Some(Row::Separator) => put("type", Value::from("separator")),
            Some(Row::Submenu { label, .. }) => {
                put("label", Value::from(mnemonic_free(label)));
                put("children-display", Value::from("submenu"));
            }
            Some(Row::Item(a)) => {
                put("label", Value::from(mnemonic_free(&a.label)));
                put("enabled", Value::from(a.enabled));
                if let Some(on) = a.checked {
                    put("toggle-type", Value::from("checkmark"));
                    put("toggle-state", Value::from(i32::from(on)));
                }
            }
        }
        p
    }

    /// `id` and `depth` levels of its children (`-1`: all), the reply to `GetLayout`.
    pub fn layout_item(&self, id: i32, depth: i32) -> LayoutItem {
        let children = if depth == 0 {
            Vec::new()
        } else {
            self.children(id)
                .iter()
                .filter_map(|&c| self.layout(c, depth.saturating_sub(1)).try_to_owned().ok())
                .collect()
        };
        LayoutItem {
            id,
            properties: self.properties(id),
            children,
        }
    }

    /// [`Shared::layout_item`] as a variant's value: how dbusmenu nests the children.
    fn layout(&self, id: i32, depth: i32) -> Value<'static> {
        let children: Vec<Value<'static>> = if depth == 0 {
            Vec::new()
        } else {
            self.children(id)
                .iter()
                .map(|&c| self.layout(c, depth.saturating_sub(1)))
                .collect()
        };
        let built = StructureBuilder::new()
            .add_field(id)
            .add_field(self.properties(id))
            .append_field(Value::Array(zbus::zvariant::Array::from(children)))
            .build();
        built
            .map(Value::Structure)
            .unwrap_or_else(|_| Value::from(0))
    }
}

/// A label with its underscores doubled: dbusmenu reads a single one as a mnemonic.
pub(crate) fn mnemonic_free(label: &str) -> String {
    label.replace('_', "__")
}

/// One item of the menu tree as dbusmenu sends it: `(ia{sv}av)`, each child a variant holding the
/// same structure.
#[derive(Debug, serde::Serialize, zbus::zvariant::Type)]
pub(crate) struct LayoutItem {
    pub id: i32,
    pub properties: HashMap<String, OwnedValue>,
    pub children: Vec<OwnedValue>,
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use zbus::zvariant::Type as _;

    fn menus() -> Vec<Menu> {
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
                vec![
                    Entry::Action(Action::new("grid", "Show grid").checked(true)),
                    Entry::Submenu(Menu::new(
                        "Zoom",
                        vec![Entry::Action(
                            Action::new("zoom.in", "Zoom in").enabled(false),
                        )],
                    )),
                ],
            ),
        ]
    }

    fn text(p: &HashMap<String, OwnedValue>, key: &str) -> Option<String> {
        p.get(key)
            .and_then(|v| <&str>::try_from(v).ok())
            .map(str::to_string)
    }

    #[test]
    fn rows_are_numbered_depth_first_from_one() {
        let s = Shared::of(&menus());
        assert_eq!(s.root, vec![1, 5]);
        assert_eq!(s.children(1), &[2, 3, 4]);
        assert_eq!(s.children(5), &[6, 7]);
        assert_eq!(s.children(7), &[8]);
        assert_eq!(s.children(0), s.root.as_slice());
        assert!(s.children(2).is_empty());
    }

    #[test]
    fn properties_say_what_the_shell_draws() {
        let s = Shared::of(&menus());
        assert_eq!(text(&s.properties(2), "label").as_deref(), Some("About"));
        assert_eq!(text(&s.properties(3), "type").as_deref(), Some("separator"));
        assert_eq!(
            text(&s.properties(1), "children-display").as_deref(),
            Some("submenu")
        );
        let grid = s.properties(6);
        assert_eq!(text(&grid, "toggle-type").as_deref(), Some("checkmark"));
        assert_eq!(
            grid.get("toggle-state").and_then(|v| i32::try_from(v).ok()),
            Some(1)
        );
        assert_eq!(
            s.properties(8)
                .get("enabled")
                .and_then(|v| bool::try_from(v).ok()),
            Some(false)
        );
        assert!(s.properties(99).is_empty());
    }

    #[test]
    fn stray_separators_and_empty_menus_are_left_out() {
        let odd = vec![
            Menu::new(
                "A",
                vec![
                    Entry::Separator,
                    Entry::action("x", "X"),
                    Entry::Separator,
                    Entry::Separator,
                    Entry::action("y", "Y"),
                    Entry::Separator,
                ],
            ),
            Menu::new("Empty", vec![]),
            Menu::new("OnlySeparators", vec![Entry::Separator]),
        ];
        let s = Shared::of(&odd);
        let kinds: Vec<_> = s
            .children(1)
            .iter()
            .map(|id| matches!(s.rows.get(id), Some(Row::Separator)))
            .collect();
        assert_eq!(kinds, vec![false, true, false], "x, one separator, y");
        assert_eq!(s.root.len(), 1, "a menu with nothing in it is not exported");
        let nested = vec![Menu::new(
            "M",
            vec![
                Entry::Submenu(Menu::new("Nothing", vec![])),
                Entry::action("z", "Z"),
            ],
        )];
        let s = Shared::of(&nested);
        assert_eq!(s.children(1).len(), 1, "an empty submenu is not exported");
    }

    #[test]
    fn layout_nests_children_and_stops_at_depth() {
        let s = Shared::of(&menus());
        assert_eq!(LayoutItem::SIGNATURE.to_string(), "(ia{sv}av)");
        assert_eq!(s.layout_item(0, -1).children.len(), 2);
        assert!(s.layout_item(0, 0).children.is_empty());
        assert_eq!(s.layout_item(1, 1).children.len(), 3);
    }

    #[test]
    fn replace_reports_only_real_changes() {
        let mut s = Shared::of(&menus());
        assert!(!s.replace(&menus()), "the same menus change nothing");
        assert_eq!(s.revision, 1);
        let mut changed = menus();
        if let Entry::Action(a) = &mut changed[0].entries[0] {
            a.enabled = false;
        }
        assert!(s.replace(&changed));
        assert_eq!(s.revision, 2);
        assert!(!s.replace(&changed));
    }

    #[test]
    fn underscores_are_not_mnemonics() {
        assert_eq!(mnemonic_free("A_B"), "A__B");
    }
}
