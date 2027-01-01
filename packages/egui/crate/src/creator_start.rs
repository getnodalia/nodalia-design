// SPDX-License-Identifier: MIT OR Apache-2.0
//! The Home of the Creator apps: a question, blank sheets drawn in their real shape to start
//! from, and the person's work on a tray under them.
//!
//! The module draws what it is told and reports what was picked. The app gives its sheets (the
//! sizes it starts from), its shelves (recent files, templates) with their pictures, and runs the
//! [`Pick`] that comes back. It draws under the app's own header, over the whole `rect`.
//!
//! ```ignore
//! let home = creator_start::Home {
//!     words: creator_start::words(language),
//!     kind: creator_start::Kind::Animation,
//!     sheets: &sheets,
//!     custom: true,
//!     shelves: &[creator_start::Shelf::new(&recent)],
//!     extras: &["Sample animation"],
//! };
//! match creator_start::view(ui, &style, rect, &home, &mut state) { … }
//! ```

mod words;

pub use words::{words, Words, ALL as LANGUAGES};

use egui::text::{LayoutJob, TextWrapping};
use egui::{
    pos2, vec2, Color32, CornerRadius, FontId, Rect, Response, Role, Sense, Stroke, StrokeKind,
    TextureId, Ui, UiBuilder, Vec2, WidgetInfo,
};

use crate::for_egui::color;
use crate::office_home::{self, Fact, Facts};
use crate::shell::Style;
use crate::{icons, Accent, Mode};

/// Between the tray and the window's edge.
const MARGIN: f32 = 12.0;
/// The tray's corners.
const TRAY_RADIUS: u8 = 18;
/// The tray's header row.
const TRAY_HEAD: f32 = 58.0;
/// What a card takes under its picture: the title and the line under it.
const CAPTION: f32 = 46.0;
/// The room under the captions for the tray's floating scroll bar, so it never lies on them.
const SCROLL_LANE: f32 = 12.0;
/// The tallest and the shortest picture on the tray.
const PICTURE: (f32, f32) = (240.0, 92.0);
/// The picture's height when every work is shown.
const PICTURE_ALL: f32 = 170.0;
/// The longest side of the largest sheet, and the shortest it gets in a short window.
const SHEET: (f32, f32) = (250.0, 96.0);
/// What a sheet takes under itself: its name and size.
const LABEL: f32 = 54.0;
/// Between sheets.
const SHEET_GAP: (f32, f32) = (44.0, 18.0);
/// More sheets than this stay in one row that scrolls sideways, so the person's work stays on
/// screen. The person's own size then comes first, where it can always be seen.
const ONE_ROW: usize = 8;
/// The room around a scrolling row of sheets: above for the lift on hover, below for the shadow
/// and the scroll bar.
const ROW_PAD: (f32, f32) = (8.0, 14.0);

/// What the app makes: chooses the question and the name of the tray.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Ánima.
    Animation,
    /// Lienzo.
    Image,
    /// Pluma.
    Drawing,
    /// Toma.
    Video,
    /// Pulso.
    Motion,
    /// Trama.
    Design,
    /// Luz.
    Photo,
    /// Pliego.
    Publication,
}

/// A blank document to start from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheet<'a> {
    pub name: &'a str,
    /// Its size in words ("1920 × 1080").
    pub detail: &'a str,
    /// Its size in any one unit: only the shape and the size against the other sheets count.
    pub size: (u32, u32),
}

/// Paints a picture over a whole rect, for a work that has no texture (a built-in template).
pub type Draw<'a> = dyn Fn(&egui::Painter, Rect) + 'a;

/// One card of the tray: a recent file, a project or a template.
#[derive(Clone, Copy, Default)]
pub struct Work<'a> {
    pub title: &'a str,
    /// The line under the title. Empty: how long ago the file at `path` changed.
    pub detail: &'a str,
    /// A short note on the picture (a duration). May be empty.
    pub badge: &'a str,
    /// The file, shown on hover. May be empty.
    pub path: &'a str,
    /// Its picture and that picture's size in pixels.
    pub thumb: Option<(TextureId, Vec2)>,
    /// The picture's size when there is no texture yet; 4:3 when unknown.
    pub size: Option<Vec2>,
    pub draw: Option<&'a Draw<'a>>,
    /// The rows of its context menu ("Remove from Recent").
    pub menu: &'a [&'a str],
    /// The file cannot be reached: shown faded, and a click does nothing.
    pub missing: bool,
}

/// One list of the tray. With more than one, the tray's header switches between them.
#[derive(Clone, Copy)]
pub struct Shelf<'a> {
    /// The list's name. Empty for the first one: the [`Kind`]'s own ("Your animations").
    pub title: &'a str,
    pub works: &'a [Work<'a>],
    /// Said when there is nothing. Empty: "Your work shows up here."
    pub empty: &'a str,
}

