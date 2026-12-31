// SPDX-License-Identifier: MIT
//! Home, the same in every engineering app: an island with the ways in on the left and, on the
//! window's own ground, a greeting, the documents that can be started, the recent ones with their
//! pictures and the suite's files. The app owns the text, the pictures and what each choice does;
//! this module draws and reports the click.

use egui::{
    epaint::Shadow, pos2, vec2, Align2, Color32, FontId, Frame, Margin, Painter, Rect, Response,
    Role, ScrollArea, Sense, Stroke, StrokeKind, TextureId, Ui, WidgetInfo,
};

use super::{
    body, caption, family, fitted, is_dark, label, layout, whole_in, Look, BOLD, SEMIBOLD,
};
use crate::{for_egui::color, icons};

/// The navigation island's width.
pub const NAV_WIDTH: f32 = 232.0;
/// The widest the page's column gets.
pub const PAGE_WIDTH: f32 = 1240.0;
/// The space between two cards.
pub const CARD_GAP: f32 = 10.0;

const NAV_ROW: f32 = 32.0;
const APP_ROW: f32 = 30.0;
const NAV_PAD: f32 = 8.0;
const START_HEIGHT: f32 = 140.0;
const START_LEAST: f32 = 150.0;
const START_MOST: usize = 6;
const PICTURE_LEAST: f32 = 220.0;
const PICTURE_MOST: usize = 4;
/// A picture's height as a part of its width, and the least and most it gets.
const PICTURE_SHAPE: f32 = 0.6;
const PICTURE_HEIGHTS: (f32, f32) = (130.0, 190.0);
/// The part of a picture that can be cut to fill its place; one that would lose more is seen whole.
const MOST_CUT: f32 = 0.15;
const FOOT_HEIGHT: f32 = 54.0;
const FILE_ROW: f32 = 40.0;
const SWITCH_HEIGHT: f32 = 28.0;
const EDGE: f32 = 2.0;

/// One line of the navigation island.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Nav<'a> {
    /// A page or an action.
    Item {
        id: &'a str,
        label: &'a str,
        /// An NDL icon name, drawn as an outline; an unknown name draws none.
        icon: &'a str,
        /// How many there are, at the end of the row. Empty for none.
        count: &'a str,
    },
    /// The name of the rows under it, with a rule after it.
    Heading(&'a str),
    /// An app of the suite, with its icon.
    App {
        id: &'a str,
        name: &'a str,
        icon: Option<TextureId>,
    },
    Rule,
}

/// Draws Home in `ui`: the island with `nav` from its top and `foot` from its bottom, and `page`
/// in a column that scrolls beside it. The app fills the window's ground. `on_nav` gets each
/// row's id and response, for the app's automation. Returns the id of the row clicked.
pub fn show(
    ui: &mut Ui,
    look: &Look,
    nav: &[Nav],
    foot: &[Nav],
    selected: Option<&str>,
    mut on_nav: impl FnMut(&str, &Response),
    page: impl FnOnce(&mut Ui),
) -> Option<String> {
    let mut picked = None;
    let gap = layout::GAP;
    let whole = ui.available_rect_before_wrap();
    let rail = Rect::from_min_max(
        whole.min + vec2(gap, 0.0),
        pos2(whole.left() + gap + NAV_WIDTH, whole.bottom() - gap),
    );
    card(ui.painter(), rail, look, false);
    let inside = rail.shrink(NAV_PAD);
    let held: f32 = foot.iter().map(nav_height).sum();
    let below = Rect::from_min_max(pos2(inside.left(), inside.bottom() - held), inside.max);
    let above = Rect::from_min_max(inside.min, pos2(inside.right(), below.top()));
    let mut rows = |ui: &mut Ui, rows: &[Nav]| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for row in rows {
            if let Some((id, response)) = nav_row(ui, look, row, selected) {
                on_nav(id, &response);
                if response.clicked() {
                    picked = Some(id.to_owned());
                }
            }
        }
    };
    ui.scope_builder(egui::UiBuilder::new().max_rect(above), |ui| {
        ScrollArea::vertical()
            .id_salt("ndl_home_nav")
            .auto_shrink([false, false])
            .show(ui, |ui| rows(ui, nav));
    });
    ui.scope_builder(egui::UiBuilder::new().max_rect(below), |ui| rows(ui, foot));

    let beside = Rect::from_min_max(pos2(rail.right(), whole.top()), whole.max);
    ui.scope_builder(egui::UiBuilder::new().max_rect(beside), |ui| {
        ScrollArea::vertical()
            .id_salt("ndl_home_page")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                Frame::NONE
                    .inner_margin(Margin {
                        left: 24,
                        right: 24,
                        top: 14,
                        bottom: 24,
                    })
                    .show(ui, |ui| {
                        ui.set_max_width(ui.available_width().min(PAGE_WIDTH));
                        page(ui);
                    });
            });
    });
    ui.advance_cursor_after_rect(whole);
    picked
}

