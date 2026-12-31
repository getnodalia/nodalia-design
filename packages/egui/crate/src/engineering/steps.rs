//! The **steps bar**: the stages of a job in the order they are done, in one row beside the mode
//! selector. It takes the ribbon's place in the apps that follow a process instead of editing a
//! drawing (Vortia: geometry, mesh, physics, calculation, results).
//!
//! Each step has its drawing, its name and a line that says how it stands ("7 500 cells"). A step
//! that is done shows a check, one that is running a moving ring, one that needs attention its
//! mark. Any step can be opened at any time; the bar tells the order, it does not impose it.
//!
//! A narrow bar drops the lines first, then the names of the steps that are not open.
//!
//! ```no_run
//! # fn draw(ui: &mut egui::Ui, rect: egui::Rect) {
//! use nodalia_theme::engineering::{steps, Look};
//! use nodalia_theme::{Accent, Mode};
//!
//! let look = Look::new(Mode::Dark.palette_with(Accent::Vortia)).with_drafting();
//! let items = [
//!     steps::Step { icon: "flow-mesh", name: "Mesh", detail: "7 500 cells", state: steps::State::Done },
//!     steps::Step { icon: "flow-contour", name: "Results", detail: "", state: steps::State::Waiting },
//! ];
//! if let Some(picked) = steps::bar(ui, &look, rect, &items, 0) {
//!     // open step `picked`
//! }
//! # }
//! ```

use egui::{pos2, vec2, FontFamily, FontId, Rect, Response, Role, Sense, Stroke, Ui, WidgetInfo};

use super::{layout, paint_drafting, Look, SEMIBOLD};
use crate::{for_egui::color, icons};

/// The height of the bar, the same as the one-row mode selector beside it.
pub const HEIGHT: f32 = 48.0;
/// The room from a step's edge to what it shows.
const PAD: f32 = 14.0;
const DRAWING: f32 = 24.0;
const MARK: f32 = 14.0;

/// How a step stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    /// Not done yet.
    #[default]
    Waiting,
    Running,
    Done,
    /// Something in it needs a look.
    Attention,
}

/// A step of the process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step<'a> {
    /// A drafting drawing ([`icons::drafting`]).
    pub icon: &'a str,
    /// Its name, already translated.
    pub name: &'a str,
    /// How it stands, in a few words, already translated. Empty for none.
    pub detail: &'a str,
    pub state: State,
}

/// How much of each step fits.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fit {
    Everything,
    Names,
    Drawings,
}

fn name_font() -> FontId {
    FontId::new(13.0, FontFamily::Name(SEMIBOLD.into()))
}

fn detail_font() -> FontId {
    FontId::new(11.5, super::caption().family)
}

/// Draws the bar in `rect` with step `selected` open. Returns the step asked for.
pub fn bar(ui: &mut Ui, look: &Look, rect: Rect, steps: &[Step], selected: usize) -> Option<usize> {
    let p = &look.palette;
    ui.painter()
        .rect_filled(rect, layout::ISLAND_RADIUS, color(p.surface_panel));
    if steps.is_empty() {
        return None;
    }
    let width = rect.width() / steps.len() as f32;
    let measure = |text: &str, font: FontId| {
        ui.painter()
            .layout_no_wrap(text.to_owned(), font, egui::Color32::PLACEHOLDER)
            .size()
            .x
    };
    let around = PAD * 2.0 + DRAWING + 10.0 + MARK + 8.0;
    let names = steps
        .iter()
        .map(|s| measure(s.name, name_font()))
        .fold(0.0, f32::max);
    let fit = if width >= around + names.max(92.0) {
        Fit::Everything
    } else if width >= around + names {
        Fit::Names
    } else {
        Fit::Drawings
    };
    // With drawings only, the open step takes the room the others leave and keeps its name.
    let small = PAD + DRAWING + 8.0 + MARK + PAD * 0.5;
    let small = small.min(width);
    let mut left = rect.left();
    let mut picked = None;
    for (i, step) in steps.iter().enumerate() {
        let open = i == selected;
        let w = match (fit, open) {
            (Fit::Drawings, true) => rect.width() - small * (steps.len() as f32 - 1.0),
            (Fit::Drawings, false) => small,
            _ => width,
        };
        let cell = Rect::from_min_size(pos2(left, rect.top()), vec2(w, rect.height()));
        left += w;
        if draw(ui, look, rect, cell, step, (i, open), fit).clicked() && !open {
            picked = Some(i);
        }
        let beside_open = open || i + 1 == selected;
        if i + 1 < steps.len() && !beside_open {
            ui.painter().vline(
                cell.right(),
                rect.center().y - 10.0..=rect.center().y + 10.0,
                Stroke::new(1.0, color(super::group_divider(p))),
            );
        }
    }
    picked
}

