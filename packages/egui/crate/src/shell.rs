//! The window shell every Nodalia app shares, whatever its suite: the header (menu, document
//! title, centred section tabs, actions) and the Home screen (question, start cards, recents).
//!
//! The module draws only what it is told and reports what was clicked. The app owns its commands,
//! its menus and its window buttons: it says how much of each end of the header those buttons take
//! ([`Header::inset_left`], [`Header::inset_right`], see [`crate::titlebar`]) and gets back the
//! empty stretches it may use to drag the window.
//!
//! ```no_run
//! # fn draw(ui: &mut egui::Ui, rect: egui::Rect) {
//! use nodalia_theme::shell::{self, Colors, Style};
//! use nodalia_theme::Accent;
//!
//! let style = Style::new(Colors::new(true, Accent::Toma));
//! let out = shell::header(ui, &style, rect, &shell::Header {
//!     menu: "Main menu",
//!     home: Some("Home"),
//!     menu_bar_width: 0.0,
//!     title: "Viaje de verano",
//!     status: "Saved",
//!     tabs: &["Edit", "Color", "Audio", "Deliver"],
//!     selected: 0,
//!     actions: &[shell::Action { icon: "search", label: "Search", on: false }],
//!     primary: Some("Export"),
//!     inset_left: 0.0,
//!     inset_right: 100.0,
//! });
//! # let _ = out.tab;
//! # }
//! ```

use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, FontFamily, FontId, Rect, Response, Role, Sense,
    TextureId, Ui, Vec2, WidgetInfo,
};

use crate::{for_egui::color, icons, Accent, Mode, Palette, Rgba};

/// The shell's measures, in points.
pub mod measures {
    /// The header's height, as in Toma.
    pub const HEADER: f32 = 44.0;
    /// Between islands, and between an island and the window's edge.
    pub const GAP: f32 = 10.0;
    /// An island's corners.
    pub const ISLAND_RADIUS: u8 = 16;
    /// A header icon button.
    pub const ICON_BUTTON: f32 = 32.0;
    /// The Home screen's column at its widest.
    pub const HOME_WIDTH: f32 = 1000.0;
    /// A start card's and a recent card's narrowest width before the grid drops a column.
    pub const START_MIN: f32 = 260.0;
    pub const RECENT_MIN: f32 = 200.0;
    /// A recent card's preview.
    pub const THUMB: f32 = 150.0;
    /// Between cards.
    pub const CARD_GAP: f32 = 12.0;
}

/// The redesign's colours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colors {
    pub dark: bool,
    /// The window behind the islands.
    pub bg: Rgba,
    /// An island.
    pub island: Rgba,
    /// A control or pill on an island.
    pub soft: Rgba,
    /// That control under the pointer, or selected.
    pub hover: Rgba,
    pub text: Rgba,
    pub dim: Rgba,
    pub line: Rgba,
    pub accent: Rgba,
    pub on_accent: Rgba,
}

impl Colors {
    /// The light or dark scheme with the accent of an app.
    pub const fn new(dark: bool, accent: Accent) -> Self {
        let p = if dark { Mode::Dark } else { Mode::Light }.palette_with(accent);
        const fn rgb(r: u8, g: u8, b: u8) -> Rgba {
            Rgba::new(r, g, b, 255)
        }
        let (bg, island, soft, hover, text, dim, line) = if dark {
            (
                rgb(0x17, 0x18, 0x1c),
                rgb(0x23, 0x25, 0x2b),
                rgb(0x2e, 0x31, 0x38),
                rgb(0x38, 0x3b, 0x44),
                rgb(0xf2, 0xf3, 0xf6),
                rgb(0x9a, 0x9e, 0xaa),
                rgb(0x31, 0x34, 0x3c),
            )
        } else {
            (
                rgb(0xe9, 0xe9, 0xee),
                rgb(0xff, 0xff, 0xff),
                rgb(0xf1, 0xf1, 0xf5),
                rgb(0xe4, 0xe4, 0xea),
                rgb(0x1c, 0x1d, 0x22),
                rgb(0x6c, 0x70, 0x7c),
                rgb(0xe3, 0xe3, 0xe9),
            )
        };
        Colors {
            dark,
            bg,
            island,
            soft,
            hover,
            text,
            dim,
            line,
            accent: p.accent_default,
            on_accent: p.text_on_accent,
        }
    }

