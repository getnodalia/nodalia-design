//! The **mode selector**: an island of its own at the left of the tools, with the mode's drawing,
//! its name and a chevron, and the app's accent along its top edge. It opens the list of modes.
//!
//! Every engineering app has it in the same place. In a CAD editor it is as tall as the ribbon
//! ([`super::layout::RIBBON_TALL`]): the drawing over the name. Beside a one-row bar it is one row:
//! the drawing, the name and the chevron. The rect decides which.
//!
//! ```no_run
//! # fn draw(ui: &mut egui::Ui, rect: egui::Rect) {
//! use nodalia_theme::engineering::{mode, Look};
//! use nodalia_theme::{Accent, Mode};
//!
//! let look = Look::new(Mode::Dark.palette_with(Accent::Forja));
//! let modes = [
//!     mode::Entry { icon: "module-draft", name: "Drawing", line: "2D drafting" },
//!     mode::Entry { icon: "module-solid", name: "3D modelling", line: "Solids and surfaces" },
//! ];
//! if let Some(picked) = mode::island(ui, &look, rect, &mode::Selector { label: "Mode", modes: &modes, selected: 0 }) {
//!     // open mode `picked`
//! }
//! # }
//! ```

use egui::{pos2, vec2, Align2, FontFamily, FontId, Rect, Response, Role, Sense, Ui, WidgetInfo};

use super::{caption, layout, menu, Look, SEMIBOLD};
use crate::{for_egui::color, icons};

/// The width of the tall island.
pub const WIDTH: f32 = 124.0;
/// From this height the drawing stands over the name.
const TALL: f32 = 80.0;
/// A row of the list of modes.
const ROW: f32 = 46.0;
/// The least width of the list of modes.
const MENU_WIDTH: f32 = 252.0;

/// A mode of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry<'a> {
    /// A module drawing (`module-*`, [`icons::suite`]).
    pub icon: &'a str,
    /// Its name, already translated.
    pub name: &'a str,
    /// What it is for, in a few words, already translated. Empty for none.
    pub line: &'a str,
}

/// What the island shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selector<'a> {
    /// What it selects ("Mode"), for a screen reader, already translated.
    pub label: &'a str,
    pub modes: &'a [Entry<'a>],
    /// The current mode's place in `modes`.
    pub selected: usize,
}

fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SEMIBOLD.into()))
}

/// Paints a module drawing: its pieces in the interface's inks and one in the app's accent.
fn paint_module(ui: &Ui, look: &Look, rect: Rect, name: &str) {
    if let Some(drawing) = icons::suite::get(name) {
        let p = &look.palette;
        icons::suite::paint_color_drawing(
            ui.painter(),
            rect,
            drawing,
            color(p.text_primary),
            color(p.accent_default),
        );
    }
}

fn chevron(ui: &Ui, look: &Look, at: egui::Pos2) {
    if let Some(glyph) = icons::get("chevron-down") {
        icons::paint(
            ui.painter(),
            Rect::from_center_size(at, vec2(12.0, 12.0)),
            glyph,
            icons::Style::bold(color(look.palette.text_secondary)),
        );
    }
}

/// The width the one-row island needs for `name`.
pub fn row_width(ui: &Ui, name: &str) -> f32 {
    let name =
        ui.painter()
            .layout_no_wrap(name.to_owned(), semibold(14.0), egui::Color32::PLACEHOLDER);
    12.0 + 26.0 + 10.0 + name.size().x + 8.0 + 12.0 + 12.0
}

