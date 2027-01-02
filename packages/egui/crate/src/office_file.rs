//! The pieces the pages of the office apps' File view are built from, beside Home and
//! Preferences: Info, Save, Save As, Print and Export. Letra, Celdas and Lámina draw those pages
//! with these, so a button, a choice or a print preview is the same thing in the three.
//!
//! - [`button`]: a filled command button with an icon (Print, Browse…), primary or quiet. No
//!   outline: the fill alone sets it off the page.
//! - [`action`]: a card for one choice among several (Create PDF, CSV, Web page): icon tile,
//!   title, one line of detail and a chevron.
//! - [`summary`]: the document at the top of a page: icon tile, name, where it is.
//! - [`facts`]: label and value rows (location, size, sheets).
//! - [`templates_row`]: one row of new-document thumbnails that never wraps, with a "more" tile.
//! - [`print_layout`], [`paper`] and [`pager`]: settings on the left, the page preview on a
//!   sunken stage that takes the rest of the island.
//!
//! The module only draws; every function returns what was clicked and the app runs its command.
//! A disabled piece keeps its icon's shape and weight and takes the disabled ink: it never
//! fades through the page, which turns a coloured icon to mud.

use egui::{
    pos2, vec2, Align2, CornerRadius, Frame, Margin, Rect, Response, Role, Sense, Stroke, Ui,
    WidgetInfo,
};

use crate::{
    for_egui::{color, control_fills},
    icons,
    office::{self, Look, Template, THUMB},
    Palette, Rgba,
};

/// Height of a [`button`].
pub const BUTTON_HEIGHT: f32 = 36.0;
/// Height of an [`action`] card.
pub const ACTION_HEIGHT: f32 = 64.0;
/// Width of the settings column of a [`print_layout`].
pub const PRINT_SETTINGS_WIDTH: f32 = 320.0;
/// Least height of the stage a print preview stands on.
pub const STAGE_MIN_HEIGHT: f32 = 420.0;

const RADIUS: f32 = 10.0;
const TILE: f32 = 40.0;
/// Least difference, in one channel, between an icon tile and what it sits on.
const TILE_APART: u8 = 8;

/// How much a [`button`] asks for attention.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonKind {
    /// The page's one main action (Print, Save): filled with the accent.
    Primary,
    /// Any other action (Browse…, Page Setup…): the control fill.
    Quiet,
    /// Any other action on a card with the accent's tint: the raised surface.
    OnTint,
}

fn paint_icon(
    painter: &egui::Painter,
    center: egui::Pos2,
    side: f32,
    name: &str,
    ink: egui::Color32,
) {
    if let Some(icon) = icons::get(name) {
        let rect = Rect::from_center_size(center, vec2(side, side));
        icons::paint(painter, rect, icon, icons::Style::bold(ink));
    }
}

/// A filled command button: an NDL icon (an empty or unknown name draws none) and a label.
/// Sized to its label. Disabled, it takes the disabled fill and ink and can't be clicked.
pub fn button(
    ui: &mut Ui,
    look: &Look,
    icon: &str,
    label: &str,
    kind: ButtonKind,
    enabled: bool,
) -> Response {
    let p = &look.palette;
    let font = look.bold_font(13.5);
    let has_icon = icons::get(icon).is_some() || icons::suite::get(icon).is_some();
    let text_width = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), egui::Color32::WHITE)
        .size()
        .x;
    let lead = if has_icon { 16.0 + 18.0 + 8.0 } else { 18.0 };
    let width = (lead + text_width + 18.0).max(96.0);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(width, BUTTON_HEIGHT), sense);
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    let painter = ui.painter();
    let down = resp.is_pointer_button_down_on();
    let over = resp.hovered();
    let (fill, ink) = if !enabled {
        (color(p.control_bg_disabled), color(p.text_disabled))
    } else {
        match kind {
            ButtonKind::Primary => {
                let fill = if down {
                    p.accent_pressed
                } else if over {
                    p.accent_hover
                } else {
                    p.accent_default
                };
                (color(fill), color(p.text_on_accent))
            }
            ButtonKind::OnTint => {
                let fill = if down {
                    p.control_bg_pressed
                } else if over {
                    p.control_bg_hover
                } else {
                    p.surface_raised
                };
                (color(fill), color(p.text_primary))
            }
            ButtonKind::Quiet => {
                let [rest, hover, pressed] = control_fills(p);
                let fill = if down {
                    pressed
                } else if over {
                    hover
                } else {
                    rest
                };
                (color(fill), color(p.text_primary))
            }
        }
    };
    painter.rect_filled(rect, RADIUS, fill);
    if resp.has_focus() {
        painter.rect_stroke(
            rect.expand(2.0),
            RADIUS + 2.0,
            Stroke::new(2.0, color(p.border_focus)),
            egui::StrokeKind::Outside,
        );
    }
    // Icon and label together, centred in a button wider than they are.
    let content = lead + text_width + 18.0;
    let left = rect.left() + (rect.width() - content) / 2.0;
    if has_icon {
        let center = pos2(left + 25.0, rect.center().y);
        let glyph = Rect::from_center_size(center, vec2(18.0, 18.0));
        let tinted = enabled && kind != ButtonKind::Primary;
        office::nav_icon(painter, look, glyph, icon, ink, tinted);
    }
    painter.text(
        pos2(left + lead, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        ink,
    );
    resp
}