    /// Puts these surfaces and inks into an NDL palette, so an app's panels, menus and dialogs
    /// match the shell.
    pub fn apply(&self, p: &mut Palette) {
        p.surface_window = self.bg;
        p.surface_panel = self.island;
        p.surface_raised = self.soft;
        p.surface_overlay = self.island;
        p.surface_sunken = self.bg;
        p.text_primary = self.text;
        p.text_secondary = self.dim;
        p.border_subtle = self.line;
        p.border_default = self.line;
        p.control_bg = self.soft;
        p.control_bg_hover = self.hover;
        p.control_bg_pressed = self.hover;
        p.control_field_bg = self.soft;
        p.control_track = self.soft;
    }
}

/// The colours and faces the shell draws with.
#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    pub colors: Colors,
    /// Semibold: titles, the selected tab.
    pub strong: FontFamily,
    /// Medium: the other labels.
    pub medium: FontFamily,
}

impl Style {
    pub fn new(colors: Colors) -> Self {
        Style {
            colors,
            strong: FontFamily::Proportional,
            medium: FontFamily::Proportional,
        }
    }

    pub fn strong_family(mut self, family: FontFamily) -> Self {
        self.strong = family;
        self
    }

    pub fn medium_family(mut self, family: FontFamily) -> Self {
        self.medium = family;
        self
    }

    fn strong_font(&self, size: f32) -> FontId {
        FontId::new(size, self.strong.clone())
    }

    fn medium_font(&self, size: f32) -> FontId {
        FontId::new(size, self.medium.clone())
    }
}

/// An icon button at the header's right end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Action<'a> {
    /// An NDL icon name.
    pub icon: &'a str,
    /// Accessibility label and tooltip.
    pub label: &'a str,
    /// Shown pressed (its panel is open).
    pub on: bool,
}

/// What the header shows.
#[derive(Clone, Copy, Debug)]
pub struct Header<'a> {
    /// The menu button's accessibility label.
    pub menu: &'a str,
    /// The Home button's accessibility label, when the screen has one.
    pub home: Option<&'a str>,
    /// Room after it for the app's own menu bar (desktops without a global menu); 0 for none.
    pub menu_bar_width: f32,
    /// The document's name. Empty on Home.
    pub title: &'a str,
    /// Dim words after the title ("Saved"). May be empty.
    pub status: &'a str,
    /// The centred sections. Empty for apps or screens without them.
    pub tabs: &'a [&'a str],
    pub selected: usize,
    pub actions: &'a [Action<'a>],
    /// The filled button after the actions ("Export").
    pub primary: Option<&'a str>,
    /// What the window buttons take at each end of the header.
    pub inset_left: f32,
    pub inset_right: f32,
}

/// What the header reports.
#[derive(Clone, Debug)]
pub struct HeaderOut {
    /// The menu button: the app opens its menu from it.
    pub menu: Response,
    /// The Home button was clicked.
    pub home: bool,
    /// Where the app draws its menu bar: [`Header::menu_bar_width`] wide.
    pub menu_bar: Rect,
    /// A tab was clicked.
    pub tab: Option<usize>,
    /// An action was clicked (its index).
    pub action: Option<usize>,
    pub primary: bool,
    /// The empty stretches of the header, free to drag the window by.
    pub drag: [Rect; 2],
}

fn radius(r: u8) -> CornerRadius {
    CornerRadius::same(r)
}

/// A round 32 pt icon button: a soft disc under the pointer and while `on`.
pub fn icon_button(
    ui: &mut Ui,
    style: &Style,
    rect: Rect,
    icon: &str,
    label: &str,
    on: bool,
) -> Response {
    let c = &style.colors;
    let resp = ui.interact(
        rect,
        ui.scope_id().with(("ndl_shell", label)),
        Sense::click(),
    );
    resp.widget_info(|| WidgetInfo::selected(Role::Button, true, on, label));
    if on || resp.hovered() {
        ui.painter().rect_filled(rect, radius(16), color(c.soft));
    }
    let ink = if on {
        color(c.accent)
    } else if resp.hovered() {
        color(c.text)
    } else {
        color(c.dim)
    };
    if let Some(glyph) = icons::get(icon) {
        icons::suite::paint_tool(
            ui.painter(),
            Rect::from_center_size(rect.center(), vec2(18.0, 18.0)),
            glyph,
            ink,
            color(c.accent),
        );
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn text_width(ui: &Ui, text: &str, font: FontId) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), font, Color32::WHITE)
        .size()
        .x
}

