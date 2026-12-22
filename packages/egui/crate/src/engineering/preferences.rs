// SPDX-License-Identifier: MIT
//! Preferences for the engineering apps: a sidebar of grouped pages with a search that looks
//! through every setting, and a content column of sections and rows. One component, so Forja,
//! Torno, Vortia, Ábaco, Circuito and Nexo have the same Preferences.
//!
//! The rows are flat: the label and its hint on the left, the control on the right, separated by
//! a hairline. Nothing is outlined; a control that needs a surface gets the field fill.
//!
//! ```no_run
//! # fn draw(ui: &mut egui::Ui, look: &nodalia_theme::engineering::Look) {
//! use nodalia_theme::engineering::preferences::{self as prefs, Page, State};
//! let pages = [Page::new("look", "Appearance", "Interface"), Page::new("units", "Units", "Drawing")];
//! let mut state = State::default();
//! prefs::show(ui, look, &pages, &mut state, &prefs::Labels::default(), |ui, cx, page| {
//!     if page == "look" {
//!         cx.section(ui, "Theme", |ui| {
//!             cx.row(ui, "Interface theme", "Dark, light or the system's", |ui| ui.label("Dark"));
//!         });
//!     }
//! });
//! # }
//! ```

use std::cell::{Cell, RefCell};

use egui::{vec2, Color32, CornerRadius, Rect, RichText, Sense, Ui, UiBuilder};

use super::{body, caption, field, layout, panel_title, Look};
use crate::for_egui::color;

/// One page of the sidebar. `group` is the caption it sits under; pages with the same group are
/// listed together, in the order given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Page<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub group: &'a str,
}

impl<'a> Page<'a> {
    pub fn new(id: &'a str, label: &'a str, group: &'a str) -> Self {
        Page { id, label, group }
    }
}

/// The words the component shows itself, so an app can translate them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Labels<'a> {
    pub search: &'a str,
    pub no_match: &'a str,
}

impl Default for Labels<'static> {
    fn default() -> Self {
        Labels {
            search: "Search settings",
            no_match: "No setting matches",
        }
    }
}

/// What the window remembers while it is open.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    /// The id of the selected page; empty means the first.
    pub page: String,
    pub query: String,
}

/// Width of the sidebar.
pub const SIDEBAR_WIDTH: f32 = 220.0;
/// Height of a row of the sidebar.
pub const NAV_ROW: f32 = 30.0;
/// Height of a setting row.
pub const ROW: f32 = 44.0;

/// The least width the label and its hint keep, however wide the control is.
const MIN_TEXT: f32 = 160.0;
/// Between the text and the control.
const GAP: f32 = 16.0;
/// Between the label and its hint.
const HINT_GAP: f32 = 2.0;

/// Whether a setting with this label and hint answers the (already lower-cased) query.
pub fn matches(query: &str, label: &str, hint: &str) -> bool {
    let q = query.trim().to_lowercase();
    q.is_empty() || label.to_lowercase().contains(&q) || hint.to_lowercase().contains(&q)
}

/// What a page draws with: the colours, the search words and the headings still waiting for
/// their first row.
pub struct Cx<'a> {
    look: &'a Look,
    query: String,
    pending: RefCell<Option<String>>,
    drawn: Cell<usize>,
}