fn nav_height(row: &Nav) -> f32 {
    match row {
        Nav::Item { .. } => NAV_ROW,
        Nav::App { .. } => APP_ROW,
        Nav::Heading(_) => 34.0,
        Nav::Rule => 13.0,
    }
}

pub(super) fn nav_row<'a>(
    ui: &mut Ui,
    look: &Look,
    row: &Nav<'a>,
    selected: Option<&str>,
) -> Option<(&'a str, Response)> {
    let p = &look.palette;
    let size = vec2(ui.available_width(), nav_height(row));
    let (id, name) = match *row {
        Nav::Rule => {
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            let line = rect.shrink2(vec2(8.0, 0.0)).x_range();
            ui.painter().hline(
                line,
                rect.center().y,
                Stroke::new(1.0, color(p.border_subtle)),
            );
            return None;
        }
        Nav::Heading(text) => {
            let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
            response.widget_info(|| WidgetInfo::labeled(Role::Heading, true, text));
            let y = rect.bottom() - 12.0;
            let ink = color(p.text_secondary);
            let words = ui.painter().text(
                pos2(rect.left() + 10.0, y),
                Align2::LEFT_CENTER,
                text,
                FontId::new(super::size::CAPTION + 0.5, family(Some(SEMIBOLD))),
                ink,
            );
            let line = egui::Rangef::new(words.right() + 10.0, rect.right() - 8.0);
            if line.min < line.max {
                ui.painter()
                    .hline(line, y, Stroke::new(1.0, color(p.border_subtle)));
            }
            return None;
        }
        Nav::Item { id, label, .. } => (id, label),
        Nav::App { id, name, .. } => (id, name),
    };
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let on = selected == Some(id);
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::Button, enabled, on, name));
    let painter = ui.painter();
    if on {
        painter.rect_filled(rect, layout::ROW_RADIUS, color(p.accent_subtle));
        let edge = Rect::from_min_size(rect.min + vec2(0.0, 7.0), vec2(3.0, rect.height() - 14.0));
        painter.rect_filled(edge, 1.5, color(p.accent_default));
    } else if response.hovered() {
        painter.rect_filled(rect, layout::ROW_RADIUS, color(p.control_bg_hover));
    }
    let ink = color(p.text_primary);
    let y = rect.center().y;
    let (start, count) = match *row {
        Nav::App { icon, .. } => {
            if let Some(icon) = icon {
                let at = Rect::from_center_size(pos2(rect.left() + 19.0, y), vec2(19.0, 19.0));
                picture(painter, icon, at, WHOLE, 4.0);
            }
            (38.0, "")
        }
        Nav::Item { icon, count, .. } => {
            if let Some(glyph) = icons::get(icon) {
                let at = Rect::from_center_size(pos2(rect.left() + 19.0, y), vec2(16.0, 16.0));
                icons::paint(painter, at, glyph, icons::Style::regular(ink));
            }
            (38.0, count)
        }
        Nav::Heading(_) | Nav::Rule => (0.0, ""),
    };
    let mut end = rect.right() - 10.0;
    if !count.is_empty() {
        let ink = color(p.text_secondary);
        end = painter
            .text(pos2(end, y), Align2::RIGHT_CENTER, count, body(), ink)
            .left()
            - 8.0;
    }
    let font = if on {
        FontId::new(super::size::BODY + 0.5, family(Some(SEMIBOLD)))
    } else {
        FontId::new(super::size::BODY + 0.5, egui::FontFamily::Proportional)
    };
    let left = rect.left() + start;
    let words = fitted(ui, name, font, ink, (end - left).max(1.0), 1);
    ui.painter()
        .galley(pos2(left, y - words.size().y / 2.0), words, ink);
    Some((id, response))
}