fn elided(
    ui: &Ui,
    text: &str,
    font: FontId,
    ink: Color32,
    width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, ink);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(1.0));
    ui.painter().layout_job(job)
}

/// Draws the header in `rect`.
pub fn header(ui: &mut Ui, style: &Style, rect: Rect, h: &Header) -> HeaderOut {
    let c = style.colors;
    ui.painter().rect_filled(rect, 0.0, color(c.bg));
    let cy = rect.center().y;
    let size = measures::ICON_BUTTON;
    let square = |x: f32| Rect::from_min_size(pos2(x, cy - size / 2.0), vec2(size, size));

    let menu_rect = square(rect.left() + measures::GAP + h.inset_left);
    let menu = icon_button(ui, style, menu_rect, "menu", h.menu, false);

    // The right group, from the edge inwards.
    let mut right = rect.right() - measures::GAP - h.inset_right;
    let mut primary = false;
    if let Some(label) = h.primary {
        let w = text_width(ui, label, style.strong_font(13.0)) + 44.0;
        let r = Rect::from_min_size(pos2(right - w, cy - 17.0), vec2(w, 34.0));
        let resp = ui.interact(r, ui.scope_id().with("ndl_shell_primary"), Sense::click());
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
        let mut fill = color(c.accent);
        if resp.hovered() {
            fill = fill.gamma_multiply(0.9).to_opaque();
        }
        ui.painter().rect_filled(r, radius(17), fill);
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            label,
            style.strong_font(13.0),
            color(c.on_accent),
        );
        primary = resp
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked();
        right = r.left() - 12.0;
    }
    let mut action = None;
    for (i, a) in h.actions.iter().enumerate().rev() {
        let r = square(right - size);
        if icon_button(ui, style, r, a.icon, a.label, a.on)
            .on_hover_text(a.label)
            .clicked()
        {
            action = Some(i);
        }
        right = r.left() - 8.0;
    }

    let mut left = menu_rect.right() + 4.0;
    let mut home = false;
    if let Some(label) = h.home {
        let r = square(left);
        home = icon_button(ui, style, r, "home", label, false)
            .on_hover_text(label)
            .clicked();
        left = r.right() + 4.0;
    }
    let menu_bar = Rect::from_min_size(
        pos2(left, rect.top()),
        vec2(h.menu_bar_width.max(0.0), rect.height()),
    );
    left = menu_bar.right() + 8.0;

    // The tabs, centred in the window, moved aside only when a side group would cover them.
    let mut tabs_rect = Rect::from_center_size(pos2(rect.center().x, cy), Vec2::ZERO);
    let mut tab = None;
    if !h.tabs.is_empty() {
        let widths: Vec<f32> = h
            .tabs
            .iter()
            .map(|t| text_width(ui, t, style.strong_font(13.0)))
            .collect();
        let n = h.tabs.len() as f32;
        let text: f32 = widths.iter().sum();
        let room = (right - left - 8.0).max(0.0);
        let pad = ((room - text - 8.0 - 2.0 * (n - 1.0)) / (2.0 * n)).clamp(6.0, 20.0);
        let total = text + 2.0 * pad * n + 2.0 * (n - 1.0) + 8.0;
        let x = (rect.center().x - total / 2.0).min(right - total).max(left);
        tabs_rect = Rect::from_min_size(pos2(x, cy - 20.0), vec2(total, 40.0));
        ui.painter()
            .rect_filled(tabs_rect, radius(20), color(c.island));
        let mut tx = tabs_rect.left() + 4.0;
        for (i, (label, w)) in h.tabs.iter().zip(&widths).enumerate() {
            let r = Rect::from_min_size(pos2(tx, cy - 16.0), vec2(w + 2.0 * pad, 32.0));
            tx = r.right() + 2.0;
            let resp = ui.interact(r, ui.scope_id().with(("ndl_shell_tab", i)), Sense::click());
            let on = i == h.selected;
            resp.widget_info(|| WidgetInfo::selected(Role::Tab, true, on, *label));
            let (ink, font) = if on {
                ui.painter().rect_filled(r, radius(16), color(c.text));
                (color(c.bg), style.strong_font(13.0))
            } else {
                if resp.hovered() {
                    ui.painter().rect_filled(r, radius(16), color(c.soft));
                }
                let ink = if resp.hovered() { c.text } else { c.dim };
                (color(ink), style.medium_font(13.0))
            };
            ui.painter()
                .text(r.center(), Align2::CENTER_CENTER, label, font, ink);
            if resp
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                tab = Some(i);
            }
        }
    }

    // The document's name and its status, up to the tabs or the right group.
    let title_end = if h.tabs.is_empty() {
        right
    } else {
        tabs_rect.left() - 12.0
    };
    if !h.title.is_empty() && title_end > left + 24.0 {
        let ink = color(c.text);
        let title = elided(ui, h.title, style.strong_font(14.0), ink, title_end - left);
        let w = title.size().x;
        ui.painter()
            .galley(pos2(left, cy - title.size().y / 2.0), title, ink);
        left += w;
        if !h.status.is_empty() {
            let dim = color(c.dim);
            let status =
                ui.painter()
                    .layout_no_wrap(h.status.to_owned(), style.medium_font(13.0), dim);
            if left + 12.0 + status.size().x <= title_end {
                let sw = status.size().x;
                ui.painter()
                    .galley(pos2(left + 12.0, cy - status.size().y / 2.0), status, dim);
                left += 12.0 + sw;
            }
        }
    }

    let y = rect.y_range();
    let drag = if h.tabs.is_empty() {
        [
            Rect::from_x_y_ranges(left..=right.max(left), y),
            Rect::NOTHING,
        ]
    } else {
        [
            Rect::from_x_y_ranges(left..=tabs_rect.left().max(left), y),
            Rect::from_x_y_ranges(tabs_rect.right()..=right.max(tabs_rect.right()), y),
        ]
    };
    HeaderOut {
        menu,
        home,
        menu_bar,
        tab,
        action,
        primary,
        drag,
    }
}