/// One choice on a page of choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Action<'a> {
    /// An NDL icon name.
    pub icon: &'a str,
    pub title: &'a str,
    /// One line under the title.
    pub detail: &'a str,
    pub enabled: bool,
}

impl<'a> Action<'a> {
    pub fn new(icon: &'a str, title: &'a str, detail: &'a str) -> Self {
        Action {
            icon,
            title,
            detail,
            enabled: true,
        }
    }

    pub fn enabled(mut self, on: bool) -> Self {
        self.enabled = on;
        self
    }
}

/// The largest difference between two colours in one channel.
fn apart(a: Rgba, b: Rgba) -> u8 {
    let [r, g, b] = [(a.r, b.r), (a.g, b.g), (a.b, b.b)].map(|(a, b)| a.abs_diff(b));
    r.max(g).max(b)
}

/// The fill of an icon tile that sits on `on`: the accent's tint or, where the accent is so
/// neutral that its tint would vanish there, the panel's colour on a card and the control's on
/// the panel.
fn tile_fill(p: &Palette, on: Rgba) -> Rgba {
    let [control, ..] = control_fills(p);
    [p.accent_subtle, p.surface_panel]
        .into_iter()
        .find(|fill| apart(*fill, on) >= TILE_APART)
        .unwrap_or(control)
}

/// The colour of a card at rest, quieter than a button: the raised surface, where it differs from
/// the panel.
fn card_fill(p: &Palette) -> Rgba {
    if p.surface_raised != p.surface_panel {
        p.surface_raised
    } else {
        control_fills(p)[0]
    }
}

fn tile(
    painter: &egui::Painter,
    look: &Look,
    center: egui::Pos2,
    icon: &str,
    enabled: bool,
    on: Rgba,
) {
    let p = &look.palette;
    let rect = Rect::from_center_size(center, vec2(TILE, TILE));
    let (fill, ink) = if enabled {
        (color(tile_fill(p, on)), color(p.accent_text))
    } else {
        (color(p.control_bg_disabled), color(p.text_disabled))
    };
    painter.rect_filled(rect, RADIUS, fill);
    office::nav_icon(painter, look, rect.shrink(8.0), icon, ink, enabled);
}