/// Draws the island in `rect` and, while it is open, its list. Returns the mode picked.
pub fn island(ui: &mut Ui, look: &Look, rect: Rect, selector: &Selector) -> Option<usize> {
    let p = &look.palette;
    let current = selector.modes.get(selector.selected);
    let name = current.map_or("", |m| m.name);
    let resp = ui.interact(rect, ui.scope_id().with("ndl_mode_island"), Sense::click());
    resp.widget_info(|| {
        WidgetInfo::labeled(Role::Button, true, format!("{}: {name}", selector.label))
    });
    let open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&resp));
    let radius = layout::ISLAND_RADIUS;
    let painter = ui.painter().clone();
    // The accent's edge is the top of the island's own shape, so it follows its corners.
    painter.rect_filled(rect, radius, color(p.accent_default));
    let body = painter.with_clip_rect(
        rect.with_min_y(rect.top() + 2.0)
            .intersect(painter.clip_rect()),
    );
    body.rect_filled(rect, radius, color(p.surface_panel));
    if resp.hovered() || open {
        body.rect_filled(rect, radius, color(p.control_bg_hover).gamma_multiply(0.6));
    }
    let text = |room: f32| {
        let mut job = egui::text::LayoutJob::simple_singleline(
            name.to_owned(),
            semibold(14.0),
            color(p.text_primary),
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(room.max(0.0));
        painter.layout_job(job)
    };
    if rect.height() >= TALL {
        // The drawing, the name and the chevron are one block, centred.
        let side = 44.0;
        let top = rect.center().y - 41.0;
        let drawing =
            Rect::from_min_size(pos2(rect.center().x - side / 2.0, top), vec2(side, side));
        if let Some(mode) = current {
            paint_module(ui, look, drawing, mode.icon);
        }
        let name = text(rect.width() - 16.0);
        let at = pos2(
            rect.center().x - name.size().x / 2.0,
            drawing.bottom() + 17.0 - name.size().y / 2.0,
        );
        painter.galley(at, name, color(p.text_primary));
        chevron(ui, look, pos2(rect.center().x, drawing.bottom() + 35.0));
    } else {
        let drawing = Rect::from_center_size(
            pos2(rect.left() + 12.0 + 13.0, rect.center().y),
            vec2(26.0, 26.0),
        );
        if let Some(mode) = current {
            paint_module(ui, look, drawing, mode.icon);
        }
        let name = text(rect.right() - 32.0 - (drawing.right() + 10.0));
        let at = pos2(
            drawing.right() + 10.0,
            rect.center().y - name.size().y / 2.0,
        );
        painter.galley(at, name, color(p.text_primary));
        chevron(ui, look, pos2(rect.right() - 18.0, rect.center().y + 0.5));
    }
    let mut picked = None;
    menu::popup(egui::Popup::menu(&resp), look).show(|ui| {
        // Fixed: the rows take all the room there is, so a minimum alone lets the menu grow.
        ui.set_width(MENU_WIDTH);
        for (i, mode) in selector.modes.iter().enumerate() {
            if row(ui, look, mode, i == selector.selected).clicked() {
                picked = Some(i);
                ui.close();
            }
        }
    });
    picked
}

/// A mode in the list: its drawing, its name and what it is for.
fn row(ui: &mut Ui, look: &Look, mode: &Entry, selected: bool) -> Response {
    let p = &look.palette;
    let measure = |text: &str, font: FontId| {
        ui.painter()
            .layout_no_wrap(text.to_owned(), font, egui::Color32::PLACEHOLDER)
            .size()
            .x
    };
    let words = measure(mode.name, semibold(13.0)).max(measure(mode.line, caption()));
    let width = ui.available_width().max(words + 64.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(width, ROW), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::MenuItemRadio, true, selected, mode.name));
    if selected {
        ui.painter()
            .rect_filled(rect, layout::ROW_RADIUS, color(p.accent_subtle));
    } else if resp.hovered() || resp.has_focus() {
        ui.painter()
            .rect_filled(rect, layout::ROW_RADIUS, color(p.control_bg_hover));
    }
    let drawing = Rect::from_center_size(
        pos2(rect.left() + 10.0 + 15.0, rect.center().y),
        vec2(30.0, 30.0),
    );
    paint_module(ui, look, drawing, mode.icon);
    let x = drawing.right() + 12.0;
    let (name_y, line_y) = if mode.line.is_empty() {
        (rect.center().y, rect.center().y)
    } else {
        (rect.center().y - 8.0, rect.center().y + 9.0)
    };
    ui.painter().text(
        pos2(x, name_y),
        Align2::LEFT_CENTER,
        mode.name,
        semibold(13.0),
        color(p.text_primary),
    );
    ui.painter().text(
        pos2(x, line_y),
        Align2::LEFT_CENTER,
        mode.line,
        caption(),
        color(p.text_secondary),
    );
    resp
}