/// The page's first lines: a greeting or the page's name, and what can be done here.
pub fn greeting(ui: &mut Ui, look: &Look, title: &str, line: &str) {
    let p = &look.palette;
    let words = |ui: &mut Ui, text: &str, font: FontId, ink| {
        ui.label(egui::RichText::new(text).font(font).color(color(ink)));
    };
    ui.spacing_mut().item_spacing.y = 2.0;
    words(
        ui,
        title,
        FontId::new(28.0, family(Some(BOLD))),
        p.text_primary,
    );
    if !line.is_empty() {
        let font = FontId::new(super::size::BODY + 0.5, egui::FontFamily::Proportional);
        words(ui, line, font, p.text_secondary);
    }
    ui.add_space(18.0);
}

/// A part of the page: its name, `trailing` at the row's end (a [`switch`]) and what it holds.
pub fn section<R>(
    ui: &mut Ui,
    look: &Look,
    title: &str,
    trailing: impl FnOnce(&mut Ui),
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    let width = ui.available_width();
    ui.allocate_ui_with_layout(
        vec2(width, SWITCH_HEIGHT),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_min_height(SWITCH_HEIGHT);
            let font = FontId::new(14.5, family(Some(SEMIBOLD)));
            ui.label(
                egui::RichText::new(title)
                    .font(font)
                    .color(color(look.palette.text_primary)),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), trailing);
        },
    );
    ui.add_space(8.0);
    let out = add(ui);
    ui.add_space(20.0);
    out
}

/// Two or three exclusive choices in words, joined: `(id, label)` each. Returns the one clicked.
pub fn switch<'a>(
    ui: &mut Ui,
    look: &Look,
    current: &str,
    choices: &[(&'a str, &str)],
    mut on_item: impl FnMut(&str, &Response),
) -> Option<&'a str> {
    let p = &look.palette;
    let font = label();
    let widths: Vec<f32> = choices
        .iter()
        .map(|(_, text)| {
            let words =
                ui.painter()
                    .layout_no_wrap((*text).to_owned(), font.clone(), Color32::PLACEHOLDER);
            words.size().x + 24.0
        })
        .collect();
    let (whole, _) =
        ui.allocate_exact_size(vec2(widths.iter().sum(), SWITCH_HEIGHT), Sense::hover());
    ui.painter()
        .rect_filled(whole, layout::ROW_RADIUS, color(p.surface_panel));
    let mut picked = None;
    let mut left = whole.left();
    for ((id, text), width) in choices.iter().zip(widths) {
        let rect = Rect::from_min_size(pos2(left, whole.top()), vec2(width, whole.height()));
        left += width;
        let response = ui.interact(
            rect,
            ui.make_persistent_id(("ndl_home_switch", *id)),
            Sense::click(),
        );
        let (on, enabled) = (*id == current, ui.is_enabled());
        response.widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, on, *text));
        let ink = color(if on { p.accent_text } else { p.text_secondary });
        if on || response.hovered() {
            let fill = if on {
                p.accent_subtle
            } else {
                p.control_bg_hover
            };
            ui.painter()
                .rect_filled(rect.shrink(2.0), layout::ROW_RADIUS - 2.0, color(fill));
        }
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            *text,
            font.clone(),
            ink,
        );
        on_item(id, &response);
        if response.clicked() && !on {
            picked = Some(*id);
        }
    }
    ui.painter().rect_stroke(
        whole,
        layout::ROW_RADIUS,
        Stroke::new(1.0, color(p.border_subtle)),
        StrokeKind::Inside,
    );
    picked
}