/// A card for one choice: the icon on an accent tile, the title, a line of detail, and a chevron
/// that says it goes somewhere. As wide as the column.
pub fn action(ui: &mut Ui, look: &Look, action: &Action) -> Response {
    let p = &look.palette;
    let width = ui.available_width().min(office::CONTENT_WIDTH);
    let sense = if action.enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(width, ACTION_HEIGHT), sense);
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, action.enabled, action.title));
    let painter = ui.painter();
    let [_, hover, pressed] = control_fills(p);
    let fill = if !action.enabled {
        p.surface_raised
    } else if resp.is_pointer_button_down_on() {
        pressed
    } else if resp.hovered() {
        hover
    } else {
        card_fill(p)
    };
    painter.rect_filled(rect, 12.0, color(fill));
    tile(
        painter,
        look,
        pos2(rect.left() + 12.0 + TILE / 2.0, rect.center().y),
        action.icon,
        action.enabled,
        card_fill(p),
    );
    let (title_ink, detail_ink) = if action.enabled {
        (color(p.text_primary), color(p.text_secondary))
    } else {
        (color(p.text_disabled), color(p.text_disabled))
    };
    let x = rect.left() + 12.0 + TILE + 14.0;
    let text = painter.with_clip_rect(
        Rect::from_min_max(rect.min, pos2(rect.right() - 40.0, rect.bottom()))
            .intersect(painter.clip_rect()),
    );
    text.text(
        pos2(x, rect.center().y - 9.0),
        Align2::LEFT_CENTER,
        action.title,
        look.bold_font(14.0),
        title_ink,
    );
    text.text(
        pos2(x, rect.center().y + 10.0),
        Align2::LEFT_CENTER,
        action.detail,
        look.font(12.5),
        detail_ink,
    );
    paint_icon(
        painter,
        pos2(rect.right() - 22.0, rect.center().y),
        16.0,
        "chevron-right",
        detail_ink,
    );
    resp
}

/// [`action`] cards one under another with the gap that belongs between them. Returns the index
/// of the one clicked.
pub fn actions(ui: &mut Ui, look: &Look, list: &[Action]) -> Option<usize> {
    let mut picked = None;
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        for (i, one) in list.iter().enumerate() {
            if action(ui, look, one).clicked() {
                picked = Some(i);
            }
        }
    });
    picked
}

/// A grid of commands, or a radio group when `selected` is set. Titles and descriptions
/// wrap at word boundaries. All the cells in a row use the tallest translation in that row.
pub fn choices(
    ui: &mut Ui,
    look: &Look,
    list: &[Action<'_>],
    selected: Option<usize>,
) -> Option<usize> {
    let width = ui.available_width().clamp(0.0, office::CONTENT_WIDTH);
    let columns = ((width + 10.0) / 230.0).floor().clamp(1.0, 3.0) as usize;
    let columns = columns.min(list.len().max(1));
    let cell = (width + 10.0) / columns as f32 - 10.0;
    let mut picked = None;
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
        for (row, entries) in list.chunks(columns).enumerate() {
            let cards: Vec<_> = entries
                .iter()
                .map(|entry| Choice::new(ui, look, entry, cell))
                .collect();
            let height = cards.iter().map(Choice::height).fold(68.0, f32::max);
            ui.horizontal(|ui| {
                for (col, card) in cards.into_iter().enumerate() {
                    let i = row * columns + col;
                    let active = selected.map(|index| i == index);
                    if card.show(ui, look, vec2(cell, height), active) {
                        picked = Some(i);
                    }
                }
            });
        }
    });
    picked
}

struct Choice<'a> {
    entry: Action<'a>,
    title: std::sync::Arc<egui::Galley>,
    detail: Option<std::sync::Arc<egui::Galley>>,
}

impl<'a> Choice<'a> {
    fn new(ui: &Ui, look: &Look, entry: &Action<'a>, cell: f32) -> Self {
        let p = &look.palette;
        // Reserve the same trailing space on every card so selection never reflows a row.
        let width = (cell - 94.0).max(1.0);
        let line = |text: &str, font, ink| {
            let ink = if entry.enabled { ink } else { p.text_disabled };
            ui.painter().layout(text.to_owned(), font, color(ink), width)
        };
        let title = line(entry.title, look.bold_font(14.0), p.text_primary);
        let detail = (!entry.detail.is_empty())
            .then(|| line(entry.detail, look.font(12.5), p.text_secondary));
        Self {
            entry: *entry,
            title,
            detail,
        }
    }

    fn height(&self) -> f32 {
        28.0 + self.title.size().y + self.detail.as_ref().map_or(0.0, |d| d.size().y + 4.0)
    }