impl<'a> Shelf<'a> {
    pub fn new(works: &'a [Work<'a>]) -> Self {
        Shelf {
            title: "",
            works,
            empty: "",
        }
    }
}

/// What the Home shows.
#[derive(Clone, Copy)]
pub struct Home<'a> {
    pub words: &'static Words,
    pub kind: Kind,
    pub sheets: &'a [Sheet<'a>],
    /// Offers a sheet of the person's own size after the others.
    pub custom: bool,
    pub shelves: &'a [Shelf<'a>],
    /// More buttons beside Open on the tray ("Sample animation", "Learn").
    pub extras: &'a [&'a str],
}

/// What the Home remembers between frames. Keep it while the app runs.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// The shelf on show.
    pub shelf: usize,
    /// Every work of the shelf is shown, over the sheets.
    pub all: bool,
    facts: Facts,
    spots: Vec<(Pick, Rect)>,
}

impl State {
    /// Where each thing that can be clicked was drawn in the last frame, and the [`Pick`] a click
    /// there gives: what an app needs to name them for its automation. The rows of a work's
    /// context menu are here while the menu is open. Left out: things scrolled out of sight, works
    /// whose file is missing, and the tray's switches, which only change the Home itself.
    pub fn spots(&self) -> &[(Pick, Rect)] {
        &self.spots
    }

    fn spot(&mut self, ui: &Ui, pick: Pick, rect: Rect) {
        let seen = rect.intersect(ui.clip_rect());
        if seen.is_positive() {
            self.spots.push((pick, seen));
        }
    }
}

/// What the person picked. Numbers are indexes into what [`Home`] was given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Sheet(usize),
    /// A document of the person's own size.
    Custom,
    /// The Open button.
    Open,
    Extra(usize),
    Work {
        shelf: usize,
        index: usize,
    },
    /// A row of a work's context menu.
    Menu {
        shelf: usize,
        index: usize,
        item: usize,
    },
}

/// The colours the Home adds to the shell's.
struct Look<'s> {
    style: &'s Style,
    /// The accent's wash, for the person's own size.
    wash: Color32,
}

impl<'s> Look<'s> {
    fn new(style: &'s Style, accent: Accent) -> Self {
        let c = style.colors;
        let mode = if c.dark { Mode::Dark } else { Mode::Light };
        // The light subtle accent is too close to the window's own grey to read as a sheet.
        let wash = if c.dark {
            color(mode.palette_with(accent).accent_subtle)
        } else {
            let a = color(c.accent);
            Color32::from_rgba_unmultiplied(a.r(), a.g(), a.b(), 40)
        };
        Look { style, wash }
    }

    fn font(&self, strong: bool, size: f32) -> FontId {
        let family = if strong {
            &self.style.strong
        } else {
            &self.style.medium
        };
        FontId::new(size, family.clone())
    }
}

fn radius(r: u8) -> CornerRadius {
    CornerRadius::same(r)
}

/// Draws the Home over `rect`. `accent` is the app's, as in the style's colours.
pub fn view(
    ui: &mut Ui,
    style: &Style,
    accent: Accent,
    rect: Rect,
    home: &Home,
    state: &mut State,
) -> Option<Pick> {
    let c = style.colors;
    let look = Look::new(style, accent);
    state.spots.clear();
    ui.painter().rect_filled(rect, 0.0, color(c.bg));
    if !rect.is_positive() {
        return None;
    }
    if state.shelf >= home.shelves.len() {
        state.shelf = 0;
    }
    let paths: Vec<String> = home
        .shelves
        .get(state.shelf)
        .map(|s| {
            s.works
                .iter()
                .filter(|w| w.detail.is_empty() && !w.path.is_empty())
                .map(|w| w.path.to_owned())
                .collect()
        })
        .unwrap_or_default();
    state.facts.watch(ui.ctx(), &paths);

    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt("ndl_creator_start")
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    child.spacing_mut().scroll = crate::for_egui::capsule_scroll_style();
    let mut picked = None;
    if state.all {
        let tray = rect.shrink(MARGIN);
        tray_view(&mut child, &look, tray, home, state, &mut picked);
        return picked;
    }
    egui::ScrollArea::vertical()
        .id_salt("ndl_creator_start_page")
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            page(ui, &look, rect, home, state, &mut picked)
        });
    picked
}

/// Where a sheet goes, from the top left of the sheets' band.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Placed {
    /// The sheet, or `None` for the person's own size.
    sheet: Option<usize>,
    /// The column it is centred in.
    column: Rect,
    paper: Vec2,
}