/// A document that can be started.
pub struct Start<'a> {
    /// Paints its drawing: a solid of the suite or a coloured tool.
    pub art: &'a dyn Fn(&Painter, Rect),
    pub name: &'a str,
    pub detail: &'a str,
}

/// The documents that can be started, in one row where they fit; the first, what most people come
/// for, wears the app's accent. Returns the index clicked.
pub fn starts(
    ui: &mut Ui,
    look: &Look,
    list: &[Start],
    mut on_item: impl FnMut(usize, &Response),
) -> Option<usize> {
    let p = &look.palette;
    let mut picked = None;
    let (columns, width) = columns(ui.available_width(), START_LEAST, START_MOST, list.len());
    for (row, starts) in list.chunks(columns).enumerate() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(CARD_GAP, CARD_GAP);
            for (column, start) in starts.iter().enumerate() {
                let index = row * columns + column;
                let (rect, response) =
                    ui.allocate_exact_size(vec2(width, START_HEIGHT), Sense::click());
                let enabled = ui.is_enabled();
                response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, start.name));
                card(ui.painter(), rect, look, response.hovered());
                if index == 0 {
                    top_edge(ui.painter(), rect, color(p.accent_default));
                }
                let art = Rect::from_center_size(
                    pos2(rect.center().x, rect.top() + 50.0),
                    vec2(44.0, 44.0),
                );
                (start.art)(ui.painter(), art);
                let room = rect.width() - 16.0;
                let (ink, quiet) = (color(p.text_primary), color(p.text_secondary));
                let name = fitted(ui, start.name, heading(), ink, room, 1);
                let detail = fitted(ui, start.detail, body(), quiet, room, 1);
                let centred = |galley: &egui::Galley, y: f32| {
                    pos2(rect.center().x - galley.size().x / 2.0, y)
                };
                let (name_at, detail_at) = (
                    centred(&name, rect.top() + 87.0),
                    centred(&detail, rect.top() + 107.0),
                );
                ui.painter().galley(name_at, name, ink);
                ui.painter().galley(detail_at, detail, quiet);
                on_item(index, &response);
                if response.clicked() {
                    picked = Some(index);
                }
            }
        });
        ui.add_space(CARD_GAP - ui.spacing().item_spacing.y);
    }
    picked
}

/// A document with a picture: a recent one or an example.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Document<'a> {
    pub name: &'a str,
    /// When and where, or what it shows.
    pub detail: &'a str,
    /// Its picture, filling its place unless that would cut much of it; `icon` (an NDL name) stands in for one that is not there.
    pub picture: Option<TextureId>,
    pub icon: &'a str,
    /// The icon of the app it belongs to.
    pub app: Option<TextureId>,
}

