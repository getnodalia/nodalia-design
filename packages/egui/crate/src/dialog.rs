//! Dialogs with tabs that keep their size.
//!
//! An `egui::Window` that is not resizable is as big as its content, so a dialog with tabs
//! shrinks (around its centre) when the person picks a tab with less in it, and the buttons every
//! tab shares (OK, Cancel…) jump. [`tab_body`] wraps the part of the dialog that changes with the
//! tab: it remembers the largest size any tab has needed while the dialog is open and keeps every
//! tab at least that big, and a body taller or wider than most of the screen scrolls inside it
//! instead of growing the dialog. Whatever the app draws after the body (the shared buttons)
//! then sits in the same place on every tab.
//!
//! ```no_run
//! # fn draw(ctx: &egui::Context, tab: usize) {
//! egui::Window::new("Preferences").resizable(false).show(ctx, |ui| {
//!     // …the tab strip…
//!     nodalia_theme::dialog::tab_body(ui, "prefs_body", |ui| {
//!         ui.label(format!("tab {tab}"));
//!     });
//!     // …the shared buttons…
//! });
//! # }
//! ```

use std::{fmt::Debug, hash::Hash};

use egui::{vec2, ScrollArea, Ui, Vec2};

/// The share of the window a body may take before it scrolls.
const MAX_SHARE: Vec2 = vec2(0.85, 0.72);

#[derive(Clone, Copy, Default)]
struct Seen {
    size: Vec2,
    /// The frame this body was last drawn, to start over when the dialog is opened again.
    frame: u64,
}

/// Draws `body` at least as big as the biggest tab drawn so far in this dialog, scrolling when it
/// needs more than most of the window. `id` names the dialog's body and must be the same on every
/// tab and different from other dialogs'. The size is forgotten once the dialog has been closed for
/// a frame, so the next time it opens it fits its first tab.
pub fn tab_body<R>(ui: &mut Ui, id: impl Hash + Debug, body: impl FnOnce(&mut Ui) -> R) -> R {
    let key = egui::Id::NULL.with(("ndl_tab_body", id));
    let frame = ui.ctx().cumulative_frame_nr();
    let window = ui.ctx().content_rect().size();
    let cap = vec2(
        (window.x * MAX_SHARE.x).max(240.0),
        (window.y * MAX_SHARE.y).max(160.0),
    );

    let mut seen: Seen = ui.data(|d| d.get_temp(key)).unwrap_or_default();
    if frame > seen.frame.saturating_add(2) {
        seen = Seen::default();
    }
    let floor = seen.size.min(cap);

    let output = ScrollArea::both()
        .id_salt(key)
        .auto_shrink([true, true])
        .min_scrolled_width(floor.x)
        .min_scrolled_height(floor.y)
        .max_width(cap.x)
        .max_height(cap.y)
        .show(ui, |ui| {
            ui.set_min_size(floor);
            let result = body(ui);
            (result, ui.min_rect().size())
        });
    let (result, used) = output.inner;

    seen.size = seen.size.max(used.min(cap).max(floor));
    seen.frame = frame;
    ui.data_mut(|d| d.insert_temp(key, seen));
    result
}

/// The same floor as [`tab_body`] for a dialog whose tab body can't be put in a closure (early
/// returns, borrows shared with the buttons below). Call [`TabFloor::begin`] where the tab's
/// content starts and [`TabFloor::end`] where it ends, before the shared buttons: `end` adds the
/// space a smaller tab is short of, so the buttons stay where they were on the biggest tab seen
/// so far. It never scrolls, so a dialog taller than the window is for [`tab_body`].
#[must_use = "call end() where the tab's content ends"]
pub struct TabFloor {
    key: egui::Id,
    top: f32,
    frame: u64,
    seen: Seen,
}

impl TabFloor {
    /// Starts measuring the tab's content at the cursor, and keeps it as wide as the widest tab.
    pub fn begin(ui: &mut Ui, id: impl Hash + Debug) -> Self {
        let key = egui::Id::NULL.with(("ndl_tab_floor", id));
        let frame = ui.ctx().cumulative_frame_nr();
        let mut seen: Seen = ui.data(|d| d.get_temp(key)).unwrap_or_default();
        if frame > seen.frame.saturating_add(2) {
            seen = Seen::default();
        }
        ui.set_min_width(seen.size.x);
        TabFloor {
            key,
            top: ui.cursor().min.y,
            frame,
            seen,
        }
    }

    /// Ends the tab's content: pads it to the tallest tab seen and remembers its size.
    pub fn end(self, ui: &mut Ui) {
        let used = (ui.cursor().min.y - self.top).max(0.0);
        let short = self.seen.size.y - used;
        if short > 0.0 {
            ui.add_space(short);
        }
        let size = vec2(ui.min_rect().width(), used.max(self.seen.size.y));
        let seen = Seen {
            size: self.seen.size.max(size),
            frame: self.frame,
        };
        ui.data_mut(|d| d.insert_temp(self.key, seen));
    }
}