/// The sheets in rows that fit `width`, the largest `long` on its longer side. Returns them with
/// the band's height.
fn arrange(sheets: &[Sheet], custom: bool, width: f32, long: f32) -> (Vec<Placed>, f32) {
    let biggest = sheets
        .iter()
        .map(|s| s.size.0.max(s.size.1))
        .max()
        .unwrap_or(1)
        .max(1) as f32;
    let mut papers: Vec<(Option<usize>, Vec2)> = sheets
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let (w, h) = (s.size.0.max(1) as f32, s.size.1.max(1) as f32);
            let side = long * (w.max(h) / biggest).powf(0.45);
            let paper = vec2(w, h) * (side / w.max(h));
            (Some(i), paper.max(vec2(28.0, 28.0)))
        })
        .collect();
    let one_row = sheets.len() > ONE_ROW;
    if custom {
        let side = (long * 0.6).max(64.0);
        let at = if one_row { 0 } else { papers.len() };
        papers.insert(at, (None, Vec2::splat(side)));
    }
    if papers.is_empty() {
        return (Vec::new(), 0.0);
    }
    let column = |paper: Vec2| paper.x.max(112.0);
    let total: f32 = papers.iter().map(|(_, p)| column(*p)).sum();
    let count = papers.len() as f32;
    let mut gap = SHEET_GAP.0;
    if total + gap * (count - 1.0) > width {
        gap = SHEET_GAP.1;
    }
    let mut rows: Vec<Vec<(Option<usize>, Vec2)>> = vec![Vec::new()];
    let mut used = 0.0;
    for (i, paper) in papers {
        let w = column(paper);
        let add = if used > 0.0 { gap + w } else { w };
        if !one_row && used > 0.0 && used + add > width {
            rows.push(Vec::new());
            used = w;
        } else {
            used += add;
        }
        if let Some(row) = rows.last_mut() {
            row.push((i, paper));
        }
    }
    let mut placed = Vec::new();
    let mut y = 0.0;
    for row in rows {
        let tall = row.iter().map(|(_, p)| p.y).fold(0.0, f32::max);
        let wide: f32 = row.iter().map(|(_, p)| column(*p)).sum::<f32>()
            + gap * (row.len().saturating_sub(1)) as f32;
        let mut x = ((width - wide) / 2.0).max(0.0);
        for (sheet, paper) in row {
            let w = column(paper);
            placed.push(Placed {
                sheet,
                column: Rect::from_min_size(pos2(x, y), vec2(w, tall)),
                paper,
            });
            x += w + gap;
        }
        y += tall + LABEL + 18.0;
    }
    (placed, (y - 18.0).max(0.0))
}

/// The question, centred on `area` with its top at `y`.
fn question_view(ui: &mut Ui, look: &Look, home: &Home, area: Rect, y: f32, size: f32) {
    let c = look.style.colors;
    let question = home.words.question(home.kind);
    let galley = one_line(
        ui,
        question,
        look.font(true, size),
        color(c.text),
        area.width() - 2.0 * MARGIN,
    );
    let at = pos2(area.center().x - galley.size().x / 2.0, y);
    let heading_rect = Rect::from_min_size(at, galley.size());
    ui.interact(heading_rect, ui.scope_id().with("heading"), Sense::hover())
        .widget_info(|| WidgetInfo::labeled(Role::Label, true, question));
    ui.painter().galley(at, galley, color(c.text));
}

/// The sheets, from `at`, in the `room` given (its width, and the height `arrange` reported). A row
/// wider than that scrolls sideways.
#[allow(clippy::too_many_arguments)]
fn sheets_view(
    ui: &mut Ui,
    look: &Look,
    home: &Home,
    state: &mut State,
    placed: &[Placed],
    at: egui::Pos2,
    room: Vec2,
    picked: &mut Option<Pick>,
) {
    let (across, band) = (room.x, room.y);
    let row = placed.iter().map(|p| p.column.right()).fold(0.0, f32::max);
    if row <= across + 0.5 {
        for p in placed {
            let (pick, hit) = sheet_view(ui, look, home, p, at.to_vec2(), picked);
            state.spot(ui, pick, hit);
        }
        return;
    }
    let view = Rect::from_min_size(
        pos2(at.x, at.y - ROW_PAD.0),
        vec2(across.max(1.0), ROW_PAD.0 + band + ROW_PAD.1),
    );
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt("ndl_creator_start_sheets")
            .max_rect(view)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(view.intersect(ui.clip_rect()));
    egui::ScrollArea::horizontal()
        .id_salt("ndl_creator_start_row")
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            let (inside, _) = ui.allocate_exact_size(vec2(row, view.height()), Sense::hover());
            let origin = inside.min.to_vec2() + vec2(0.0, ROW_PAD.0);
            for p in placed {
                let (pick, hit) = sheet_view(ui, look, home, p, origin, picked);
                state.spot(ui, pick, hit);
            }
        });
}

