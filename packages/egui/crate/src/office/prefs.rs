//! The Preferences page of the office apps: categories down the left, one pane of settings
//! beside them, and the display-theme choice as three icon cards. Letra, Celdas and Lámina draw
//! the same page; each app supplies its panes' contents.
//!
//! ```no_run
//! # fn draw(ui: &mut egui::Ui, look: &nodalia_theme::office::Look) {
//! use nodalia_theme::office::{self, prefs::{self, Pane}};
//!
//! let panes = [Pane::new("general", "General", "settings"), Pane::new("editing", "Editing", "pencil")];
//! let mut selected = String::from("general");
//! office::page(ui, look, "Preferences", |ui| {
//!     if let Some(id) = prefs::layout(ui, look, &panes, &selected, |ui| {
//!         office::hint(ui, look, "The settings of the selected pane go here.");
//!     }) {
//!         selected = id;
//!     }
//! });
//! # }
//! ```

use egui::{
    pos2, vec2, Align, Align2, CornerRadius, Layout, Rect, Response, RichText, Role, Sense, Stroke,
    StrokeKind, Ui, UiBuilder, WidgetInfo,
};

use super::Look;
use crate::{for_egui::color, icons};

/// Width of the category column.
pub const CATEGORY_WIDTH: f32 = 176.0;
/// Height of a category row.
pub const CATEGORY_ROW: f32 = 36.0;
/// Space between the category column and the pane.
const GUTTER: f32 = 28.0;
/// Narrower than this the categories lie in a row above the pane.
const STACK_BELOW: f32 = 560.0;

/// A category of Preferences.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pane<'a> {
    /// Stable id the app switches on.
    pub id: &'a str,
    /// The label, already translated.
    pub label: &'a str,
    /// An NDL icon name.
    pub icon: &'a str,
}

impl<'a> Pane<'a> {
    pub const fn new(id: &'a str, label: &'a str, icon: &'a str) -> Self {
        Self { id, label, icon }
    }
}

/// Draws the categories and, beside them, the selected pane through `body`. Returns the id of the
/// category clicked this frame. Call it inside [`super::page`].
pub fn layout(
    ui: &mut Ui,
    look: &Look,
    panes: &[Pane],
    selected: &str,
    body: impl FnOnce(&mut Ui),
) -> Option<String> {
    let mut picked = None;
    let pane = panes.iter().find(|p| p.id == selected).or(panes.first());
    let heading = |ui: &mut Ui| {
        if let Some(pane) = pane {
            ui.label(
                RichText::new(pane.label)
                    .font(look.bold_font(19.0))
                    .color(color(look.palette.text_primary)),
            );
            ui.add_space(12.0);
        }
    };
    if ui.available_width() < STACK_BELOW {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for p in panes {
                if chip(ui, look, p, pane.is_some_and(|s| s.id == p.id)).clicked() {
                    picked = Some(p.id.to_string());
                }
            }
        });
        ui.add_space(16.0);
        heading(ui);
        body(ui);
        return picked;
    }
    // In a right-to-left interface the row (and the column's alignment) already run from the
    // right, because both follow the enclosing layout.
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = GUTTER;
        let align = if ui.layout().prefer_right_to_left() {
            Align::Max
        } else {
            Align::Min
        };
        ui.allocate_ui_with_layout(vec2(CATEGORY_WIDTH, 0.0), Layout::top_down(align), |ui| {
            ui.set_width(CATEGORY_WIDTH);
            ui.spacing_mut().item_spacing.y = 2.0;
            for p in panes {
                if category(ui, look, p, pane.is_some_and(|s| s.id == p.id)).clicked() {
                    picked = Some(p.id.to_string());
                }
            }
        });
        column(ui, |ui| {
            ui.set_width(ui.available_width());
            heading(ui);
            body(ui);
        });
    });
    picked
}

/// A column aligned to the side the enclosing layout starts from (`ui.vertical` always starts at
/// the left, which would break a right-to-left page).
fn column<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let align = if ui.layout().prefer_right_to_left() {
        Align::Max
    } else {
        Align::Min
    };
    ui.scope_builder(UiBuilder::new().layout(Layout::top_down(align)), add)
        .inner
}

