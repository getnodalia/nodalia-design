// SPDX-License-Identifier: MIT
//! The illustrated controls of Preferences: picture cards to pick one of several looks, tiles to
//! turn things on and off, a segmented choice for short words, a switch, and a live preview.
//!
//! A card is a filled surface with a drawing, never an outlined box: the selected one carries the
//! accent fill, a ring and a tick, so the choice reads without colour too.

use egui::{
    pos2, vec2, Color32, CornerRadius, CursorIcon, Painter, Rect, Response, RichText, Role, Sense,
    Stroke, StrokeKind, Ui, WidgetInfo,
};

use super::{pictures::Sheet, Cx, GAP, HINT_GAP, MIN_TEXT};
use crate::engineering::{body, caption, field, label as medium, layout, Look};
use crate::for_egui::color;

/// The least and the greatest width of a card.
const CARD_MIN: f32 = 118.0;
const CARD_MAX: f32 = 168.0;
const CARD_GAP: f32 = 10.0;
const CARD_PAD: f32 = 6.0;
const CARD_RADIUS: f32 = 10.0;
/// Height of a segment of [`Cx::choice`].
const SEGMENT: f32 = 26.0;

/// What a card draws in its picture.
pub type Picture<'a> = &'a dyn Fn(&Sheet);

/// One picture to choose. `note` is an optional short line under the label.
#[derive(Clone, Copy)]
pub struct Card<'a> {
    pub label: &'a str,
    pub note: &'a str,
    pub picture: Picture<'a>,
}

impl<'a> Card<'a> {
    pub fn new(label: &'a str, picture: Picture<'a>) -> Self {
        Card {
            label,
            note: "",
            picture,
        }
    }

    pub fn note(mut self, note: &'a str) -> Self {
        self.note = note;
        self
    }
}

/// How many cards go in a row of `width` points, and how wide each is. The last row is never
/// left with one lonely card when the cards can be shared out evenly.
fn grid(width: f32, count: usize) -> (usize, f32) {
    let count = count.max(1);
    let fit = ((width + CARD_GAP) / (CARD_MIN + CARD_GAP))
        .floor()
        .max(1.0) as usize;
    let rows = count.div_ceil(fit);
    let columns = count.div_ceil(rows);
    let card = (width - CARD_GAP * (columns - 1) as f32) / columns as f32;
    (columns, card.clamp(40.0, CARD_MAX).floor())
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// One of several: a tick when chosen.
    Radio,
    /// On or off by itself: a check box in the corner.
    Tile,
}

fn tick(p: &Painter, r: Rect, ink: Color32) {
    let at = |x: f32, y: f32| r.min + vec2(r.width() * x, r.height() * y);
    p.add(egui::Shape::line(
        vec![at(0.24, 0.53), at(0.43, 0.71), at(0.77, 0.32)],
        Stroke::new((r.width() * 0.13).max(1.2), ink),
    ));
}

fn focus_ring(p: &Painter, rect: Rect, radius: f32, look: &Look) {
    p.rect_stroke(
        rect.expand(2.0),
        radius + 2.0,
        Stroke::new(2.0, color(look.palette.border_focus)),
        StrokeKind::Outside,
    );
}

struct Texts {
    label: std::sync::Arc<egui::Galley>,
    note: Option<std::sync::Arc<egui::Galley>>,
}

impl Texts {
    fn height(&self) -> f32 {
        self.label.size().y + self.note.as_ref().map_or(0.0, |n| n.size().y + 1.0)
    }
}