/// The top of the Home on its own: the question and the sheets, in the flow of `ui`. For an app
/// whose Home keeps lists of its own below them; only [`Home::words`], [`Home::kind`],
/// [`Home::sheets`] and [`Home::custom`] are used. Returns [`Pick::Sheet`] or [`Pick::Custom`].
pub fn masthead(
    ui: &mut Ui,
    style: &Style,
    accent: Accent,
    home: &Home,
    state: &mut State,
) -> Option<Pick> {
    let look = Look::new(style, accent);
    state.spots.clear();
    let width = ui.available_width().max(1.0);
    let window = ui.ctx().content_rect().height();
    let heading = if width < 620.0 { 24.0 } else { 32.0 };
    let below = (window * 0.03).clamp(14.0, 28.0);
    // Shorter sheets than the whole page's: the app's own lists start under them.
    let long = (window * 0.16).clamp(SHEET.1, 150.0);
    let (placed, band) = arrange(home.sheets, home.custom, width, long);
    let tall = heading * 1.25 + below + band;
    let (area, _) = ui.allocate_exact_size(vec2(width, tall), Sense::hover());
    let mut picked = None;
    question_view(ui, &look, home, area, area.top(), heading);
    let at = pos2(area.left(), area.top() + heading * 1.25 + below);
    sheets_view(
        ui,
        &look,
        home,
        state,
        &placed,
        at,
        vec2(width, band),
        &mut picked,
    );
    picked
}

fn page(
    ui: &mut Ui,
    look: &Look,
    rect: Rect,
    home: &Home,
    state: &mut State,
    picked: &mut Option<Pick>,
) {
    let (width, height) = (rect.width(), rect.height());
    let top = (height * 0.055).clamp(14.0, 48.0);
    let heading = if width < 620.0 { 28.0 } else { 38.0 };
    let below_heading = (height * 0.04).clamp(14.0, 34.0);
    let head = head_layout(ui, look, home, state, width - 2.0 * MARGIN).height;
    let tray_least = head + PICTURE.1 + CAPTION + 14.0 + SCROLL_LANE;
    let tray_most = head + PICTURE.0 + CAPTION + 14.0 + SCROLL_LANE;
    let fixed = top + heading * 1.25 + below_heading + LABEL + 26.0 + MARGIN;
    // Short windows give the sheets less, down to their least, before the page has to scroll.
    let long = (height - fixed - (head + 170.0 + CAPTION)).clamp(SHEET.1, SHEET.0);
    let (placed, band) = arrange(home.sheets, home.custom, width - 2.0 * MARGIN, long);
    let used = top + heading * 1.25 + below_heading + band + 26.0;
    let room = height - used - MARGIN;
    let tray = room.clamp(tray_least, tray_most);
    // In a tall window the whole page sits a little lower instead of leaving it all under it.
    let spare = ((room - tray).max(0.0) * 0.45).floor();
    let total = used + spare + tray + MARGIN;
    let (area, _) = ui.allocate_exact_size(vec2(width, total.max(height)), Sense::hover());

    let mut y = area.top() + top + spare;
    question_view(ui, look, home, area, y, heading);
    y += heading * 1.25 + below_heading;

    let left = area.left() + MARGIN;
    sheets_view(
        ui,
        look,
        home,
        state,
        &placed,
        pos2(left, y),
        vec2(width - 2.0 * MARGIN, band),
        picked,
    );
    y += band + 26.0;

    let tray_rect = Rect::from_min_size(
        pos2(area.left() + MARGIN, y),
        vec2((width - 2.0 * MARGIN).max(1.0), tray),
    );
    tray_view(ui, look, tray_rect, home, state, picked);
}