    fn show(self, ui: &mut Ui, look: &Look, size: egui::Vec2, active: Option<bool>) -> bool {
        let p = &look.palette;
        let enabled = self.entry.enabled;
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, resp) = ui.allocate_exact_size(size, sense);
        let label = self.entry.title;
        resp.widget_info(|| match active {
            Some(on) => WidgetInfo::selected(Role::RadioButton, enabled, on, label),
            None => WidgetInfo::labeled(Role::Button, enabled, label),
        });
        let painter = ui.painter_at(rect);
        let checked = active == Some(true);
        let fill = if enabled && resp.is_pointer_button_down_on() {
            p.control_bg_pressed
        } else if checked {
            p.accent_subtle
        } else if enabled && resp.hovered() {
            p.control_bg_hover
        } else {
            card_fill(p)
        };
        painter.rect_filled(rect, 12.0, color(fill));
        if checked {
            let mark = rect.right_center() - vec2(18.0, 0.0);
            let accent = if enabled { p.accent_default } else { p.text_disabled };
            painter.circle_filled(mark, 9.0, color(accent));
            paint_icon(&painter, mark, 13.0, "check", color(p.text_on_accent));
            let line = Stroke::new(1.5, color(accent));
            painter.rect_stroke(rect, 12.0, line, egui::StrokeKind::Inside);
        }
        if resp.has_focus() {
            let focus = Stroke::new(2.0, color(p.border_focus));
            painter.rect_stroke(rect.shrink(4.0), 9.0, focus, egui::StrokeKind::Inside);
        }
        let center = pos2(rect.left() + 32.0, rect.center().y);
        tile(&painter, look, center, self.entry.icon, enabled, fill);
        let x = rect.left() + 62.0;
        let y = rect.center().y - (self.height() - 28.0) / 2.0;
        let detail_y = y + self.title.size().y + 4.0;
        painter.galley(pos2(x, y), self.title, color(p.text_primary));
        if let Some(detail) = self.detail {
            painter.galley(pos2(x, detail_y), detail, color(p.text_secondary));
        }
        enabled && resp.clicked()
    }
}

/// The document a page is about: its icon on an accent tile, its name and one line under it
/// (the folder it is in, or that it has not been saved yet), then the space before the page.
pub fn summary(ui: &mut Ui, look: &Look, icon: &str, title: &str, subtitle: &str) {
    let p = &look.palette;
    let width = ui.available_width().min(office::CONTENT_WIDTH);
    let (rect, _) = ui.allocate_exact_size(vec2(width, TILE + 8.0), Sense::hover());
    let painter = ui.painter();
    tile(
        painter,
        look,
        pos2(rect.left() + TILE / 2.0, rect.center().y),
        icon,
        true,
        p.surface_panel,
    );
    let x = rect.left() + TILE + 14.0;
    let text = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    text.text(
        pos2(x, rect.center().y - 10.0),
        Align2::LEFT_CENTER,
        title,
        look.bold_font(17.0),
        color(p.text_primary),
    );
    let font = look.font(12.5);
    let line = office::tail_that_fits(painter, subtitle, &font, rect.right() - x);
    text.text(
        pos2(x, rect.center().y + 11.0),
        Align2::LEFT_CENTER,
        line,
        font,
        color(p.text_secondary),
    );
    ui.add_space(18.0);
}

/// Label and value rows that can't be edited (Location, Size, Sheets), lined up with the
/// [`office::settings`] rows of the same page.
pub fn facts(ui: &mut Ui, look: &Look, id: &str, rows: &[(&str, &str)]) {
    let p = &look.palette;
    egui::Grid::new(("ndl_office_facts", id))
        .num_columns(2)
        .min_col_width(office::LABEL_WIDTH)
        .spacing(vec2(24.0, 8.0))
        .show(ui, |ui| {
            for (label, value) in rows {
                ui.label(
                    egui::RichText::new(*label)
                        .font(look.font(13.5))
                        .color(color(p.text_secondary)),
                );
                ui.label(
                    egui::RichText::new(*value)
                        .font(look.font(13.5))
                        .color(color(p.text_primary)),
                );
                ui.end_row();
            }
        });
}

/// What was clicked in a [`templates_row`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Template(usize),
    /// The tile at the end that leads to all of them.
    More,
}