fn paint_card(
    ui: &mut Ui,
    look: &Look,
    rect: Rect,
    card: &Card,
    texts: Texts,
    on: bool,
    kind: Kind,
) -> Response {
    let p = &look.palette;
    let enabled = ui.is_enabled();
    let resp = ui
        .interact(
            rect,
            ui.scope_id().with((card.label, "card")),
            Sense::click(),
        )
        .on_hover_cursor(CursorIcon::PointingHand);
    let role = match kind {
        Kind::Radio => Role::RadioButton,
        Kind::Tile => Role::CheckBox,
    };
    resp.widget_info(|| WidgetInfo::selected(role, enabled, on, card.label));
    let painter = ui.painter();
    let rest = field(look).fill;
    let fill = if on {
        color(p.accent_subtle)
    } else if resp.hovered() {
        rest.lerp_to_gamma(color(p.text_primary), 0.07)
    } else {
        rest
    };
    painter.rect_filled(rect, CARD_RADIUS, fill);
    let art = Rect::from_min_size(
        rect.min + vec2(CARD_PAD, CARD_PAD),
        vec2(
            rect.width() - 2.0 * CARD_PAD,
            Sheet::height_for(rect.width() - 2.0 * CARD_PAD),
        ),
    );
    painter.rect_filled(art, CARD_RADIUS - 4.0, color(p.surface_panel));
    (card.picture)(&Sheet::new(painter, art, look));
    if on {
        painter.rect_stroke(
            rect,
            CARD_RADIUS,
            Stroke::new(2.0, color(p.accent_default)),
            StrokeKind::Inside,
        );
    }
    let ink = color(if on { p.accent_text } else { p.text_primary });
    let mut y = art.bottom() + 6.0;
    let mut put = |g: std::sync::Arc<egui::Galley>, ink| {
        let at = pos2(rect.center().x - g.size().x / 2.0, y);
        y += g.size().y + 1.0;
        painter.galley(at, g, ink);
    };
    put(texts.label, ink);
    if let Some(note) = texts.note {
        put(note, color(p.text_secondary));
    }
    let badge = Rect::from_min_size(pos2(art.right() - 20.0, art.top() + 4.0), vec2(16.0, 16.0));
    match (kind, on) {
        (Kind::Radio, true) => {
            painter.circle_filled(badge.center(), 8.0, color(p.accent_default));
            tick(painter, badge, color(p.text_on_accent));
        }
        (Kind::Tile, true) => {
            painter.rect_filled(badge, 4.0, color(p.accent_default));
            tick(painter, badge, color(p.text_on_accent));
        }
        // The empty box needs its edge to read as a box: it is the one line here.
        (Kind::Tile, false) => {
            painter.rect(
                badge,
                4.0,
                color(p.surface_panel),
                Stroke::new(1.5, color(p.border_strong)),
                StrokeKind::Inside,
            );
        }
        (Kind::Radio, false) => {}
    }
    if resp.has_focus() {
        focus_ring(painter, rect, CARD_RADIUS, look);
    }
    resp
}