fn draw(
    ui: &mut Ui,
    look: &Look,
    bar: Rect,
    cell: Rect,
    step: &Step,
    (index, open): (usize, bool),
    fit: Fit,
) -> Response {
    let p = &look.palette;
    let resp = ui.interact(
        cell,
        ui.scope_id().with(("ndl_step", index)),
        Sense::click(),
    );
    resp.widget_info(|| {
        let text = if step.detail.is_empty() {
            step.name.to_owned()
        } else {
            format!("{}: {}", step.name, step.detail)
        };
        WidgetInfo::selected(Role::Tab, true, open, text)
    });
    // The fill is the bar's own shape seen through the step, so the end ones keep its corners.
    let inside = ui
        .painter()
        .with_clip_rect(cell.intersect(ui.painter().clip_rect()));
    if open {
        inside.rect_filled(bar, layout::ISLAND_RADIUS, color(p.accent_subtle));
        let edge = inside.with_clip_rect(
            cell.with_min_y(cell.bottom() - 2.0)
                .intersect(inside.clip_rect()),
        );
        edge.rect_filled(bar, layout::ISLAND_RADIUS, color(p.accent_default));
    } else if resp.hovered() || resp.has_focus() {
        inside.rect_filled(bar, layout::ISLAND_RADIUS, color(p.control_bg_hover));
    }
    let drawing = Rect::from_center_size(
        pos2(cell.left() + PAD + DRAWING / 2.0, cell.center().y),
        vec2(DRAWING, DRAWING),
    );
    paint_drafting(ui.painter(), drawing, look, step.icon);
    let mark = Rect::from_center_size(
        pos2(cell.right() - PAD - MARK / 2.0, cell.center().y),
        vec2(MARK, MARK),
    );
    let named = fit != Fit::Drawings || open;
    if named {
        let room = mark.left() - 6.0 - (drawing.right() + 10.0);
        let line = |text: &str, font: FontId, ink: crate::Rgba| {
            let mut job =
                egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color(ink));
            job.wrap = egui::text::TextWrapping::truncate_at_width(room.max(0.0));
            ui.painter().layout_job(job)
        };
        let name = line(step.name, name_font(), p.text_primary);
        let x = drawing.right() + 10.0;
        if fit == Fit::Names || step.detail.is_empty() {
            let y = cell.center().y - name.size().y / 2.0;
            ui.painter().galley(pos2(x, y), name, color(p.text_primary));
        } else {
            let detail = line(step.detail, detail_font(), p.text_secondary);
            let block = name.size().y + detail.size().y;
            let y = cell.center().y - block / 2.0;
            let under = y + name.size().y;
            ui.painter().galley(pos2(x, y), name, color(p.text_primary));
            ui.painter()
                .galley(pos2(x, under), detail, color(p.text_secondary));
        }
    }
    paint_state(ui, look, mark, step.state);
    if named {
        resp
    } else {
        resp.on_hover_text(step.name)
    }
}

fn paint_state(ui: &Ui, look: &Look, rect: Rect, state: State) {
    let p = &look.palette;
    let glyph = |name: &str, ink: crate::Rgba| {
        if let Some(icon) = icons::get(name) {
            icons::paint(ui.painter(), rect, icon, icons::Style::bold(color(ink)));
        }
    };
    match state {
        State::Waiting => {}
        State::Done => glyph("check", p.status_success_fg),
        State::Attention => glyph("warning", p.status_warning_fg),
        State::Running => {
            egui::Spinner::new()
                .size(MARK)
                .color(color(p.accent_default))
                .paint_at(ui, rect);
        }
    }
}