fn sheet_view(
    ui: &mut Ui,
    look: &Look,
    home: &Home,
    p: &Placed,
    origin: Vec2,
    picked: &mut Option<Pick>,
) -> (Pick, Rect) {
    let c = look.style.colors;
    let column = p.column.translate(origin);
    // Every sheet of a row stands on the same line.
    let paper = Rect::from_min_size(
        pos2(
            column.center().x - p.paper.x / 2.0,
            column.bottom() - p.paper.y,
        ),
        p.paper,
    );
    let (name, detail) = match p.sheet.and_then(|i| home.sheets.get(i)) {
        Some(s) => (s.name, s.detail),
        None => (home.words.custom, home.words.any_size),
    };
    let hit = Rect::from_min_max(
        pos2(column.left(), paper.top()),
        pos2(column.right(), column.bottom() + LABEL),
    );
    let resp = ui.interact(hit, ui.scope_id().with(("sheet", p.sheet)), Sense::click());
    let said = format!("{name}, {detail}");
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, &said));
    let lift = if resp.hovered() { -4.0 } else { 0.0 };
    let paper = paper.translate(vec2(0.0, lift));
    let corner = if p.sheet.is_some() {
        radius(7)
    } else {
        radius(20)
    };
    if p.sheet.is_some() {
        let shadow = egui::Shadow {
            offset: [0, 12],
            blur: 30,
            spread: 0,
            color: Color32::from_black_alpha(if c.dark { 70 } else { 28 }),
        };
        ui.painter().add(shadow.as_shape(paper, corner));
        ui.painter().rect_filled(paper, corner, Color32::WHITE);
    } else {
        ui.painter().rect_filled(paper, corner, look.wash);
    }
    let disc = (paper.width().min(paper.height()) * 0.5).clamp(22.0, 44.0);
    ui.painter()
        .circle_filled(paper.center(), disc / 2.0, color(c.accent));
    let arm = disc * 0.18;
    let ink = Stroke::new((disc * 0.06).max(1.6), color(c.on_accent));
    let m = paper.center();
    if p.sheet.is_some() {
        ui.painter()
            .line_segment([m - vec2(arm, 0.0), m + vec2(arm, 0.0)], ink);
        ui.painter()
            .line_segment([m - vec2(0.0, arm), m + vec2(0.0, arm)], ink);
    } else {
        // Two corners pulling apart: a size of one's own.
        ui.painter()
            .line_segment([m - vec2(arm, arm), m + vec2(arm, arm)], ink);
        for s in [-1.0_f32, 1.0] {
            let tip = m + vec2(arm, arm) * s;
            ui.painter()
                .line_segment([tip, tip - vec2(arm * s, 0.0)], ink);
            ui.painter()
                .line_segment([tip, tip - vec2(0.0, arm * s)], ink);
        }
    }
    focus_ring(ui, &resp, paper, corner, color(c.accent));
    let room = column.width() + SHEET_GAP.1 - 4.0;
    let mut y = column.bottom() + 14.0;
    for (text, strong, size, ink) in [(name, true, 14.0, c.text), (detail, false, 12.5, c.dim)] {
        let galley = one_line(ui, text, look.font(strong, size), color(ink), room);
        let height = galley.size().y;
        ui.painter().galley(
            pos2(column.center().x - galley.size().x / 2.0, y),
            galley,
            color(ink),
        );
        y += height + 1.0;
    }
    let pick = match p.sheet {
        Some(i) => Pick::Sheet(i),
        None => Pick::Custom,
    };
    if resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        *picked = Some(pick);
    }
    (pick, hit)
}

/// A pill button on the tray, ending at `right`. Returns it and where the next one ends.
fn pill(
    ui: &mut Ui,
    look: &Look,
    label: &str,
    icon: Option<&str>,
    on: bool,
    at: egui::Pos2,
    id: impl std::hash::Hash + std::fmt::Debug,
) -> (Response, Rect) {
    let c = look.style.colors;
    let font = look.font(true, 13.0);
    let galley = one_line(ui, label, font, color(c.text), 260.0);
    let lead = if icon.is_some() { 26.0 } else { 0.0 };
    let width = galley.size().x + lead + 30.0;
    let rect = Rect::from_min_size(at, vec2(width, 34.0));
    let resp = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::Button, true, on, label));
    let fill = if on || resp.hovered() {
        c.hover
    } else {
        c.soft
    };
    ui.painter().rect_filled(rect, radius(17), color(fill));
    let mut x = rect.left() + 15.0;
    if let Some(glyph) = icon.and_then(icons::get) {
        icons::suite::paint_tool(
            ui.painter(),
            Rect::from_center_size(pos2(x + 8.0, rect.center().y), vec2(16.0, 16.0)),
            glyph,
            color(c.accent),
            color(c.accent),
        );
        x += lead;
    }
    ui.painter().galley(
        pos2(x, rect.center().y - galley.size().y / 2.0),
        galley,
        color(c.text),
    );
    focus_ring(ui, &resp, rect, radius(17), color(c.accent));
    (resp.on_hover_cursor(egui::CursorIcon::PointingHand), rect)
}

fn pill_width(ui: &Ui, look: &Look, label: &str, icon: bool) -> f32 {
    let text = one_line(ui, label, look.font(true, 13.0), Color32::WHITE, 260.0)
        .size()
        .x;
    text + 30.0 + if icon { 26.0 } else { 0.0 }
}