impl Cx<'_> {
    /// Whether a setting made of these words is on screen: no search running, or one of them
    /// contains it.
    fn shows<'s>(&self, words: impl IntoIterator<Item = &'s str>) -> bool {
        self.query.is_empty()
            || words
                .into_iter()
                .any(|w| w.to_lowercase().contains(&self.query))
    }

    /// The label and hint of a setting whose control takes the full width under them.
    fn stacked<R>(
        &self,
        ui: &mut Ui,
        label: &str,
        hint: &str,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> R {
        let p = &self.look.palette;
        self.heading(ui);
        self.drawn.set(self.drawn.get() + 1);
        ui.add_space(10.0);
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = HINT_GAP;
            for (text, font, ink) in [
                (label, body(), p.text_primary),
                (hint, caption(), p.text_secondary),
            ] {
                if !text.is_empty() {
                    ui.add(
                        egui::Label::new(RichText::new(text).font(font).color(color(ink))).wrap(),
                    );
                }
            }
        });
        if !label.is_empty() || !hint.is_empty() {
            ui.add_space(6.0);
        }
        let out = ui.push_id((label, "stacked"), content).inner;
        ui.add_space(12.0);
        let y = ui.cursor().top();
        ui.painter().hline(
            ui.max_rect().x_range(),
            y,
            Stroke::new(1.0, color(p.border_subtle)),
        );
        out
    }

    fn deck(
        &self,
        ui: &mut Ui,
        cards: &[Card],
        kind: Kind,
        on: impl Fn(usize) -> bool,
    ) -> Option<usize> {
        let (columns, width) = grid(ui.available_width(), cards.len());
        let art = Sheet::height_for(width - 2.0 * CARD_PAD);
        let mut clicked = None;
        for (r, row) in cards.chunks(columns).enumerate() {
            if r > 0 {
                ui.add_space(CARD_GAP);
            }
            let layout = |text: &str, font, wrap| {
                ui.painter()
                    .layout(text.to_owned(), font, Color32::PLACEHOLDER, wrap)
            };
            let texts: Vec<Texts> = row
                .iter()
                .map(|c| Texts {
                    label: layout(c.label, medium(), width - 2.0 * CARD_PAD),
                    note: (!c.note.is_empty())
                        .then(|| layout(c.note, caption(), width - 2.0 * CARD_PAD)),
                })
                .collect();
            // Every card of a row is as tall as the one with most text.
            let text = texts.iter().map(Texts::height).fold(0.0, f32::max);
            let size = vec2(width, CARD_PAD + art + 6.0 + text + 7.0);
            let total = (width + CARD_GAP) * row.len() as f32 - CARD_GAP;
            let (area, _) = ui.allocate_exact_size(vec2(total, size.y), Sense::hover());
            for (i, (card, texts)) in row.iter().zip(texts).enumerate() {
                let min = area.min + vec2((width + CARD_GAP) * i as f32, 0.0);
                let rect = Rect::from_min_size(min, size);
                let index = r * columns + i;
                if paint_card(ui, self.look, rect, card, texts, on(index), kind).clicked() {
                    clicked = Some(index);
                }
            }
        }
        clicked
    }

    /// One setting picked from pictures. Returns the card that was clicked, if it is not the
    /// `selected` one already. A search finds it by its label, its hint or any card's label.
    pub fn cards(
        &self,
        ui: &mut Ui,
        label: &str,
        hint: &str,
        cards: &[Card],
        selected: usize,
    ) -> Option<usize> {
        if !self.shows(
            [label, hint]
                .into_iter()
                .chain(cards.iter().map(|c| c.label)),
        ) {
            return None;
        }
        self.stacked(ui, label, hint, |ui| {
            self.deck(ui, cards, Kind::Radio, |i| i == selected)
        })
        .filter(|i| *i != selected)
    }

    /// Several things that are each on or off, as pictures. Returns the one to toggle.
    pub fn tiles(
        &self,
        ui: &mut Ui,
        label: &str,
        hint: &str,
        tiles: &[(Card, bool)],
    ) -> Option<usize> {
        let words = tiles.iter().map(|(c, _)| c.label);
        if !self.shows([label, hint].into_iter().chain(words)) {
            return None;
        }
        let cards: Vec<Card> = tiles.iter().map(|(c, _)| *c).collect();
        self.stacked(ui, label, hint, |ui| {
            self.deck(ui, &cards, Kind::Tile, |i| {
                tiles.get(i).is_some_and(|t| t.1)
            })
        })
    }

    /// One setting picked from a few short words, as one capsule with a segment for each. It goes
    /// beside the label when it fits there and under it when not. Returns the new choice.
    pub fn choice(
        &self,
        ui: &mut Ui,
        label: &str,
        hint: &str,
        options: &[&str],
        selected: usize,
    ) -> Option<usize> {
        if !self.shows([label, hint].into_iter().chain(options.iter().copied())) {
            return None;
        }
        let texts: Vec<_> = options
            .iter()
            .map(|o| {
                ui.painter()
                    .layout_no_wrap((*o).to_owned(), medium(), Color32::PLACEHOLDER)
            })
            .collect();
        let width = texts.iter().map(|g| g.size().x + 22.0).sum::<f32>() + 4.0;
        let mut out = None;
        let mut draw = |ui: &mut Ui| {
            out = segments(ui, self.look, label, options, &texts, width, selected);
        };
        if width + MIN_TEXT + GAP <= ui.available_width() {
            // The words were already matched: the row must not filter again by label and hint.
            self.row_always(ui, label, hint, draw);
        } else {
            self.stacked(ui, label, hint, |ui| draw(ui));
        }
        out.filter(|i| *i != selected)
    }

    /// An on/off setting. The whole row answers, not only the switch. True when it changed.
    pub fn switch(&self, ui: &mut Ui, label: &str, hint: &str, on: &mut bool) -> bool {
        let look = self.look;
        let shown = *on;
        let resp = self.row(ui, label, hint, |ui| {
            let (rect, resp) = ui.allocate_exact_size(vec2(36.0, 20.0), Sense::click());
            let enabled = ui.is_enabled();
            resp.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, shown, label));
            let p = &look.palette;
            let t = ui.ctx().animate_bool_responsive(resp.id, shown);
            let off = color(p.control_track).lerp_to_gamma(
                color(p.text_primary),
                if resp.hovered() { 0.12 } else { 0.0 },
            );
            let painter = ui.painter();
            painter.rect_filled(rect, 10.0, off.lerp_to_gamma(color(p.accent_default), t));
            let x = egui::lerp(rect.left() + 10.0..=rect.right() - 10.0, t);
            painter.circle_filled(pos2(x, rect.center().y), 7.5, Color32::WHITE);
            if resp.has_focus() {
                focus_ring(painter, rect, 10.0, look);
            }
            resp.on_hover_cursor(CursorIcon::PointingHand)
        });
        let changed = resp.is_some_and(|r| r.clicked());
        if changed {
            *on = !*on;
        }
        changed
    }

    /// What the settings of the page do, drawn live: `paint` gets a plate as wide as the column.
    /// It is shown with its page and never while searching.
    pub fn preview(&self, ui: &mut Ui, height: f32, paint: impl FnOnce(&Painter, Rect)) {
        if !self.query.is_empty() {
            return;
        }
        ui.add_space(8.0);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        ui.painter()
            .rect_filled(rect, CARD_RADIUS, field(self.look).fill);
        let inner = rect.shrink(CARD_PAD);
        paint(
            &ui.painter().with_clip_rect(inner.intersect(ui.clip_rect())),
            inner,
        );
        ui.add_space(4.0);
    }
}