/// Documents as cards with their picture over the name. Returns the index clicked.
pub fn documents(
    ui: &mut Ui,
    look: &Look,
    list: &[Document],
    mut on_item: impl FnMut(usize, &Response),
) -> Option<usize> {
    let p = &look.palette;
    let mut picked = None;
    // Few documents keep the size of a full row: a lone one across the page would shout.
    let (columns, width) = columns(
        ui.available_width(),
        PICTURE_LEAST,
        PICTURE_MOST,
        PICTURE_MOST,
    );
    let height = (width * PICTURE_SHAPE)
        .clamp(PICTURE_HEIGHTS.0, PICTURE_HEIGHTS.1)
        .round();
    for (row, documents) in list.chunks(columns).enumerate() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(CARD_GAP, CARD_GAP);
            for (column, document) in documents.iter().enumerate() {
                let index = row * columns + column;
                let size = vec2(width, height + FOOT_HEIGHT);
                let (rect, response) = ui.allocate_exact_size(size, Sense::click());
                let enabled = ui.is_enabled();
                response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, document.name));
                card(ui.painter(), rect, look, response.hovered());
                let well = Rect::from_min_size(rect.min, vec2(rect.width(), height)).shrink(1.0);
                let radius = layout::ISLAND_RADIUS - 1.0;
                let corners = egui::CornerRadius {
                    nw: radius as u8,
                    ne: radius as u8,
                    sw: 0,
                    se: 0,
                };
                ui.painter()
                    .rect_filled(well, corners, color(p.surface_window));
                if let Some(texture) = document.picture {
                    let whole = whole_in(ui, texture, well);
                    if let Some(uv) = filling(whole.size(), well.size()) {
                        picture(ui.painter(), texture, well, uv, corners);
                    } else {
                        picture(ui.painter(), texture, whole, WHOLE, 0.0);
                    }
                } else if let Some(glyph) = icons::get(document.icon) {
                    let at = Rect::from_center_size(well.center(), vec2(28.0, 28.0));
                    let ink = color(p.text_tertiary);
                    icons::paint(ui.painter(), at, glyph, icons::Style::regular(ink));
                }
                ui.painter().hline(
                    rect.x_range().shrink(1.0),
                    well.bottom(),
                    Stroke::new(1.0, color(p.border_subtle)),
                );
                let foot = Rect::from_min_max(pos2(rect.left(), well.bottom()), rect.max);
                let mut left = foot.left() + 14.0;
                if let Some(icon) = document.app {
                    let at = Rect::from_center_size(
                        pos2(left + 10.0, foot.center().y),
                        vec2(20.0, 20.0),
                    );
                    picture(ui.painter(), icon, at, WHOLE, 4.0);
                    left += 30.0;
                }
                two_lines(ui, look, document.name, document.detail, left, foot);
                on_item(index, &response);
                if response.clicked() {
                    picked = Some(index);
                }
            }
        });
        ui.add_space(CARD_GAP - ui.spacing().item_spacing.y);
    }
    picked
}

/// A file in a list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct File<'a> {
    /// Its app's icon.
    pub app: Option<TextureId>,
    pub name: &'a str,
    /// Its folder, or where it is kept.
    pub place: &'a str,
    pub when: &'a str,
    /// What it is or how large it is, at the end of the row.
    pub note: &'a str,
}