impl Cx<'_> {
    /// The colours, for a page that draws something of its own.
    pub fn look(&self) -> &Look {
        self.look
    }

    /// How many rows are on screen so far.
    pub fn drawn(&self) -> usize {
        self.drawn.get()
    }

    /// A titled group of rows. The title is drawn only if one of its rows is.
    pub fn section(&self, ui: &mut Ui, title: &str, rows: impl FnOnce(&mut Ui)) {
        *self.pending.borrow_mut() = Some(title.to_owned());
        rows(ui);
        self.pending.borrow_mut().take();
    }

    /// Existing controls drawn as they are, for an app that has not moved its rows to
    /// [`Cx::row`] yet: shown when no search is running or `keywords` (every label and hint on
    /// the block, space separated) match it.
    pub fn block(&self, ui: &mut Ui, keywords: &str, content: impl FnOnce(&mut Ui)) {
        if self.query.is_empty() || keywords.to_lowercase().contains(&self.query) {
            self.drawn.set(self.drawn.get() + 1);
            content(ui);
        }
    }

    /// One setting: `label` and `hint` on the left, `control` on the right. Skipped, and
    /// `None` returned, when a search is running and neither text contains it.
    pub fn row<R>(
        &self,
        ui: &mut Ui,
        label: &str,
        hint: &str,
        control: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R> {
        if !matches(&self.query, label, hint) {
            return None;
        }
        let p = &self.look.palette;
        if let Some(title) = self.pending.borrow_mut().take() {
            ui.add_space(14.0);
            ui.label(
                RichText::new(title.to_uppercase())
                    .font(caption())
                    .color(color(p.text_tertiary)),
            );
            ui.add_space(4.0);
        }
        self.drawn.set(self.drawn.get() + 1);
        // The control goes first, from the right edge, so the text knows how much room is left and
        // wraps in it instead of running under the control.
        let row = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), ROW));
        let room = row.with_min_x((row.left() + MIN_TEXT).min(row.right()));
        let mut right = ui.new_child(
            UiBuilder::new()
                .id_salt((label, "control"))
                .max_rect(room)
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
        );
        let out = control(&mut right);
        let used = right.min_rect();
        let text_width = (used.left() - GAP - row.left()).max(1.0);
        let galley = |text: &str, font, ink| {
            ui.painter()
                .layout(text.to_owned(), font, color(ink), text_width)
        };
        let mut lines = galley(label, body(), p.text_primary).size().y;
        if !hint.is_empty() {
            lines += HINT_GAP + galley(hint, caption(), p.text_secondary).size().y;
        }
        let height = ROW.max(lines + 12.0).max(used.bottom() - row.top());
        let row = Rect::from_min_size(row.min, vec2(row.width(), height));
        let text = Rect::from_min_size(
            egui::pos2(row.left(), row.center().y - lines / 2.0),
            vec2(text_width, lines),
        );
        let mut left = ui.new_child(
            UiBuilder::new()
                .id_salt((label, "text"))
                .max_rect(text)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        left.spacing_mut().item_spacing.y = HINT_GAP;
        left.add(
            egui::Label::new(
                RichText::new(label)
                    .font(body())
                    .color(color(p.text_primary)),
            )
            .wrap(),
        );
        if !hint.is_empty() {
            left.add(
                egui::Label::new(
                    RichText::new(hint)
                        .font(caption())
                        .color(color(p.text_secondary)),
                )
                .wrap(),
            );
        }
        ui.advance_cursor_after_rect(row);
        ui.painter().hline(
            row.x_range(),
            row.bottom(),
            egui::Stroke::new(1.0, color(p.border_subtle)),
        );
        Some(out)
    }
}

fn nav_row(ui: &mut Ui, look: &Look, text: &str, selected: bool) -> egui::Response {
    let p = &look.palette;
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), NAV_ROW), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, selected, text));
    let fill = if selected {
        color(p.control_bg_hover)
    } else if resp.hovered() {
        color(p.control_bg_hover).gamma_multiply(0.5)
    } else {
        Color32::TRANSPARENT
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(layout::ROW_RADIUS as u8), fill);
    let ink = if selected || resp.hovered() {
        color(p.text_primary)
    } else {
        color(p.text_secondary)
    };
    ui.painter().text(
        rect.left_center() + vec2(10.0, 0.0),
        egui::Align2::LEFT_CENTER,
        text,
        body(),
        ink,
    );
    resp
}

