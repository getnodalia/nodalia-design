// SPDX-License-Identifier: MIT
//! Preferences for the engineering apps: a sidebar of grouped pages with a search that looks
//! through every setting, and a content column of sections and rows. One component, so Forja,
//! Torno, Vortia, Ábaco, Circuito and Nexo have the same Preferences.
//!
//! A section is a name and a card. Its rows are flat: the label and its hint on the left, the
//! control on the right, a hairline between one and the next. A control that needs a surface gets
//! the field fill.
//!
//! [`window`] is the whole window, the same in every app: the title and the search along the top,
//! the pages down the side, the settings and a line at the foot. [`show`] is only the pages and
//! the settings, for a place that has a title of its own.
//!
//! A setting that changes how something looks is picked from pictures ([`Cx::cards`],
//! [`Cx::tiles`]) with the drawings of [`pictures`] or the app's own; a few short words are a
//! [`Cx::choice`], on and off a [`Cx::switch`], and [`Cx::preview`] shows the result live.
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

mod cards;
pub mod pictures;
mod window;

pub use cards::{Card, Picture};
pub use window::{frame, window, Answer, Window};

use std::cell::{Cell, RefCell};

use egui::{pos2, vec2, Rect, RichText, Role, Sense, Stroke, Ui, UiBuilder, WidgetInfo};

use super::home::{nav_row, Nav};
use super::{body, caption, dialog_title, field, layout, panel_title, Look};
use crate::{for_egui::color, icons};

/// One page of the sidebar. `group` is the caption it sits under; pages with the same group are
/// listed together, in the order given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Page<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub group: &'a str,
    /// The NDL icon in front of the label; empty for none.
    pub icon: &'a str,
    /// One sentence under the title of the page; empty for none.
    pub about: &'a str,
}

impl<'a> Page<'a> {
    pub fn new(id: &'a str, label: &'a str, group: &'a str) -> Self {
        Page {
            id,
            label,
            group,
            icon: "",
            about: "",
        }
    }

    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = icon;
        self
    }

    pub fn about(mut self, about: &'a str) -> Self {
        self.about = about;
        self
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
/// Height of a setting row.
pub const ROW: f32 = 44.0;

/// The least width the label and its hint keep, however wide the control is.
const MIN_TEXT: f32 = 160.0;
/// Between the text and the control.
const GAP: f32 = 16.0;
/// Between the label and its hint.
const HINT_GAP: f32 = 2.0;
/// Between the side of a section's card and its rows.
const CARD_SIDE: f32 = 14.0;
const CARD_ROUND: f32 = 10.0;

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
    /// The card of the section being drawn: where its surface is painted and where it starts.
    card: Cell<Option<(egui::layers::ShapeIdx, f32)>>,
    /// Nothing is in the card yet, so what comes next has no hairline over it.
    first: Cell<bool>,
}

impl<'a> Cx<'a> {
    fn new(look: &'a Look, query: String) -> Self {
        Cx {
            look,
            query,
            pending: RefCell::new(None),
            drawn: Cell::new(0),
            card: Cell::new(None),
            first: Cell::new(true),
        }
    }

    /// The colours, for a page that draws something of its own.
    pub fn look(&self) -> &Look {
        self.look
    }

    /// How many rows are on screen so far.
    pub fn drawn(&self) -> usize {
        self.drawn.get()
    }