/// A way to start: an icon, what it does and a line under it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Start<'a> {
    pub icon: &'a str,
    pub title: &'a str,
    pub detail: &'a str,
}

/// A recent file.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Recent<'a> {
    pub title: &'a str,
    /// The dim line under it ("Today · 26 s", or its folder).
    pub detail: &'a str,
    /// Shown on hover.
    pub path: &'a str,
    /// Its thumbnail texture and size in pixels, when the app has one.
    pub thumb: Option<(TextureId, Vec2)>,
}

/// What the Home screen shows.
#[derive(Clone, Copy, Debug)]
pub struct Home<'a> {
    /// The big question ("What shall we make?").
    pub heading: &'a str,
    pub starts: &'a [Start<'a>],
    pub recents_heading: &'a str,
    pub recents: &'a [Recent<'a>],
    /// Shown in the recents' place when there are none.
    pub empty: &'a str,
    /// The context menu of a recent file.
    pub remove: &'a str,
    pub clear: &'a str,
    /// Quiet links at the foot (website, source, learn).
    pub links: &'a [&'a str],
}

/// What was picked on the Home screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HomePick {
    Start(usize),
    Open(usize),
    Remove(usize),
    Clear,
    Link(usize),
}

/// Columns that fit `width` with cards at least `min` wide, up to `most`, and a card's width.
fn columns(width: f32, min: f32, most: usize) -> (usize, f32) {
    let gap = measures::CARD_GAP;
    let n = (((width + gap) / (min + gap)).floor() as usize).clamp(1, most.max(1));
    (n, ((width - gap * (n as f32 - 1.0)) / n as f32).max(1.0))
}