/// Files as the rows of one island. Returns the index clicked.
pub fn files(
    ui: &mut Ui,
    look: &Look,
    list: &[File],
    mut on_item: impl FnMut(usize, &Response),
) -> Option<usize> {
    let p = &look.palette;
    if list.is_empty() {
        return None;
    }
    let size = vec2(ui.available_width(), FILE_ROW * list.len() as f32);
    let (whole, _) = ui.allocate_exact_size(size, Sense::hover());
    card(ui.painter(), whole, look, false);
    let mut picked = None;
    let narrow = whole.width() < 620.0;
    // Where each column starts, as a part of the row.
    let stops = if narrow { [1.0, 0.68] } else { [0.43, 0.70] };
    for (index, file) in list.iter().enumerate() {
        let top = whole.top() + index as f32 * FILE_ROW;
        let rect = Rect::from_min_size(pos2(whole.left(), top), vec2(whole.width(), FILE_ROW));
        let id = ui.make_persistent_id(("ndl_home_file", index, file.name));
        let response = ui.interact(rect, id, Sense::click());
        let enabled = ui.is_enabled();
        response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, file.name));
        if response.hovered() {
            ui.painter().rect_filled(
                rect.shrink(3.0),
                layout::ROW_RADIUS,
                color(p.control_bg_hover),
            );
        }
        if index > 0 {
            ui.painter().hline(
                rect.x_range().shrink(1.0),
                rect.top(),
                Stroke::new(1.0, color(p.border_subtle)),
            );
        }
        let y = rect.center().y;
        let mut left = rect.left() + 14.0;
        if let Some(icon) = file.app {
            let at = Rect::from_center_size(pos2(left + 10.0, y), vec2(19.0, 19.0));
            picture(ui.painter(), icon, at, WHOLE, 4.0);
            left += 32.0;
        }
        let [place, when] = stops.map(|part| rect.left() + rect.width() * part);
        let end = rect.right() - 14.0;
        let quiet = color(p.text_secondary);
        let line = |ui: &Ui, text: &str, font: FontId, ink: Color32, from: f32, to: f32| {
            let words = fitted(ui, text, font, ink, (to - from - 12.0).max(1.0), 1);
            ui.painter()
                .galley(pos2(from, y - words.size().y / 2.0), words, ink);
        };
        let name_end = if narrow { when } else { place };
        line(
            ui,
            file.name,
            label(),
            color(p.text_primary),
            left,
            name_end,
        );
        if !narrow {
            line(ui, file.place, body(), quiet, place, when);
        }
        let note = ui
            .painter()
            .text(pos2(end, y), Align2::RIGHT_CENTER, file.note, body(), quiet);
        line(ui, file.when, body(), quiet, when, note.left());
        on_item(index, &response);
        if response.clicked() {
            picked = Some(index);
        }
    }
    picked
}

/// The name of a card.
fn heading() -> FontId {
    FontId::new(super::size::PANEL_TITLE, family(Some(SEMIBOLD)))
}

/// `name` over `detail` in `foot`, from `left`.
fn two_lines(ui: &Ui, look: &Look, name: &str, detail: &str, left: f32, foot: Rect) {
    let p = &look.palette;
    let room = (foot.right() - 12.0 - left).max(1.0);
    let (ink, quiet) = (color(p.text_primary), color(p.text_secondary));
    let name = fitted(ui, name, heading(), ink, room, 1);
    let detail = fitted(ui, detail, caption(), quiet, room, 1);
    let height = name.size().y + 1.0 + detail.size().y;
    let top = foot.center().y - height / 2.0;
    let below = top + name.size().y + 1.0;
    ui.painter().galley(pos2(left, top), name, ink);
    ui.painter().galley(pos2(left, below), detail, quiet);
}

const WHOLE: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));

/// The part of a picture that fills `place`, if a picture `size` large when it is seen whole there
/// loses little by it.
fn filling(size: egui::Vec2, place: egui::Vec2) -> Option<Rect> {
    let part = size / place;
    let least = part.min_elem();
    (least >= 1.0 - MOST_CUT && least.is_finite())
        .then(|| Rect::from_center_size(WHOLE.center(), vec2(part.y, part.x).min(vec2(1.0, 1.0))))
}

fn picture(
    painter: &Painter,
    texture: TextureId,
    at: Rect,
    uv: Rect,
    radius: impl Into<egui::CornerRadius>,
) {
    let shape = egui::epaint::RectShape::filled(at, radius, Color32::WHITE);
    painter.add(shape.with_texture(texture, uv));
}

/// An island of the page: a hairline and a soft shadow, a little deeper under the pointer.
fn card(painter: &Painter, rect: Rect, look: &Look, hovered: bool) {
    let p = &look.palette;
    let strength = match (is_dark(look), hovered) {
        (true, false) => 60,
        (true, true) => 90,
        (false, false) => 14,
        (false, true) => 26,
    };
    let shadow = Shadow {
        offset: [0, 2],
        blur: if hovered { 14 } else { 8 },
        spread: 0,
        color: Color32::from_black_alpha(strength),
    };
    painter.add(shadow.as_shape(rect, layout::ISLAND_RADIUS));
    let edge = if hovered {
        p.accent_default
    } else {
        p.border_subtle
    };
    painter.rect(
        rect,
        layout::ISLAND_RADIUS,
        color(p.surface_panel),
        Stroke::new(1.0, color(edge)),
        StrokeKind::Inside,
    );
}