/// The first new-document thumbnails that fit in one row, and, when `more` is given and some
/// did not fit, a last tile with that label that leads to the rest. Home shows this; the New
/// page shows them all with [`office::templates`].
pub fn templates_row(
    ui: &mut Ui,
    look: &Look,
    list: &[Template],
    more: Option<&str>,
) -> Option<Pick> {
    const SPACING: f32 = 18.0;
    let width = ui.available_width().min(office::CONTENT_WIDTH);
    let fit = (((width + SPACING) / (THUMB.x + SPACING)).floor() as usize).max(1);
    let all = list.len() <= fit;
    let shown = if all || more.is_none() {
        fit.min(list.len())
    } else {
        fit.saturating_sub(1).max(1).min(list.len())
    };
    let first = list.get(..shown)?;
    let p = &look.palette;
    let mut picked = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = vec2(SPACING, 0.0);
        if let Some(i) = office::templates(ui, look, first) {
            picked = Some(Pick::Template(i));
        }
        if let (false, Some(label)) = (all, more) {
            // The thumbnails came in a wrapped row of their own; this tile stands beside it.
            let (rect, resp) =
                ui.allocate_exact_size(vec2(THUMB.x, THUMB.y + 36.0), Sense::click());
            resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
            let thumb = Rect::from_min_size(rect.min, THUMB);
            let painter = ui.painter();
            let [rest, hover, pressed] = control_fills(p);
            let fill = if resp.is_pointer_button_down_on() {
                pressed
            } else if resp.hovered() {
                hover
            } else {
                rest
            };
            painter.rect_filled(thumb, 6.0, color(fill));
            paint_icon(
                painter,
                thumb.center(),
                22.0,
                "chevron-right",
                color(p.text_secondary),
            );
            let ink = color(p.text_primary);
            let galley = painter.layout(label.to_string(), look.font(12.5), ink, rect.width());
            painter.galley(pos2(rect.left(), thumb.bottom() + 6.0), galley, ink);
            if resp.clicked() {
                picked = Some(Pick::More);
            }
        }
    });
    picked
}

/// Group print controls under an accessible heading with a system icon.
pub fn print_heading(ui: &mut Ui, look: &Look, icon: &str, title: &str) -> Response {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(19.0, 19.0), Sense::hover());
        office::nav_icon(ui.painter(), look, r, icon, color(look.palette.text_primary), true);
        let label = ui.label(
            egui::RichText::new(title)
                .font(look.bold_font(15.0))
                .color(color(look.palette.text_primary)),
        );
        label.widget_info(|| WidgetInfo::labeled(Role::Heading, true, title));
        label
    }).inner
}

/// The two halves of a [`print_layout`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrintPart {
    Settings,
    Preview,
}

/// A Print page: the settings in a column [`PRINT_SETTINGS_WIDTH`] wide and, on the rest of the
/// island, a sunken stage with the preview centred on it. `draw` is called once for each
/// [`PrintPart`], settings first, so one closure can hold the app for both. Call
/// [`office::wide`] first so the stage gets the island's width.
pub fn print_layout(ui: &mut Ui, look: &Look, mut draw: impl FnMut(&mut Ui, PrintPart)) {
    let p = &look.palette;
    let room = ui.available_width();
    // Too narrow for two columns: the preview goes under the settings.
    let beside = room >= PRINT_SETTINGS_WIDTH + 24.0 + 260.0;
    let stage = |ui: &mut Ui, width: f32, draw: &mut dyn FnMut(&mut Ui, PrintPart)| {
        Frame::NONE
            .fill(color(p.surface_sunken))
            .corner_radius(CornerRadius::same(14))
            .inner_margin(Margin::same(20))
            .show(ui, |ui| {
                ui.set_width((width - 40.0).max(1.0));
                ui.set_min_height(STAGE_MIN_HEIGHT - 40.0);
                ui.vertical_centered(|ui| draw(ui, PrintPart::Preview));
            });
    };
    if beside {
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(PRINT_SETTINGS_WIDTH);
                // Keep the preview in view when the printer offers extra controls.
                let height = (ui.ctx().content_rect().height() - 190.0).clamp(300.0, 960.0);
                egui::ScrollArea::vertical()
                    .id_salt("office_print_settings")
                    .max_height(height)
                    .auto_shrink([false, false])
                    .show(ui, |ui| draw(ui, PrintPart::Settings));
            });
            ui.add_space(24.0);
            let width = ui.available_width();
            ui.vertical(|ui| stage(ui, width, &mut draw));
        });
    } else {
        draw(ui, PrintPart::Settings);
        ui.add_space(18.0);
        stage(ui, room, &mut draw);
    }
}