/// Draws the Home screen over `rect`, scrolling when it does not fit. `body` adds the app's own
/// sections (presets, templates) under the recents, in the same column.
pub fn home(
    ui: &mut Ui,
    style: &Style,
    rect: Rect,
    h: &Home,
    body: impl FnOnce(&mut Ui),
) -> Option<HomePick> {
    let c = style.colors;
    ui.painter().rect_filled(rect, 0.0, color(c.bg));
    let mut picked = None;
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.spacing_mut().scroll = crate::for_egui::capsule_scroll_style();
    egui::ScrollArea::vertical()
        .id_salt("ndl_shell_home")
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            let width = (rect.width() - 48.0).clamp(1.0, measures::HOME_WIDTH);
            let margin = ((rect.width() - width) / 2.0).max(0.0);
            ui.add_space((rect.height() * 0.08).clamp(24.0, 70.0));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.add_space(margin);
                ui.vertical(|ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing = vec2(measures::CARD_GAP, measures::CARD_GAP);
                    home_column(ui, style, width, h, &mut picked);
                    body(ui);
                    links(ui, style, h.links, &mut picked);
                    ui.add_space(24.0);
                });
            });
        });
    picked
}

fn home_column(ui: &mut Ui, style: &Style, width: f32, h: &Home, picked: &mut Option<HomePick>) {
    let c = style.colors;
    let galley = elided(ui, h.heading, style.strong_font(34.0), color(c.text), width);
    let (r, resp) = ui.allocate_exact_size(vec2(width, galley.size().y), Sense::hover());
    ui.painter().galley(r.min, galley, color(c.text));
    resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, h.heading));
    ui.add_space(10.0);

    let (cols, w) = columns(width, measures::START_MIN, h.starts.len().min(3));
    for (row, chunk) in h.starts.chunks(cols).enumerate() {
        ui.horizontal(|ui| {
            for (i, start) in chunk.iter().enumerate() {
                if start_card(ui, style, w, start) {
                    *picked = Some(HomePick::Start(row * cols + i));
                }
            }
        });
    }

    ui.add_space(28.0);
    let ink = color(c.text);
    let head = elided(ui, h.recents_heading, style.strong_font(15.0), ink, width);
    let (r, _) = ui.allocate_exact_size(vec2(width, head.size().y), Sense::hover());
    ui.painter().galley(r.min, head, ink);
    ui.add_space(2.0);
    if h.recents.is_empty() {
        let (r, _) = ui.allocate_exact_size(vec2(width, 96.0), Sense::hover());
        ui.painter()
            .rect_filled(r, radius(measures::ISLAND_RADIUS), color(c.island));
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            h.empty,
            style.medium_font(13.0),
            color(c.dim),
        );
        return;
    }
    let (cols, w) = columns(width, measures::RECENT_MIN, 4);
    for (row, chunk) in h.recents.chunks(cols).enumerate() {
        ui.horizontal(|ui| {
            for (i, file) in chunk.iter().enumerate() {
                recent_card(ui, style, w, h, file, row * cols + i, picked);
            }
        });
    }
}

fn start_card(ui: &mut Ui, style: &Style, width: f32, start: &Start) -> bool {
    let c = style.colors;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 78.0), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, start.title));
    let fill = if resp.hovered() { c.soft } else { c.island };
    ui.painter()
        .rect_filled(rect, radius(measures::ISLAND_RADIUS), color(fill));
    let disc = Rect::from_center_size(pos2(rect.left() + 39.0, rect.center().y), vec2(42.0, 42.0));
    let disc_fill = if resp.hovered() { c.hover } else { c.soft };
    ui.painter().rect_filled(disc, radius(21), color(disc_fill));
    if let Some(glyph) = icons::get(start.icon) {
        icons::suite::paint_tool(
            ui.painter(),
            Rect::from_center_size(disc.center(), vec2(20.0, 20.0)),
            glyph,
            color(c.accent),
            color(c.accent),
        );
    }
    let x = disc.right() + 14.0;
    let room = rect.right() - x - 12.0;
    let ink = color(c.text);
    let title = elided(ui, start.title, style.strong_font(14.0), ink, room);
    ui.painter()
        .galley(pos2(x, rect.center().y - title.size().y), title, ink);
    let dim = color(c.dim);
    let detail = elided(ui, start.detail, style.medium_font(13.0), dim, room);
    ui.painter()
        .galley(pos2(x, rect.center().y + 2.0), detail, dim);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

