// SPDX-License-Identifier: MIT
//! Saved workspaces: which panels are open, how wide, and whether the ribbon is folded, per
//! activity (Torno: Sketch, Model, Assembly; Vortia: Mesh, Setup, Results; Circuito: Schematic,
//! Simulation, PCB). The model and its storage are shared so every app saves, restores and
//! resets them the same way; what each panel *is* stays the app's business.
//!
//! The stored form is a small versioned text so it needs no dependency and survives a hand
//! edit. Reading is lenient: a bad line is skipped and a bad file yields the defaults, never an
//! error the user has to resolve.

use std::fmt::Write as _;

/// The format version written on the first line.
pub const VERSION: u32 = 1;
const MAX_WORKSPACES: usize = 32;
const MAX_PANELS: usize = 64;

/// One panel in a workspace.
#[derive(Clone, Debug, PartialEq)]
pub struct PanelState {
    /// The app's id for the panel (`navigator`, `properties`, `console`…).
    pub id: String,
    pub open: bool,
    /// Width (side panels) or height (bottom panel), in points. `None`: the default.
    pub size: Option<f32>,
}

/// A named arrangement.
#[derive(Clone, Debug, PartialEq)]
pub struct Workspace {
    /// Stable id (`sketch`); never shown.
    pub id: String,
    /// The display name, already translated by the app, or the user's own for a custom one.
    pub name: String,
    pub panels: Vec<PanelState>,
    pub ribbon_folded: bool,
}

/// The set an app keeps, with the active one.
#[derive(Clone, Debug, PartialEq)]
pub struct Workspaces {
    pub items: Vec<Workspace>,
    pub active: usize,
}

fn clean(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control() && *c != '|' && *c != ';')
        .collect()
}

impl Workspaces {
    /// The built-in workspaces: they are what Reset returns to.
    pub fn new(defaults: Vec<Workspace>) -> Self {
        Workspaces {
            items: defaults,
            active: 0,
        }
    }

    pub fn active(&self) -> Option<&Workspace> {
        self.items.get(self.active)
    }

    pub fn active_mut(&mut self) -> Option<&mut Workspace> {
        self.items.get_mut(self.active)
    }

    /// Makes the workspace with `id` active; false when there is none.
    pub fn activate(&mut self, id: &str) -> bool {
        match self.items.iter().position(|w| w.id == id) {
            Some(i) => {
                self.active = i;
                true
            }
            None => false,
        }
    }

    /// Saves a copy of the active workspace under `name`, and makes it active.
    pub fn save_as(&mut self, name: &str) -> bool {
        let name = clean(name);
        let name = name.trim();
        if name.is_empty() || self.items.len() >= MAX_WORKSPACES {
            return false;
        }
        let Some(current) = self.active().cloned() else {
            return false;
        };
        let mut id = format!("custom-{}", self.items.len());
        while self.items.iter().any(|w| w.id == id) {
            id.push('x');
        }
        self.items.push(Workspace {
            id,
            name: name.to_owned(),
            ..current
        });
        self.active = self.items.len() - 1;
        true
    }

    /// Puts the workspace with `id` back to what `defaults` says (a custom one is removed).
    pub fn reset(&mut self, id: &str, defaults: &[Workspace]) {
        if let Some(d) = defaults.iter().find(|d| d.id == id) {
            if let Some(w) = self.items.iter_mut().find(|w| w.id == id) {
                *w = d.clone();
            }
        } else if let Some(i) = self.items.iter().position(|w| w.id == id) {
            self.items.remove(i);
            self.active = self.active.min(self.items.len().saturating_sub(1));
        }
    }