/// The tray's own buttons.
#[derive(Clone, Copy)]
enum Head {
    Open,
    Extra(usize),
    All,
}

struct HeadLayout {
    /// Each button and where it starts from the tray's top left.
    buttons: Vec<(Head, egui::Vec2)>,
    /// Where the title or the shelf switch has to stop.
    title_right: f32,
    height: f32,
}

/// The buttons sit at the right of the title. When they do not fit there (a narrow window, long
/// words) they wrap onto rows of their own under it.
fn head_layout(ui: &Ui, look: &Look, home: &Home, state: &State, width: f32) -> HeadLayout {
    const PAD: f32 = 14.0;
    const GAP: f32 = 8.0;
    let shelf = home.shelves.get(state.shelf);
    let mut buttons = vec![Head::Open];
    buttons.extend((0..home.extras.len()).map(Head::Extra));
    if state.all || shelf.is_some_and(|s| !s.works.is_empty()) {
        buttons.push(Head::All);
    }
    let see = if state.all {
        home.words.see_less
    } else {
        home.words.see_all
    };
    let widths: Vec<f32> = buttons
        .iter()
        .map(|b| match b {
            Head::Open => pill_width(ui, look, home.words.open, true),
            Head::Extra(i) => pill_width(ui, look, home.extras.get(*i).unwrap_or(&""), false),
            Head::All => pill_width(ui, look, see, false),
        })
        .collect();
    let titles: f32 = if home.shelves.len() > 1 {
        home.shelves
            .iter()
            .enumerate()
            .map(|(i, s)| pill_width(ui, look, &shelf_title(home, i, s), false) + 6.0)
            .sum()
    } else {
        let label = shelf.map_or_else(
            || home.words.mine(home.kind).to_owned(),
            |s| shelf_title(home, 0, s),
        );
        one_line(ui, &label, look.font(true, 17.0), Color32::WHITE, 400.0)
            .size()
            .x
    };
    let row: f32 = widths.iter().sum::<f32>() + GAP * widths.len().saturating_sub(1) as f32;
    let fits = 20.0 + titles + 12.0 + row + PAD <= width;
    let mut at = if fits {
        vec2(width - PAD - row, 12.0)
    } else {
        vec2(PAD, 12.0 + 34.0 + GAP)
    };
    let title_right = if fits { at.x - 12.0 } else { width - PAD };
    let placed = buttons
        .into_iter()
        .zip(widths)
        .map(|(button, w)| {
            if !fits && at.x > PAD && at.x + w > width - PAD {
                at = vec2(PAD, at.y + 34.0 + GAP);
            }
            let here = at;
            at.x += w + GAP;
            (button, here)
        })
        .collect();
    HeadLayout {
        buttons: placed,
        title_right,
        height: if fits { TRAY_HEAD } else { at.y + 34.0 + 12.0 },
    }
}

/// The name of a shelf: its own, or the kind's for the first.
fn shelf_title(home: &Home, i: usize, s: &Shelf) -> String {
    if !s.title.is_empty() {
        s.title.to_owned()
    } else if i == 0 {
        home.words.mine(home.kind).to_owned()
    } else {
        String::new()
    }
}