    /// A titled group of rows, in a card. Neither is drawn unless one of its rows is.
    pub fn section(&self, ui: &mut Ui, title: &str, rows: impl FnOnce(&mut Ui)) {
        *self.pending.borrow_mut() = Some(title.to_owned());
        let room = ui.available_rect_before_wrap();
        let mut inside = ui.new_child(
            UiBuilder::new()
                .id_salt((title, "section"))
                .max_rect(room.shrink2(vec2(CARD_SIDE, 0.0)))
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        rows(&mut inside);
        self.pending.borrow_mut().take();
        // What is wider than the card widens it; a fraction of a point is only rounding.
        let mut used = inside.min_rect();
        if used.right() <= room.right() - CARD_SIDE + 1.0 {
            used.set_right(room.right() - CARD_SIDE);
        }
        if let Some((surface, top)) = self.card.take() {
            let p = &self.look.palette;
            let card = Rect::from_min_max(
                pos2(room.left(), top),
                pos2(used.right() + CARD_SIDE, used.bottom()),
            );
            ui.painter().set(
                surface,
                egui::epaint::RectShape::new(
                    card,
                    CARD_ROUND,
                    color(p.surface_raised),
                    Stroke::new(1.0, color(p.border_subtle)),
                    egui::StrokeKind::Inside,
                ),
            );
        }
        if used.height() > 0.0 {
            ui.advance_cursor_after_rect(Rect::from_min_max(
                room.min,
                pos2(used.right() + CARD_SIDE, used.bottom()),
            ));
        }
    }

    /// Existing controls drawn as they are, for an app that has not moved its rows to
    /// [`Cx::row`] yet: shown when no search is running or `keywords` (every label and hint on
    /// the block, space separated) match it.
    pub fn block(&self, ui: &mut Ui, keywords: &str, content: impl FnOnce(&mut Ui)) {
        if self.query.is_empty() || keywords.to_lowercase().contains(&self.query) {
            self.heading(ui);
            self.drawn.set(self.drawn.get() + 1);
            ui.add_space(10.0);
            content(ui);
            ui.add_space(10.0);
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
        Some(self.row_always(ui, label, hint, control))
    }

    /// What goes over a row: the title of the section and the top of its card before the first
    /// one on screen, a hairline before the others.
    fn heading(&self, ui: &mut Ui) {
        let p = &self.look.palette;
        if let Some(title) = self.pending.borrow_mut().take() {
            ui.add_space(18.0);
            let ink = color(p.text_primary);
            let words = ui
                .painter()
                .layout_no_wrap(title.clone(), panel_title(), ink);
            let (rect, response) =
                ui.allocate_exact_size(vec2(ui.available_width(), words.size().y), Sense::hover());
            response.widget_info(|| WidgetInfo::labeled(Role::Heading, true, &title));
            let at = pos2(rect.left() - CARD_SIDE + 2.0, rect.top());
            ui.painter().galley(at, words, ink);
            ui.add_space(5.0);
            let surface = ui.painter().add(egui::Shape::Noop);
            self.card.set(Some((surface, ui.cursor().top())));
            self.first.set(true);
        }
        if !self.first.replace(false) {
            let y = ui.cursor().top() - ui.spacing().item_spacing.y / 2.0;
            let line = Stroke::new(1.0, color(p.border_subtle));
            let across = ui.max_rect().x_range();
            let across = if self.card.get().is_some() {
                egui::Rangef::new(across.min - CARD_SIDE + 1.0, across.max + CARD_SIDE - 1.0)
            } else {
                across
            };
            ui.painter().hline(across, y, line);
        }
    }

    /// [`Cx::row`] once the search has been answered.
    fn row_always<R>(
        &self,
        ui: &mut Ui,
        label: &str,
        hint: &str,
        control: impl FnOnce(&mut Ui) -> R,
    ) -> R {
        let p = &self.look.palette;
        self.heading(ui);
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
        out
    }
}

/// The pages down the side, each group under its name.
fn sidebar(ui: &mut Ui, look: &Look, pages: &[Page], state: &mut State) {
    ui.spacing_mut().item_spacing.y = 2.0;
    let searching = !state.query.trim().is_empty();
    // One group needs no name: the title of the window says what the pages are.
    let named = pages.windows(2).any(|w| w[0].group != w[1].group);
    let mut group = "";
    for x in pages {
        if named && x.group != group {
            group = x.group;
            nav_row(ui, look, &Nav::Heading(group), None);
        }
        let row = Nav::Item {
            id: x.id,
            label: x.label,
            icon: x.icon,
            count: "",
        };
        let selected = (!searching).then_some(state.page.as_str());
        if nav_row(ui, look, &row, selected).is_some_and(|(_, r)| r.clicked()) {
            state.page = x.id.to_owned();
            state.query.clear();
        }
    }
}

/// The search field, `width` wide.
fn search(ui: &mut Ui, look: &Look, state: &mut State, labels: &Labels, width: f32) {
    let mut around = field(look);
    around.inner_margin.left = 30;
    let field = ui.add(
        egui::TextEdit::singleline(&mut state.query)
            .hint_text(labels.search)
            .frame(around)
            .vertical_align(egui::Align::Center)
            .desired_width(width),
    );
    if let Some(glass) = icons::get("search") {
        let at =
            Rect::from_center_size(field.rect.left_center() + vec2(16.0, 0.0), vec2(14.0, 14.0));
        let ink = color(look.palette.text_secondary);
        super::paint_system(ui.painter(), at, look, glass, ink);
    }
    // A screen reader names the field by its purpose, not only by the hint.
    field.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, labels.search));
}