fn segments(
    ui: &mut Ui,
    look: &Look,
    label: &str,
    options: &[&str],
    texts: &[std::sync::Arc<egui::Galley>],
    width: f32,
    selected: usize,
) -> Option<usize> {
    let p = &look.palette;
    // Too long even for a line of its own: the segments share the room and the words are cut.
    let width = width.min(ui.available_width());
    let natural = texts
        .iter()
        .map(|g| g.size().x + 22.0)
        .sum::<f32>()
        .max(1.0);
    let k = (width - 4.0) / natural;
    let (area, _) = ui.allocate_exact_size(vec2(width, SEGMENT + 4.0), Sense::hover());
    let radius = CornerRadius::same(layout::ROW_RADIUS as u8);
    ui.painter().rect_filled(area, radius, field(look).fill);
    let mut x = area.left() + 2.0;
    let mut clicked = None;
    for (i, (name, text)) in options.iter().zip(texts).enumerate() {
        let w = (text.size().x + 22.0) * k;
        let rect = Rect::from_min_size(pos2(x, area.top() + 2.0), vec2(w, SEGMENT));
        x += w;
        let resp = ui
            .interact(
                rect,
                ui.scope_id().with((label, i, "segment")),
                Sense::click(),
            )
            .on_hover_cursor(CursorIcon::PointingHand);
        let on = i == selected;
        let enabled = ui.is_enabled();
        resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, on, *name));
        let painter = ui.painter();
        if on {
            painter.rect_filled(rect, radius, color(p.accent_default));
        } else if resp.hovered() {
            painter.rect_filled(rect, radius, color(p.text_primary).gamma_multiply(0.07));
        }
        let ink = color(if on {
            p.text_on_accent
        } else if resp.hovered() {
            p.text_primary
        } else {
            p.text_secondary
        });
        let at = pos2(
            (rect.center().x - text.size().x / 2.0).max(rect.left() + 4.0),
            rect.center().y - text.size().y / 2.0,
        );
        painter
            .with_clip_rect(rect.intersect(ui.clip_rect()))
            .galley(at, text.clone(), ink);
        if resp.has_focus() {
            focus_ring(painter, rect, f32::from(radius.nw), look);
        }
        if resp.clicked() {
            clicked = Some(i);
        }
    }
    clicked
}