/// Draw the Preferences: the sidebar on the left, the selected page (or, while searching, every
/// page's matching rows) on the right. `page` is called with the id of each page to draw.
pub fn show(
    ui: &mut Ui,
    look: &Look,
    pages: &[Page],
    state: &mut State,
    labels: &Labels,
    mut page: impl FnMut(&mut Ui, &Cx, &str),
) {
    let p = &look.palette;
    if !pages.iter().any(|x| x.id == state.page) {
        state.page = pages.first().map(|x| x.id.to_owned()).unwrap_or_default();
    }
    let height = ui.available_height().max(240.0);
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            vec2(SIDEBAR_WIDTH, height),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                let search = ui.add(
                    egui::TextEdit::singleline(&mut state.query)
                        .hint_text(labels.search)
                        .frame(field(look))
                        .desired_width(SIDEBAR_WIDTH),
                );
                // A screen reader names the field by its purpose, not only by the hint.
                search.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::accesskit::Role::TextInput, true, labels.search)
                });
                ui.add_space(8.0);
                let searching = !state.query.trim().is_empty();
                let mut group = "";
                for x in pages {
                    if x.group != group {
                        group = x.group;
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(group.to_uppercase())
                                .font(caption())
                                .color(color(p.text_tertiary)),
                        );
                        ui.add_space(2.0);
                    }
                    let selected = !searching && state.page == x.id;
                    if nav_row(ui, look, x.label, selected).clicked() {
                        state.page = x.id.to_owned();
                        state.query.clear();
                    }
                }
            },
        );
        ui.add_space(12.0);
        // The column takes the room it is given and no more, so the window keeps its size from
        // page to page. A page that is too wide scrolls instead of widening the window.
        let column = egui::Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), height));
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(column)
                .layout(egui::Layout::top_down(egui::Align::Min)),
            |ui| {
                let query = state.query.trim().to_lowercase();
                let cx = Cx {
                    look,
                    query: query.clone(),
                    pending: RefCell::new(None),
                    drawn: Cell::new(0),
                };
                egui::ScrollArea::both()
                    .id_salt("ndl_eng_preferences")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if query.is_empty() {
                            let title = pages
                                .iter()
                                .find(|x| x.id == state.page)
                                .map_or("", |x| x.label);
                            ui.label(
                                RichText::new(title)
                                    .font(panel_title())
                                    .color(color(p.text_primary)),
                            );
                            page(ui, &cx, &state.page);
                        } else {
                            for x in pages {
                                page(ui, &cx, x.id);
                            }
                            if cx.drawn() == 0 {
                                ui.add_space(24.0);
                                ui.label(
                                    RichText::new(labels.no_match)
                                        .font(body())
                                        .color(color(p.text_secondary)),
                                );
                            }
                        }
                    });
            },
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_looks_at_label_and_hint_without_case() {
        assert!(matches("", "Theme", ""));
        assert!(matches("THEME", "Interface theme", ""));
        assert!(matches("night", "Theme", "Follows the night schedule"));
        assert!(!matches("grid", "Theme", "Dark or light"));
    }

    fn run(state: &mut State) -> usize {
        let ctx = egui::Context::default();
        let look = Look::new(crate::Mode::Light.palette_with(crate::Accent::Torno));
        let pages = [
            Page::new("a", "Appearance", "Interface"),
            Page::new("b", "Units", "Drawing"),
        ];
        let mut drawn = 0;
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            show(
                ui,
                &look,
                &pages,
                state,
                &Labels::default(),
                |ui, cx, id| {
                    cx.section(ui, "Group", |ui| {
                        if id == "a" {
                            cx.row(ui, "Theme", "Dark or light", |ui| ui.label("Dark"));
                        } else {
                            cx.row(ui, "Length unit", "", |ui| ui.label("mm"));
                        }
                    });
                    drawn = cx.drawn();
                },
            );
        });
        out.textures_delta.clear();
        drawn
    }

    #[test]
    fn draws_a_page_and_searches_across_pages() {
        let mut state = State::default();
        assert_eq!(run(&mut state), 1);
        assert_eq!(state.page, "a");
        state.query = "unit".into();
        assert_eq!(run(&mut state), 1);
        state.query = "zzz".into();
        assert_eq!(run(&mut state), 0);
    }

    /// A page with a control wider than the column, or taller than the window, takes the same room
    /// as an empty one: the window must not change size when another page is picked.
    #[test]
    fn every_page_takes_the_same_room() {
        let look = Look::new(crate::Mode::Light.palette_with(crate::Accent::Forja));
        let pages = [
            Page::new("small", "Small", "Pages"),
            Page::new("wide", "Wide", "Pages"),
            Page::new("tall", "Tall", "Pages"),
        ];
        let size = |id: &str| {
            let ctx = egui::Context::default();
            let mut state = State {
                page: id.to_owned(),
                query: String::new(),
            };
            let mut size = egui::Vec2::ZERO;
            for _ in 0..3 {
                let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                    size = ui
                        .allocate_ui(vec2(820.0, 400.0), |ui| {
                            let labels = Labels::default();
                            show(ui, &look, &pages, &mut state, &labels, |ui, _, id| {
                                let content = match id {
                                    "wide" => vec2(900.0, 20.0),
                                    "tall" => vec2(20.0, 900.0),
                                    _ => vec2(20.0, 20.0),
                                };
                                ui.allocate_exact_size(content, Sense::hover());
                            });
                        })
                        .response
                        .rect
                        .size();
                });
                out.textures_delta.clear();
            }
            size
        };
        let small = size("small");
        assert_eq!(size("wide"), small);
        assert_eq!(size("tall"), small);
    }

    /// A wide control beside a long hint: the hint wraps in the room that is left, the row grows
    /// to hold it and the next row starts below.
    #[test]
    fn a_long_hint_never_runs_under_its_control() {
        let ctx = egui::Context::default();
        let look = Look::new(crate::Mode::Light.palette_with(crate::Accent::Circuito));
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.set_max_width(420.0);
            let cx = Cx {
                look: &look,
                query: String::new(),
                pending: RefCell::new(None),
                drawn: Cell::new(0),
            };
            let top = ui.cursor().top();
            let hint = "Scales the text and the controls of the whole window, menus included";
            cx.row(ui, "Interface size", hint, |ui| {
                ui.allocate_exact_size(vec2(250.0, 24.0), Sense::hover())
            });
            assert!(ui.cursor().top() - top > ROW, "the row did not grow");
            let short = ui.cursor().top();
            cx.row(ui, "Theme", "Dark or light", |ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(60.0, 24.0), Sense::hover());
                assert!((rect.center().y - (short + ROW / 2.0)).abs() < 1.0);
            });
            assert!(ui.cursor().top() - short >= ROW);
        });
        out.textures_delta.clear();
    }

    #[test]
    fn an_unknown_page_falls_back_to_the_first() {
        let mut state = State {
            page: "gone".into(),
            query: String::new(),
        };
        run(&mut state);
        assert_eq!(state.page, "a");
    }
}