#[allow(clippy::too_many_arguments)]
fn recent_card(
    ui: &mut Ui,
    style: &Style,
    width: f32,
    h: &Home,
    file: &Recent,
    i: usize,
    picked: &mut Option<HomePick>,
) {
    let c = style.colors;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, measures::THUMB + 70.0), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, file.title));
    let fill = if resp.hovered() { c.soft } else { c.island };
    ui.painter()
        .rect_filled(rect, radius(measures::ISLAND_RADIUS), color(fill));
    let well = Rect::from_min_size(
        rect.min + vec2(10.0, 10.0),
        vec2(width - 20.0, measures::THUMB),
    );
    let well_fill = if resp.hovered() { c.hover } else { c.soft };
    ui.painter().rect_filled(well, radius(10), color(well_fill));
    match file.thumb {
        Some((id, size)) if size.x > 0.0 && size.y > 0.0 && well.width() > 12.0 => {
            let bounds = well.shrink(6.0);
            let scale = (bounds.width() / size.x).min(bounds.height() / size.y);
            ui.painter().image(
                id,
                Rect::from_center_size(bounds.center(), size * scale),
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        _ => {
            if let Some(glyph) = icons::get("file") {
                icons::suite::paint_tool(
                    ui.painter(),
                    Rect::from_center_size(well.center(), vec2(34.0, 34.0)),
                    glyph,
                    color(c.dim),
                    color(c.accent),
                );
            }
        }
    }
    let x = rect.left() + 14.0;
    let room = rect.right() - x - 10.0;
    let ink = color(c.text);
    let title = elided(ui, file.title, style.strong_font(13.0), ink, room);
    ui.painter()
        .galley(pos2(x, well.bottom() + 10.0), title, ink);
    let dim = color(c.dim);
    let detail = elided(ui, file.detail, style.medium_font(12.0), dim, room);
    ui.painter()
        .galley(pos2(x, well.bottom() + 31.0), detail, dim);
    resp.context_menu(|ui| {
        if ui.button(h.remove).clicked() {
            *picked = Some(HomePick::Remove(i));
            ui.close();
        }
        if ui.button(h.clear).clicked() {
            *picked = Some(HomePick::Clear);
            ui.close();
        }
    });
    let resp = if file.path.is_empty() {
        resp
    } else {
        resp.on_hover_text(file.path)
    };
    if resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        *picked = Some(HomePick::Open(i));
    }
}