#[cfg(test)]
mod tests {
    use super::super::{show, Labels, Page, State};
    use super::*;

    #[test]
    fn cards_share_the_rows_out_evenly() {
        assert_eq!(grid(520.0, 3).0, 3);
        // Four fit; five go three and two, not four and one.
        assert_eq!(grid(520.0, 5).0, 3);
        assert_eq!(grid(520.0, 8).0, 4);
        // A narrow column still shows one card.
        assert_eq!(grid(60.0, 3).0, 1);
        for n in 1..12 {
            let (columns, w) = grid(520.0, n);
            assert!((w + CARD_GAP) * columns as f32 - CARD_GAP <= 520.0);
        }
    }

    struct Seen {
        drawn: usize,
        cards: Option<usize>,
        tiles: Option<usize>,
        choice: Option<usize>,
        on: bool,
    }

    /// Draws a page with every control and clicks at `click` (found by its accessible name).
    fn run(query: &str, click: Option<&str>) -> Seen {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        crate::engineering::install_fonts(&ctx);
        let look = Look::new(crate::Mode::Light.palette_with(crate::Accent::Circuito));
        let mut state = State {
            page: String::new(),
            query: query.to_owned(),
        };
        let mut seen = Seen {
            drawn: 0,
            cards: None,
            tiles: None,
            choice: None,
            on: false,
        };
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 900.0));
        let mut events = Vec::new();
        for frame in 0..5 {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                events: std::mem::take(&mut events),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                let pages = [Page::new("a", "Sheet", "Drawing")
                    .icon("grid")
                    .about("About it")];
                let labels = Labels::default();
                show(ui, &look, &pages, &mut state, &labels, |ui, cx, _| {
                    let blank = |_: &Sheet| {};
                    cx.section(ui, "Grid", |ui| {
                        let cards = [Card::new("Dots", &blank), Card::new("Lines", &blank)];
                        if let Some(i) = cx.cards(ui, "Grid style", "", &cards, 0) {
                            seen.cards = Some(i);
                        }
                        let tiles = [(Card::new("Names", &blank), true)];
                        if let Some(i) = cx.tiles(ui, "Show", "", &tiles) {
                            seen.tiles = Some(i);
                        }
                        if let Some(i) = cx.choice(ui, "Spacing", "", &["Fine", "Coarse"], 0) {
                            seen.choice = Some(i);
                        }
                        cx.switch(ui, "Snap", "To the grid", &mut seen.on);
                    });
                    seen.drawn = cx.drawn();
                });
            });
            out.textures_delta.clear();
            if frame == 1 {
                let Some(name) = click else { break };
                let update = out.platform_output.accesskit_update.take().unwrap();
                let node = update
                    .nodes
                    .iter()
                    .find(|(_, n)| n.label() == Some(name))
                    .unwrap_or_else(|| panic!("no node named {name}"));
                let b = node.1.bounds().unwrap();
                let at = pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32);
                let button = |pressed| egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                };
                events = vec![egui::Event::PointerMoved(at), button(true), button(false)];
            }
        }
        seen
    }

    #[test]
    fn a_click_answers_with_the_new_choice() {
        assert_eq!(run("", Some("Lines")).cards, Some(1));
        assert_eq!(run("", Some("Names")).tiles, Some(0));
        assert_eq!(run("", Some("Coarse")).choice, Some(1));
        assert!(run("", Some("Snap")).on);
    }

    #[test]
    fn clicking_the_current_choice_changes_nothing() {
        assert_eq!(run("", Some("Dots")).cards, None);
        assert_eq!(run("", Some("Fine")).choice, None);
    }

    #[test]
    fn a_search_finds_a_setting_by_the_words_on_its_cards() {
        assert_eq!(run("", None).drawn, 4);
        assert_eq!(run("lines", None).drawn, 1);
        assert_eq!(run("names", None).drawn, 1);
        assert_eq!(run("coarse", None).drawn, 1);
        assert_eq!(run("nothing", None).drawn, 0);
    }
}