fn tray_view(
    ui: &mut Ui,
    look: &Look,
    tray: Rect,
    home: &Home,
    state: &mut State,
    picked: &mut Option<Pick>,
) {
    let c = look.style.colors;
    if !tray.is_positive() {
        return;
    }
    ui.painter()
        .rect_filled(tray, radius(TRAY_RADIUS), color(c.island));
    let top = tray.top() + 12.0;
    let empty_shelf = Shelf::new(&[]);
    let shelf = home.shelves.get(state.shelf).unwrap_or(&empty_shelf);

    let head = head_layout(ui, look, home, state, tray.width());
    for &(button, at) in &head.buttons {
        let at = tray.min + at;
        match button {
            Head::Open => {
                let (resp, rect) =
                    pill(ui, look, home.words.open, Some("folder"), false, at, "open");
                state.spot(ui, Pick::Open, rect);
                if resp.clicked() {
                    *picked = Some(Pick::Open);
                }
            }
            Head::Extra(i) => {
                let label = home.extras.get(i).unwrap_or(&"");
                let (resp, rect) = pill(ui, look, label, None, false, at, ("extra", i));
                state.spot(ui, Pick::Extra(i), rect);
                if resp.clicked() {
                    *picked = Some(Pick::Extra(i));
                }
            }
            Head::All => {
                let label = if state.all {
                    home.words.see_less
                } else {
                    home.words.see_all
                };
                let (resp, _) = pill(ui, look, label, None, false, at, "all");
                if resp.clicked() {
                    state.all = !state.all;
                }
            }
        }
    }
    let right = tray.left() + head.title_right;

    let mut x = tray.left() + 20.0;
    if home.shelves.len() > 1 {
        x = tray.left() + 12.0;
        for (i, s) in home.shelves.iter().enumerate() {
            let label = shelf_title(home, i, s);
            let w = pill_width(ui, look, &label, false);
            if x + w > right {
                break;
            }
            let on = i == state.shelf;
            let (resp, rect) = pill(ui, look, &label, None, on, pos2(x, top), ("shelf", i));
            if resp.clicked() {
                state.shelf = i;
            }
            x = rect.right() + 6.0;
        }
    } else {
        let label = shelf_title(home, 0, shelf);
        let galley = one_line(
            ui,
            &label,
            look.font(true, 17.0),
            color(c.text),
            (right - x).max(1.0),
        );
        let at = pos2(x, top + 17.0 - galley.size().y / 2.0);
        ui.painter().galley(at, galley, color(c.text));
    }

    let body = Rect::from_min_max(
        pos2(tray.left(), tray.top() + head.height),
        pos2(tray.right(), tray.bottom() - 6.0),
    );
    if !body.is_positive() {
        return;
    }
    if shelf.works.is_empty() {
        let said = if shelf.empty.is_empty() {
            home.words.empty
        } else {
            shelf.empty
        };
        let galley = one_line(
            ui,
            said,
            look.font(false, 13.5),
            color(c.dim),
            body.width() - 40.0,
        );
        let at = body.center() - galley.size() / 2.0 - vec2(0.0, 8.0);
        ui.painter().galley(at, galley, color(c.dim));
        return;
    }
    let shelf_index = state.shelf;
    let facts = state.facts.clone();
    let all = state.all;
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt(("works", shelf_index, state.all))
            .max_rect(body)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(body.intersect(ui.clip_rect()));
    child.style_mut().always_scroll_the_only_direction = true;
    let area = if all {
        egui::ScrollArea::vertical()
    } else {
        egui::ScrollArea::horizontal()
    };
    area.id_salt(("ndl_creator_start_works", shelf_index, all))
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            let picture = if all {
                PICTURE_ALL
            } else {
                (body.height() - CAPTION - SCROLL_LANE - 6.0).clamp(PICTURE.1, PICTURE.0)
            };
            let pad = 18.0;
            let gap = 16.0;
            let cards = lay_cards(
                shelf.works,
                picture,
                (body.width() - 2.0 * pad).max(picture),
                gap,
                all,
            );
            let size = cards.iter().fold(Vec2::ZERO, |s, r| s.max(r.max.to_vec2()));
            let (space, _) = ui.allocate_exact_size(size + vec2(2.0 * pad, 8.0), Sense::hover());
            let origin = space.min.to_vec2() + vec2(pad, 2.0);
            for (index, (work, card)) in shelf.works.iter().zip(&cards).enumerate() {
                let card = card.translate(origin);
                if ui.is_rect_visible(card) {
                    let at = (shelf_index, index);
                    work_view(ui, look, home, &facts, work, card, at, state, picked);
                }
            }
        });
}

/// The width of a work's card for a picture `tall` high.
fn card_width(work: &Work, tall: f32) -> f32 {
    let size = work
        .thumb
        .map(|(_, s)| s)
        .or(work.size)
        .filter(|s| s.x > 0.0 && s.y > 0.0)
        .unwrap_or(vec2(4.0, 3.0));
    (tall * size.x / size.y).clamp(tall * 0.62, tall * 1.9)
}