/// A sheet of paper for a print preview: `size` (any unit; only its proportions count) scaled to
/// fit `max`, white with a soft shadow and no outline. Returns the paper's rect for the app to
/// draw the page in. A size that is not a positive finite number is taken as US Letter.
pub fn paper(ui: &mut Ui, look: &Look, size: egui::Vec2, max: egui::Vec2) -> Rect {
    let ok = |v: f32| v.is_finite() && v > 1.0;
    let (w, h) = if ok(size.x) && ok(size.y) {
        (size.x, size.y)
    } else {
        (612.0, 792.0)
    };
    let max = vec2(max.x.max(40.0), max.y.max(40.0));
    let scale = (max.x / w).min(max.y / h);
    // Reserve the entire stage so flipping orientation never moves the pager.
    let (area, _) = ui.allocate_exact_size(max, Sense::hover());
    let rect = Rect::from_center_size(area.center(), vec2(w * scale, h * scale));
    let painter = ui.painter();
    let shadow = color(look.palette.scrim_default);
    for (grow, alpha) in [(6.0, 0.05), (3.0, 0.08), (1.0, 0.12)] {
        painter.rect_filled(
            rect.expand(grow).translate(vec2(0.0, grow * 0.6)),
            2.0 + grow,
            shadow.gamma_multiply(alpha),
        );
    }
    painter.rect_filled(rect, 2.0, egui::Color32::WHITE);
    rect
}

/// Scrub through the actual output sheets. This never changes the range sent to print.
/// Give the slider a stable localised name (Page Number) separate from the changing
/// counter. One and two sheets are reachable with a single press of an arrow.
pub fn page_seek(ui: &mut Ui, current: usize, count: usize, label: &str) -> Option<usize> {
    if count < 3 || ui.available_width() < 80.0 {
        return None;
    }
    let mut page = current.min(count - 1) + 1;
    let width = ui.available_width().min(280.0);
    let response = ui.add(
        crate::slider::Slider::new(&mut page, 1..=count)
            .width(width)
            .height(18.0)
            .show_value(false),
    );
    response.widget_info(|| WidgetInfo::labeled(Role::Slider, true, label));
    response.on_hover_text(label).changed().then(|| page.saturating_sub(1))
}