/// The selected page or, while searching, every page's rows that answer, in the room `ui` has.
/// `title` is for a place where the page's name is nowhere else.
fn column(
    ui: &mut Ui,
    look: &Look,
    pages: &[Page],
    state: &State,
    labels: &Labels,
    title: bool,
    mut page: impl FnMut(&mut Ui, &Cx, &str),
) {
    let p = &look.palette;
    // The app's own drop-downs, buttons and numbers get the shape of the field beside them.
    let widgets = &mut ui.visuals_mut().widgets;
    for w in [
        &mut widgets.noninteractive,
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
        &mut widgets.open,
    ] {
        w.corner_radius = egui::CornerRadius::same(layout::ROW_RADIUS as u8);
    }
    ui.spacing_mut().button_padding.y = ui.spacing().button_padding.y.max(5.0);
    let cx = Cx::new(look, state.query.trim().to_lowercase());
    let line = |ui: &mut Ui, text: &str, font, ink| {
        ui.add(egui::Label::new(RichText::new(text).font(font).color(color(ink))).wrap());
    };
    if !cx.query.is_empty() {
        for x in pages {
            page(ui, &cx, x.id);
        }
        if cx.drawn() == 0 {
            ui.add_space(24.0);
            line(ui, labels.no_match, body(), p.text_secondary);
        }
        return;
    }
    if let Some(x) = pages.iter().find(|x| x.id == state.page) {
        if title {
            line(ui, x.label, dialog_title(), p.text_primary);
        }
        if !x.about.is_empty() {
            line(ui, x.about, body(), p.text_secondary);
        }
    }
    page(ui, &cx, &state.page);
}

/// Selects the first page when the one in `state` is not there.
fn settle(pages: &[Page], state: &mut State) {
    if !pages.iter().any(|x| x.id == state.page) {
        state.page = pages.first().map(|x| x.id.to_owned()).unwrap_or_default();
    }
}

/// The scroll area of the settings. Each page keeps its own place, so a page never opens half way
/// down.
fn scroll(state: &State) -> egui::ScrollArea {
    let searching = !state.query.trim().is_empty();
    let place = if searching { "" } else { state.page.as_str() };
    egui::ScrollArea::both()
        .id_salt(("ndl_eng_preferences", place))
        .auto_shrink([false, false])
}

/// Draw the Preferences: the sidebar on the left, the selected page (or, while searching, every
/// page's matching rows) on the right. `page` is called with the id of each page to draw.
pub fn show(
    ui: &mut Ui,
    look: &Look,
    pages: &[Page],
    state: &mut State,
    labels: &Labels,
    page: impl FnMut(&mut Ui, &Cx, &str),
) {
    settle(pages, state);
    let height = ui.available_height().max(240.0);
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            vec2(SIDEBAR_WIDTH, height),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                search(ui, look, state, labels, SIDEBAR_WIDTH);
                ui.add_space(8.0);
                sidebar(ui, look, pages, state);
            },
        );
        ui.add_space(12.0);
        // The column takes the room it is given and no more, so the window keeps its size from
        // page to page. A page that is too wide scrolls instead of widening the window.
        let room = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), height));
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(room)
                .layout(egui::Layout::top_down(egui::Align::Min)),
            |ui| {
                scroll(state).show(ui, |ui| column(ui, look, pages, state, labels, true, page));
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
            let cx = Cx::new(&look, String::new());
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