/// The cards in one row, or wrapped into `width` when every work is shown.
fn lay_cards(works: &[Work], picture: f32, width: f32, gap: f32, wrap: bool) -> Vec<Rect> {
    let mut at = Vec2::ZERO;
    works
        .iter()
        .map(|work| {
            let w = card_width(work, picture).min(width);
            if wrap && at.x > 0.0 && at.x + w > width {
                at = vec2(0.0, at.y + picture + CAPTION + gap);
            }
            let card = Rect::from_min_size(at.to_pos2(), vec2(w, picture + CAPTION));
            at.x += w + gap;
            card
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn work_view(
    ui: &mut Ui,
    look: &Look,
    home: &Home,
    facts: &Facts,
    work: &Work,
    card: Rect,
    (shelf, index): (usize, usize),
    state: &mut State,
    picked: &mut Option<Pick>,
) {
    let c = look.style.colors;
    let mut missing = work.missing;
    let mut detail = work.detail.to_owned();
    if detail.is_empty() && !work.path.is_empty() {
        match facts.get(work.path) {
            Some(Fact::There {
                modified: Some(at), ..
            }) => detail = office_home::age(home.words.ages(), now() - at),
            Some(Fact::Gone) => {
                missing = true;
                detail = home.words.ages().missing.to_owned();
            }
            _ => {}
        }
    }
    let resp = ui.interact(
        card,
        ui.scope_id().with(("work", shelf, index)),
        Sense::click(),
    );
    // A click on an unreachable file picks nothing, so it is not offered.
    if !missing {
        state.spot(ui, Pick::Work { shelf, index }, card);
    }
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, !missing, work.title));
    let picture = Rect::from_min_size(card.min, vec2(card.width(), card.height() - CAPTION));
    let corner = radius(10);
    ui.painter().rect_filled(picture, corner, color(c.soft));
    let tint = if missing {
        Color32::from_white_alpha(90)
    } else {
        Color32::WHITE
    };
    match (work.thumb, work.draw) {
        (Some((id, size)), _) if size.x > 0.0 && size.y > 0.0 => {
            // Fill the card, trimming what does not fit its shape.
            let scale = (picture.width() / size.x).max(picture.height() / size.y);
            let shown = picture.size() / (size * scale);
            let uv = Rect::from_center_size(pos2(0.5, 0.5), shown);
            ui.painter()
                .add(egui::epaint::RectShape::filled(picture, corner, tint).with_texture(id, uv));
        }
        (_, Some(draw)) => draw(&ui.painter().with_clip_rect(picture), picture),
        _ => {
            if let Some(glyph) = icons::get("file") {
                icons::suite::paint_tool(
                    ui.painter(),
                    Rect::from_center_size(picture.center(), vec2(34.0, 34.0)),
                    glyph,
                    color(c.dim),
                    color(c.accent),
                );
            }
        }
    }
    if resp.hovered() && !missing {
        ui.painter().rect_stroke(
            picture,
            corner,
            Stroke::new(2.0, color(c.accent)),
            StrokeKind::Inside,
        );
    }
    if !work.badge.is_empty() {
        let galley = one_line(
            ui,
            work.badge,
            look.font(true, 11.5),
            Color32::WHITE,
            card.width() - 20.0,
        );
        let pill = galley.size() + vec2(14.0, 6.0);
        let at = Rect::from_min_size(picture.right_top() + vec2(-pill.x - 8.0, 8.0), pill);
        ui.painter()
            .rect_filled(at, radius(9), Color32::from_black_alpha(170));
        ui.painter()
            .galley(at.center() - galley.size() / 2.0, galley, Color32::WHITE);
    }
    focus_ring(ui, &resp, picture, corner, color(c.accent));
    let ink = if missing { c.dim } else { c.text };
    let title = one_line(
        ui,
        work.title,
        look.font(true, 13.5),
        color(ink),
        card.width(),
    );
    let at = pos2(card.left(), picture.bottom() + 9.0);
    let below = at.y + title.size().y + 2.0;
    ui.painter().galley(at, title, color(ink));
    let line = one_line(
        ui,
        &detail,
        look.font(false, 12.5),
        color(c.dim),
        card.width(),
    );
    ui.painter()
        .galley(pos2(card.left(), below), line, color(c.dim));

    if !work.menu.is_empty() {
        resp.context_menu(|ui| {
            for (item, label) in work.menu.iter().enumerate() {
                let pick = Pick::Menu { shelf, index, item };
                let row = ui.button(*label);
                state.spot(ui, pick, row.rect);
                if row.clicked() {
                    *picked = Some(pick);
                    ui.close();
                }
            }
        });
    }
    let resp = if work.path.is_empty() {
        resp
    } else {
        resp.on_hover_text(work.path)
    };
    if !missing
        && resp
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
    {
        *picked = Some(Pick::Work { shelf, index });
    }
}

fn focus_ring(ui: &Ui, resp: &Response, at: Rect, corner: CornerRadius, ink: Color32) {
    if resp.has_focus() {
        ui.painter().rect_stroke(
            at.expand(3.0),
            corner,
            Stroke::new(2.0, ink),
            StrokeKind::Outside,
        );
    }
}

fn one_line(
    ui: &Ui,
    text: &str,
    font: FontId,
    ink: Color32,
    width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_owned(), font, ink);
    job.wrap = TextWrapping::truncate_at_width(width.max(1.0));
    ui.painter().layout_job(job)
}

/// Seconds since 1970. The web build asks about no files, so it needs no clock.
fn now() -> f64 {
    #[cfg(not(target_arch = "wasm32"))]
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64());
    #[cfg(target_arch = "wasm32")]
    let now = 0.0;
    now
}

#[cfg(test)]
mod tests;