/// The accent along the top of `rect`, following its corners.
fn top_edge(painter: &Painter, rect: Rect, ink: Color32) {
    let band = Rect::from_min_size(rect.min, vec2(rect.width(), EDGE));
    painter
        .with_clip_rect(band.intersect(painter.clip_rect()))
        .rect_filled(rect, layout::ISLAND_RADIUS, ink);
}

/// How many cards of at least `least` go in a row `room` wide, up to `most`, and their width.
fn columns(room: f32, least: f32, most: usize, count: usize) -> (usize, f32) {
    let room = if room.is_finite() {
        room.max(1.0)
    } else {
        least
    };
    let fit = ((room + CARD_GAP) / (least + CARD_GAP)) as usize;
    let columns = fit.min(most).min(count).max(1);
    // No row of cards with one left over on the next.
    let columns = if count > columns && count % columns == 1 && columns > 2 {
        columns - 1
    } else {
        columns
    };
    let width = (room - CARD_GAP * (columns - 1) as f32) / columns as f32;
    (columns, width.floor().max(1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Accent, Mode};
    use std::cell::RefCell;

    #[test]
    fn a_row_of_cards_fills_the_page_and_leaves_none_alone() {
        assert_eq!(columns(1240.0, START_LEAST, START_MOST, 6).0, 6);
        assert_eq!(columns(700.0, START_LEAST, START_MOST, 6).0, 4);
        assert_eq!(
            columns(830.0, START_LEAST, START_MOST, 6).0,
            4,
            "five and one alone"
        );
        assert_eq!(columns(90.0, START_LEAST, START_MOST, 6), (1, 90.0));
        assert_eq!(columns(f32::NAN, START_LEAST, START_MOST, 0).0, 1);
        for room in [300.0, 555.0, 1012.5, 1240.0] {
            let (count, width) = columns(room, PICTURE_LEAST, PICTURE_MOST, PICTURE_MOST);
            assert!(width * count as f32 + CARD_GAP * (count - 1) as f32 <= room);
        }
    }

    #[test]
    fn a_picture_fills_its_place_only_when_little_of_it_is_cut() {
        let place = vec2(300.0, 180.0);
        // Seen whole it is 288 wide: 4 % of its height is cut to reach both sides.
        let uv = filling(vec2(288.0, 180.0), place).unwrap();
        assert!(
            (uv.height() - 0.96).abs() < 1e-4 && uv.width() == 1.0,
            "{uv:?}"
        );
        assert_eq!(filling(place, place), Some(WHOLE));
        assert_eq!(filling(vec2(120.0, 180.0), place), None, "a tall page");
        assert_eq!(filling(vec2(0.0, 180.0), place), None);
    }

    /// The whole of Home in a window of `size`: where each part was drawn, and what was clicked.
    fn home(size: egui::Vec2, click: Option<&str>) -> (Vec<(String, Rect)>, Vec<String>) {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::engineering::font_definitions());
        let look = Look::new(super::super::palette(Mode::Light, Accent::Torno));
        let clicked = RefCell::new(Vec::new());
        let mut places = Vec::new();
        for frame in 0..4 {
            let at =
                click.and_then(|id| places.iter().find(|(name, _): &&(String, Rect)| name == id));
            let mut events = Vec::new();
            if let (Some((_, rect)), 2..) = (at, frame) {
                let pos = rect.center();
                events.push(egui::Event::PointerMoved(pos));
                events.push(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: frame == 2,
                    modifiers: Default::default(),
                });
            }
            let drawn = RefCell::new(Vec::new());
            let note = |id: String, r: &Response| drawn.borrow_mut().push((id, r.rect));
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), size)),
                time: Some(f64::from(frame) * 0.1),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                let nav = [
                    Nav::Item {
                        id: "start",
                        label: "Start",
                        icon: "home",
                        count: "",
                    },
                    Nav::Item {
                        id: "saved",
                        label: "Saved",
                        icon: "folder",
                        count: "24",
                    },
                    Nav::Rule,
                    Nav::Heading("Engineering"),
                    Nav::App {
                        id: "forja",
                        name: "Forja",
                        icon: None,
                    },
                ];
                let foot = [Nav::Item {
                    id: "about",
                    label: "About",
                    icon: "info",
                    count: "",
                }];
                let on = show(
                    ui,
                    &look,
                    &nav,
                    &foot,
                    Some("start"),
                    |id, r| note(id.into(), r),
                    |ui| {
                        greeting(ui, &look, "Good morning", "Start or go on");
                        let art = |_: &Painter, _: Rect| {};
                        let start = |name| Start {
                            art: &art,
                            name,
                            detail: "A solid",
                        };
                        let list = ["Part", "Assembly", "Drawing"].map(start);
                        let switched = section(
                            ui,
                            &look,
                            "New",
                            |ui| {
                                let choices = [("mm", "Millimetres"), ("in", "Inches")];
                                if let Some(id) =
                                    switch(ui, &look, "mm", &choices, |id, r| note(id.into(), r))
                                {
                                    clicked.borrow_mut().push(id.to_owned());
                                }
                            },
                            |ui| starts(ui, &look, &list, |i, r| note(format!("new {i}"), r)),
                        );
                        clicked
                            .borrow_mut()
                            .extend(switched.map(|i| format!("new {i}")));
                        let long = Document {
                            name: "A long name ".repeat(9).leak(),
                            detail: "Today",
                            picture: None,
                            icon: "cube",
                            app: None,
                        };
                        let opened =
                            documents(ui, &look, &[long; 5], |i, r| note(format!("recent {i}"), r));
                        clicked
                            .borrow_mut()
                            .extend(opened.map(|i| format!("recent {i}")));
                        let file = File {
                            app: None,
                            name: "nozzle.vortia",
                            place: "~/Projects",
                            when: "Yesterday",
                            note: "Vortia",
                        };
                        let opened =
                            files(ui, &look, &[file; 2], |i, r| note(format!("file {i}"), r));
                        clicked
                            .borrow_mut()
                            .extend(opened.map(|i| format!("file {i}")));
                    },
                );
                clicked.borrow_mut().extend(on);
            });
            out.textures_delta.clear();
            places = drawn.into_inner();
        }
        (places, clicked.into_inner())
    }

    #[test]
    fn every_part_reports_its_click_and_stays_in_the_window() {
        let size = vec2(1440.0, 1200.0);
        for id in [
            "saved", "forja", "about", "in", "new 2", "recent 4", "file 1",
        ] {
            assert_eq!(home(size, Some(id)).1, [id]);
        }
        for size in [size, vec2(1000.0, 1200.0), vec2(700.0, 1200.0)] {
            for (id, rect) in home(size, None).0 {
                assert!(
                    rect.left() >= 0.0 && rect.right() <= size.x,
                    "{id} at {size:?}: {rect:?}"
                );
            }
        }
    }

    #[test]
    fn the_foot_stays_under_the_rows_in_a_low_window() {
        let (places, _) = home(vec2(1200.0, 220.0), None);
        let rect = |id: &str| {
            places
                .iter()
                .find(|(name, _)| name == id)
                .map(|(_, rect)| *rect)
        };
        let (about, start) = (rect("about").unwrap(), rect("start").unwrap());
        assert!(about.bottom() <= 220.0 - layout::GAP && start.bottom() <= about.top());
    }
}