/// The pager under a preview: previous, `label` ("Page 1 of 3"), next. `current` is 0-based.
/// Returns the page to show when an arrow was clicked. With one page it draws only the label.
pub fn pager(
    ui: &mut Ui,
    look: &Look,
    current: usize,
    count: usize,
    label: &str,
    names: [&str; 2],
) -> Option<usize> {
    let p = &look.palette;
    let font = look.font(13.0);
    let text_width = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), egui::Color32::WHITE)
        .size()
        .x;
    let arrows = count > 1;
    let side = 30.0;
    let width = text_width + if arrows { 2.0 * (side + 10.0) } else { 0.0 };
    let (rect, counter) = ui.allocate_exact_size(vec2(width, side), Sense::hover());
    // The counter is painted manually, so expose its current value alongside the arrows.
    counter.widget_info(|| WidgetInfo::labeled(Role::Label, true, label));
    let mut go = None;
    if arrows {
        let last = count.saturating_sub(1);
        let arrow = |ui: &mut Ui, at: Rect, icon: &str, name: &str, enabled: bool| -> bool {
            let sense = if enabled {
                Sense::click()
            } else {
                Sense::hover()
            };
            let resp = ui.interact(at, ui.scope_id().with(("ndl_office_pager", icon)), sense);
            resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, name));
            let painter = ui.painter();
            let [rest, hover, pressed] = control_fills(p);
            let (fill, ink) = if !enabled {
                (p.control_bg_disabled, p.text_disabled)
            } else if resp.is_pointer_button_down_on() {
                (pressed, p.text_primary)
            } else if resp.hovered() {
                (hover, p.text_primary)
            } else {
                (rest, p.text_primary)
            };
            painter.rect_filled(at, side / 2.0, color(fill));
            paint_icon(painter, at.center(), 16.0, icon, color(ink));
            if resp.has_focus() {
                painter.rect_stroke(
                    at,
                    side / 2.0,
                    egui::Stroke::new(1.5, color(p.border_focus)),
                    egui::StrokeKind::Inside,
                );
            }
            enabled && resp.on_hover_text(name).clicked()
        };
        let left = Rect::from_min_size(rect.min, vec2(side, side));
        let right = Rect::from_min_size(pos2(rect.right() - side, rect.top()), vec2(side, side));
        if arrow(ui, left, "chevron-left", names[0], current > 0) {
            go = Some(current.saturating_sub(1));
        }
        if arrow(ui, right, "chevron-right", names[1], current < last) {
            go = Some((current + 1).min(last));
        }
    }
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font,
        color(p.text_secondary),
    );
    go
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Accent, Mode};

    fn run(size: egui::Vec2, mut f: impl FnMut(&mut Ui)) {
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), size)),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| f(ui));
        output.textures_delta.clear();
    }

    #[test]
    fn an_icon_tile_stands_out_from_the_card_and_the_page_with_every_accent() {
        for mode in [Mode::Light, Mode::Dark] {
            for accent in Accent::ALL {
                let p = mode.palette_with(accent);
                for on in [card_fill(&p), p.surface_panel] {
                    let fill = tile_fill(&p, on);
                    assert!(
                        apart(fill, on) >= TILE_APART,
                        "{mode:?} {accent:?}: {fill:?} on {on:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn every_piece_draws_enabled_and_disabled_in_both_modes() {
        for mode in [Mode::Light, Mode::Dark] {
            let look = Look::new(mode.palette_with(Accent::Celdas));
            run(vec2(1200.0, 800.0), |ui| {
                for enabled in [true, false] {
                    for kind in [ButtonKind::Primary, ButtonKind::Quiet] {
                        let r = button(ui, &look, "print", "Print", kind, enabled);
                        assert!(!r.clicked());
                        assert!(r.rect.height() == BUTTON_HEIGHT && r.rect.width() >= 96.0);
                    }
                    let one = Action::new("file-text", "Create PDF", "Keeps the layout.")
                        .enabled(enabled);
                    assert!(!action(ui, &look, &one).clicked());
                }
                assert_eq!(
                    actions(ui, &look, &[Action::new("share", "CSV", "Text.")]),
                    None
                );
                summary(
                    ui,
                    &look,
                    "file-text",
                    "Budget",
                    "/home/me/a/very/long/folder",
                );
                facts(ui, &look, "facts", &look_rows());
                let _ = paper(ui, &look, vec2(612.0, 792.0), vec2(300.0, 300.0));
                assert_eq!(
                    pager(ui, &look, 0, 3, "Page 1 of 3", ["Previous", "Next"]),
                    None
                );
                assert_eq!(
                    pager(ui, &look, 0, 1, "Page 1 of 1", ["Previous", "Next"]),
                    None
                );
            });
        }
    }

    fn look_rows() -> [(&'static str, &'static str); 2] {
        [("Location", "/tmp"), ("Sheets", "3")]
    }

    #[test]
    fn an_icon_with_no_drawing_leaves_a_button_with_its_label() {
        let look = Look::new(Mode::Light.palette_with(Accent::Letra));
        run(vec2(800.0, 600.0), |ui| {
            let with = button(ui, &look, "print", "Go", ButtonKind::Quiet, true);
            let without = button(ui, &look, "no-such-icon", "Go", ButtonKind::Quiet, true);
            assert!(without.rect.width() <= with.rect.width());
        });
    }

    #[test]
    fn translated_choices_fit_their_column_in_both_modes() {
        let items = [
            Action::new("file-text", "Exportar como PDF", "Conservar el formato"),
            Action::new("table", "Texto separado por comas", "").enabled(false),
            Action::new("globe", "Página web", "Guardar una copia del libro"),
        ];
        for mode in [Mode::Light, Mode::Dark] {
            let look = Look::new(mode.palette_with(Accent::Celdas));
            for width in [260.0, 520.0, 760.0] {
                run(vec2(width, 800.0), |ui| {
                    let right = ui.max_rect().right();
                    assert_eq!(choices(ui, &look, &items, None), None);
                    assert_eq!(choices(ui, &look, &items, Some(1)), None);
                    assert!(ui.min_rect().right() <= right + 1.0);
                });
            }
        }
    }

    #[test]
    fn paper_keeps_its_proportions_and_survives_hostile_sizes() {
        let look = Look::new(Mode::Light.palette_with(Accent::Lamina));
        run(vec2(1200.0, 900.0), |ui| {
            let start = ui.cursor().top();
            let wide = paper(ui, &look, vec2(1280.0, 720.0), vec2(400.0, 400.0));
            assert!((wide.width() - 400.0).abs() < 0.5 && (wide.height() - 225.0).abs() < 0.5);
            let next = ui.cursor().top();
            let portrait = paper(ui, &look, vec2(720.0, 1280.0), vec2(400.0, 400.0));
            assert!(portrait.height() > portrait.width());
            assert!((next - start - (ui.cursor().top() - next)).abs() < 0.5);
            for bad in [
                vec2(f32::NAN, 10.0),
                vec2(0.0, 0.0),
                vec2(-5.0, 9.0),
                vec2(f32::INFINITY, 1.0),
            ] {
                let r = paper(ui, &look, bad, vec2(200.0, 200.0));
                assert!(r.width() > 0.0 && r.height() <= 200.5, "{bad:?}: {r:?}");
            }
            // No room at all still gives a paper, not a zero or negative rect.
            let tiny = paper(ui, &look, vec2(612.0, 792.0), vec2(-3.0, f32::NAN.max(0.0)));
            assert!(tiny.is_positive());
        });
    }

    #[test]
    fn the_template_row_never_wraps_and_offers_the_rest() {
        let look = Look::new(Mode::Light.palette_with(Accent::Celdas));
        let blank = |_: &egui::Painter, _: Rect| {};
        let names = ["a", "b", "c", "d", "e", "f", "g", "h"];
        let list: Vec<Template> = names
            .iter()
            .map(|name| Template { name, draw: &blank })
            .collect();
        run(vec2(1000.0, 700.0), |ui| {
            ui.set_max_width(office::CONTENT_WIDTH);
            let top = ui.cursor().top();
            assert_eq!(templates_row(ui, &look, &list, Some("More")), None);
            let used = ui.cursor().top() - top;
            assert!(used < 2.0 * THUMB.y, "one row, not {used} pt");
            // All of a short list fit: no tile for more.
            assert_eq!(templates_row(ui, &look, &list[..2], Some("More")), None);
            assert_eq!(templates_row(ui, &look, &[], Some("More")), None);
        });
    }

    #[test]
    fn seeking_is_idle_and_bounded_after_a_scope_change() {
        run(vec2(300.0, 240.0), |ui| {
            ui.set_width(160.0);
            for count in [0, 1, 2, 3, 500] {
                assert_eq!(page_seek(ui, usize::MAX, count, "Preview"), None);
            }
            assert!(ui.min_rect().width() <= 161.0);
        });
    }

    #[test]
    fn the_print_layout_draws_wide_and_narrow() {
        let look = Look::new(Mode::Dark.palette_with(Accent::Letra));
        for width in [1200.0, 420.0] {
            let (mut left, mut right) = (false, false);
            run(vec2(width, 800.0), |ui| {
                print_layout(ui, &look, |ui, part| match part {
                    PrintPart::Settings => {
                        left = true;
                        ui.label("Copies");
                    }
                    PrintPart::Preview => {
                        right = true;
                        let _ = paper(ui, &look, vec2(612.0, 792.0), vec2(200.0, 300.0));
                    }
                });
            });
            assert!(left && right, "{width}");
        }
    }

    #[test]
    fn the_icons_these_pieces_name_exist() {
        for name in [
            "chevron-left",
            "chevron-right",
            "check",
            "print",
            "file-text",
            "lock",
            "folder",
        ] {
            assert!(icons::get(name).is_some(), "{name}");
        }
    }
}