fn links(ui: &mut Ui, style: &Style, links: &[&str], picked: &mut Option<HomePick>) {
    if links.is_empty() {
        return;
    }
    ui.add_space(20.0);
    ui.horizontal(|ui| {
        for (i, label) in links.iter().enumerate() {
            let w = text_width(ui, label, style.medium_font(12.5)) + 20.0;
            let (rect, resp) = ui.allocate_exact_size(vec2(w, 28.0), Sense::click());
            resp.widget_info(|| WidgetInfo::labeled(Role::Link, true, *label));
            let ink = if resp.hovered() {
                ui.painter()
                    .rect_filled(rect, radius(14), color(style.colors.soft));
                style.colors.text
            } else {
                style.colors.dim
            };
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                label,
                style.medium_font(12.5),
                color(ink),
            );
            if resp
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                *picked = Some(HomePick::Link(i));
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Vec2 = Vec2::new(1200.0, 800.0);

    /// Runs `draw` on frames of a `size` screen: two to settle, then a click at `at`.
    fn click<T>(
        size: Vec2,
        at: egui::Pos2,
        mut draw: impl FnMut(&mut Ui, Rect) -> Option<T>,
    ) -> Option<T> {
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(pos2(0.0, 0.0), size);
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let frames = [
            vec![],
            vec![egui::Event::PointerMoved(at)],
            vec![button(true)],
            vec![button(false)],
        ];
        let mut picked = None;
        for (i, events) in frames.into_iter().enumerate() {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                time: Some(i as f64 * 0.1),
                events,
                ..Default::default()
            };
            let out = ctx.run_ui(input, |ui| {
                if let Some(p) = draw(ui, screen) {
                    picked = Some(p);
                }
            });
            out.drop_without_applying_deltas();
        }
        picked
    }

    fn style() -> Style {
        Style::new(Colors::new(true, Accent::Toma))
    }

    fn bar<'a>(tabs: &'a [&'a str], actions: &'a [Action<'a>]) -> Header<'a> {
        Header {
            menu: "Menu",
            home: Some("Home"),
            menu_bar_width: 0.0,
            title: "A very long document name that has to give way to the tabs",
            status: "Saved",
            tabs,
            selected: 0,
            actions,
            primary: Some("Export"),
            inset_left: 0.0,
            inset_right: 100.0,
        }
    }

    #[test]
    fn the_tabs_sit_in_the_middle_and_report_the_click() {
        let tabs = ["Edit", "Color", "Audio"];
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(SCREEN.x, measures::HEADER));
        // The middle tab is at the window's centre.
        let tab = click(SCREEN, rect.center(), |ui, _| {
            header(ui, &style(), rect, &bar(&tabs, &[])).tab
        });
        assert_eq!(tab, Some(1));
    }

    #[test]
    fn the_home_button_sits_after_the_menu_and_the_menu_bar_after_it() {
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(SCREEN.x, measures::HEADER));
        let at = pos2(
            measures::GAP + 1.5 * measures::ICON_BUTTON + 4.0,
            rect.center().y,
        );
        let mut bar_rect = Rect::NOTHING;
        let home = click(SCREEN, at, |ui, _| {
            let mut h = bar(&[], &[]);
            h.menu_bar_width = 200.0;
            let out = header(ui, &style(), rect, &h);
            bar_rect = out.menu_bar;
            out.home.then_some(true)
        });
        assert_eq!(home, Some(true));
        assert_eq!(bar_rect.width(), 200.0);
        assert!(bar_rect.left() > at.x);
    }

    #[test]
    fn a_narrow_header_keeps_tabs_between_the_menu_and_the_buttons() {
        let tabs = ["Editing", "Color", "Audio", "Deliver"];
        let actions = [Action {
            icon: "search",
            label: "Search",
            on: false,
        }];
        let size = vec2(640.0, 800.0);
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(size.x, measures::HEADER));
        let ctx = egui::Context::default();
        let mut drag = [Rect::NOTHING; 2];
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), size)),
                ..Default::default()
            };
            let out = ctx.run_ui(input, |ui| {
                drag = header(ui, &style(), rect, &bar(&tabs, &actions)).drag;
            });
            out.drop_without_applying_deltas();
        }
        let tabs_left = drag[0].right();
        let tabs_right = drag[1].left();
        assert!(
            tabs_left >= measures::GAP + measures::ICON_BUTTON,
            "{drag:?}"
        );
        assert!(tabs_right <= size.x - measures::GAP - 100.0, "{drag:?}");
    }

    #[test]
    fn start_cards_and_recents_report_what_was_picked() {
        let starts = [
            Start {
                icon: "plus",
                title: "New",
                detail: "Blank",
            },
            Start {
                icon: "folder",
                title: "Open",
                detail: "From disk",
            },
        ];
        let recents = [Recent {
            title: "one",
            detail: "Today",
            path: "",
            thumb: None,
        }];
        let home_of = |ui: &mut Ui, rect: Rect| {
            let h = Home {
                heading: "What shall we make?",
                starts: &starts,
                recents_heading: "Recent",
                recents: &recents,
                empty: "Nothing yet",
                remove: "Remove",
                clear: "Clear",
                links: &[],
            };
            home(ui, &style(), rect, &h, |_| {})
        };
        // Scan the column for both cards of the start row and the recent under them.
        let mut found = Vec::new();
        for (x, y) in [(350.0, 0), (850.0, 0), (180.0, 1)] {
            let pick = (100..600)
                .step_by(20)
                .filter_map(|py| click(SCREEN, pos2(x, py as f32), home_of))
                .find(|p| match p {
                    HomePick::Start(_) => y == 0,
                    HomePick::Open(_) => y == 1,
                    _ => false,
                });
            found.push(pick);
        }
        assert_eq!(
            found,
            [
                Some(HomePick::Start(0)),
                Some(HomePick::Start(1)),
                Some(HomePick::Open(0))
            ]
        );
    }

    #[test]
    fn columns_drop_as_the_window_narrows() {
        assert_eq!(columns(1000.0, measures::RECENT_MIN, 4).0, 4);
        assert_eq!(columns(500.0, measures::RECENT_MIN, 4).0, 2);
        assert_eq!(columns(100.0, measures::RECENT_MIN, 4).0, 1);
        assert_eq!(columns(1000.0, measures::START_MIN, 0).0, 1);
    }
}