/// One category row: the selected one in the accent's soft tint with accent ink.
fn category(ui: &mut Ui, look: &Look, pane: &Pane, selected: bool) -> Response {
    let p = &look.palette;
    let (rect, resp) = ui.allocate_exact_size(vec2(CATEGORY_WIDTH, CATEGORY_ROW), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::Tab, true, selected, pane.label));
    let painter = ui.painter();
    let ink = if selected {
        painter.rect_filled(rect, 10.0, color(p.accent_subtle));
        color(p.accent_text)
    } else {
        if resp.hovered() {
            painter.rect_filled(rect, 10.0, color(p.control_bg_hover));
        }
        color(p.text_primary)
    };
    let rtl = ui.layout().prefer_right_to_left();
    let lead = |inset: f32| {
        if rtl {
            rect.right() - inset
        } else {
            rect.left() + inset
        }
    };
    if let Some(icon) = icons::get(pane.icon) {
        let glyph = Rect::from_center_size(pos2(lead(20.0), rect.center().y), vec2(16.0, 16.0));
        icons::paint(painter, glyph, icon, icons::Style::bold(ink));
    }
    let font = if selected {
        look.bold_font(13.5)
    } else {
        look.font(13.5)
    };
    painter.text(
        pos2(lead(40.0), rect.center().y),
        if rtl {
            Align2::RIGHT_CENTER
        } else {
            Align2::LEFT_CENTER
        },
        pane.label,
        font,
        ink,
    );
    resp
}

/// A category as a pill, for a window too narrow for the column.
fn chip(ui: &mut Ui, look: &Look, pane: &Pane, selected: bool) -> Response {
    let p = &look.palette;
    let font = if selected {
        look.bold_font(13.0)
    } else {
        look.font(13.0)
    };
    let galley = ui
        .painter()
        .layout_no_wrap(pane.label.to_string(), font, color(p.text_primary));
    let (rect, resp) = ui.allocate_exact_size(vec2(galley.size().x + 28.0, 30.0), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::Tab, true, selected, pane.label));
    let painter = ui.painter();
    let ink = if selected {
        painter.rect_filled(rect, 15.0, color(p.accent_subtle));
        color(p.accent_text)
    } else {
        if resp.hovered() {
            painter.rect_filled(rect, 15.0, color(p.control_bg_hover));
        }
        color(p.text_primary)
    };
    painter.galley(
        pos2(rect.left() + 14.0, rect.center().y - galley.size().y / 2.0),
        galley,
        ink,
    );
    resp
}

/// One option of a [`cards`] choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Card<'a> {
    pub label: &'a str,
    /// An NDL icon name.
    pub icon: &'a str,
}

/// Size of a card in [`cards`].
pub const CARD: egui::Vec2 = egui::Vec2::new(112.0, 76.0);

/// A choice drawn as cards, each an icon over its label: the display theme (System, Light, Dark)
/// in every office app. Returns the index clicked this frame.
pub fn cards(ui: &mut Ui, look: &Look, list: &[Card], selected: usize) -> Option<usize> {
    let p = &look.palette;
    let mut picked = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
        for (i, card) in list.iter().enumerate() {
            let on = i == selected;
            // A long label (a translation) widens its card instead of running past the edge.
            let label_width = ui
                .painter()
                .layout_no_wrap(
                    card.label.to_owned(),
                    look.bold_font(12.5),
                    egui::Color32::WHITE,
                )
                .size()
                .x;
            let size = vec2(CARD.x.max(label_width + 28.0), CARD.y);
            let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
            resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, on, card.label));
            let painter = ui.painter();
            let radius = CornerRadius::same(12);
            let fill = if on {
                p.accent_subtle
            } else if resp.hovered() {
                p.control_bg_hover
            } else {
                p.surface_raised
            };
            painter.rect_filled(rect, radius, color(fill));
            if on {
                painter.rect_stroke(
                    rect,
                    radius,
                    Stroke::new(2.0, color(p.accent_default)),
                    StrokeKind::Inside,
                );
            }
            let ink = if on { p.accent_text } else { p.text_primary };
            if let Some(icon) = icons::get(card.icon) {
                let glyph = Rect::from_center_size(
                    pos2(rect.center().x, rect.top() + 28.0),
                    vec2(24.0, 24.0),
                );
                icons::paint(painter, glyph, icon, icons::Style::bold(color(ink)));
            }
            let font = if on {
                look.bold_font(12.5)
            } else {
                look.font(12.5)
            };
            painter.text(
                pos2(rect.center().x, rect.bottom() - 16.0),
                Align2::CENTER_CENTER,
                card.label,
                font,
                color(ink),
            );
            if resp.clicked() {
                picked = Some(i);
            }
        }
    });
    picked
}