    /// The stored text.
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "workspaces v{VERSION}");
        let _ = writeln!(out, "active {}", self.active);
        for w in &self.items {
            let _ = writeln!(
                out,
                "workspace {}|{}|{}",
                clean(&w.id),
                clean(&w.name),
                u8::from(w.ribbon_folded)
            );
            for p in &w.panels {
                let size = p
                    .size
                    .filter(|s| s.is_finite())
                    .map_or(String::new(), |s| format!("{s:.0}"));
                let _ = writeln!(out, "panel {}|{}|{}", clean(&p.id), u8::from(p.open), size);
            }
        }
        out
    }

    /// Reads stored text onto `defaults`: workspaces the file lacks keep their default, and an
    /// unreadable file gives the defaults.
    pub fn from_text(text: &str, defaults: Vec<Workspace>) -> Self {
        let mut lines = text.lines();
        let mut out = Workspaces::new(defaults);
        if lines.next().map(str::trim) != Some(&format!("workspaces v{VERSION}")) {
            return out;
        }
        let mut read: Vec<Workspace> = Vec::new();
        let mut active = 0usize;
        for line in lines {
            let (key, rest) = line.split_once(' ').unwrap_or((line, ""));
            match key {
                "active" => active = rest.trim().parse().unwrap_or(0),
                "workspace" if read.len() < MAX_WORKSPACES => {
                    let f: Vec<&str> = rest.split('|').collect();
                    if let [id, name, folded] = f[..] {
                        if !id.is_empty() && !name.is_empty() {
                            read.push(Workspace {
                                id: id.into(),
                                name: name.into(),
                                panels: Vec::new(),
                                ribbon_folded: folded == "1",
                            });
                        }
                    }
                }
                "panel" => {
                    let f: Vec<&str> = rest.split('|').collect();
                    if let (Some(w), [id, open, size]) = (read.last_mut(), &f[..]) {
                        if w.panels.len() < MAX_PANELS && !id.is_empty() {
                            w.panels.push(PanelState {
                                id: (*id).into(),
                                open: *open == "1",
                                size: size
                                    .parse()
                                    .ok()
                                    .filter(|s: &f32| s.is_finite() && *s > 0.0 && *s < 8192.0),
                            });
                        }
                    }
                }
                _ => {}
            }
        }
        for r in read {
            match out.items.iter_mut().find(|w| w.id == r.id) {
                // A built-in keeps the app's display name (it may be translated or renamed).
                Some(slot) => {
                    slot.panels = r.panels;
                    slot.ribbon_folded = r.ribbon_folded;
                }
                None => out.items.push(r),
            }
        }
        out.active = active.min(out.items.len().saturating_sub(1));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn defaults() -> Vec<Workspace> {
        let panel = |id: &str, open| PanelState {
            id: id.into(),
            open,
            size: None,
        };
        vec![
            Workspace {
                id: "model".into(),
                name: "Model".into(),
                panels: vec![panel("navigator", true), panel("properties", true)],
                ribbon_folded: false,
            },
            Workspace {
                id: "sketch".into(),
                name: "Sketch".into(),
                panels: vec![panel("navigator", false)],
                ribbon_folded: true,
            },
        ]
    }

    #[test]
    fn round_trips_and_keeps_customs() {
        let mut w = Workspaces::new(defaults());
        w.items[0].panels[0].size = Some(300.0);
        assert!(w.save_as("My layout"));
        let back = Workspaces::from_text(&w.to_text(), defaults());
        assert_eq!(back.items.len(), 3);
        assert_eq!(back.items[0].panels[0].size, Some(300.0));
        assert_eq!(back.active().map(|a| a.name.as_str()), Some("My layout"));
    }

    #[test]
    fn hostile_text_gives_defaults_not_errors() {
        for junk in [
            "",
            "garbage",
            "workspaces v99\nworkspace a|b|1",
            "workspaces v1\nactive 999999\npanel x|1|NaN\nworkspace |n|0",
        ] {
            let w = Workspaces::from_text(junk, defaults());
            assert!(w.active < w.items.len());
            assert!(w.items.len() >= 2);
        }
        let w = Workspaces::from_text(
            "workspaces v1\nworkspace model|M|0\npanel p|1|inf",
            defaults(),
        );
        assert_eq!(w.items[0].panels[0].size, None);
    }

    #[test]
    fn reset_restores_a_builtin_and_drops_a_custom() {
        let mut w = Workspaces::new(defaults());
        w.items[0].panels.clear();
        w.reset("model", &defaults());
        assert_eq!(w.items[0].panels.len(), 2);
        w.save_as("x");
        let id = w.items[2].id.clone();
        w.reset(&id, &defaults());
        assert_eq!(w.items.len(), 2);
        assert!(w.active < 2);
        assert!(!w.save_as("   "));
        assert!(!w.activate("nope"));
    }

    #[test]
    fn names_cannot_break_the_format() {
        let mut w = Workspaces::new(defaults());
        assert!(w.save_as("a|b\nc;d"));
        let back = Workspaces::from_text(&w.to_text(), defaults());
        assert_eq!(back.items.len(), 3);
        assert_eq!(back.items[2].name, "abcd");
    }
}
