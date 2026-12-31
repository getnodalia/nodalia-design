//! The Home page of the office apps (Letra, Celdas, Lámina): the last document, large, to carry on
//! with; beside it, ways to start a new one; under both, the recent files as a table with a period
//! filter and a search field. With no recent files the ways to start take the whole width.
//!
//! The page has no title of its own (the navigation already says Home) and uses the island's whole
//! width: draw it straight inside [`crate::office::file_view`], not in [`crate::office::page`].
//!
//! The module draws, and reads the files' dates and sizes on a thread ([`Facts`]); its words come
//! with it in every language of the three apps ([`words`]). The app gives its recent paths, its
//! pictures and its ways to start, and runs the [`Act`] that comes back.
//!
//! ```ignore
//! let home = Home { recent: &recent, starts: &starts, ..Home::new(office_home::words("es"), Shape::Page) };
//! let shown = office_home::home(ui, &look, &home, &mut state, &mut |ctx, path, large| pictures(ctx, path, large));
//! match shown.act { Some(Act::Open(i)) => open(&recent[i]), … }
//! ```

mod facts;
mod words;

pub use facts::{Fact, Facts};
pub use words::{words, Words, ALL as LANGUAGES};

use egui::text::{LayoutJob, TextWrapping};
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, FontId, Painter, Rect, Response, Role, Sense,
    Stroke, StrokeKind, TextureId, Ui, UiBuilder, Vec2, WidgetInfo,
};

use crate::for_egui::{color, field_fill, shadow};
use crate::office::{self, Look};
use crate::office_file::{self, ButtonKind};
use crate::{component, icons};

/// Height of the last document's card.
const HERO: f32 = 302.0;
/// Height of the card in a narrow window, where the new documents come under it: its text on two
/// lines and its button, no more.
const HERO_NARROW: f32 = 236.0;
/// Radius of the card.
const HERO_RADIUS: u8 = 16;
/// Space between the card, or the column beside it, and what is next to it.
const GUTTER: f32 = 28.0;
/// Width of the column of new documents.
const SIDE: f32 = 330.0;
/// Narrower than this, the new documents go under the card.
const TWO_COLUMNS: f32 = 860.0;
/// Height of a row of the table.
const ROW: f32 = 60.0;
/// Room past the row's end for its remove button: the page's own margin, so the last column lines
/// up with everything above it.
const REMOVE: f32 = 28.0;
/// The page grows no wider than this on a very wide window: the table's columns stay readable.
const WIDEST: f32 = 1320.0;
/// Width of the search field.
const SEARCH: f32 = 270.0;

/// The shape of the app's documents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// An upright page (Letra).
    Page,
    /// The top of a sheet (Celdas).
    Sheet,
    /// A wide slide (Lámina).
    Slide,
}

impl Shape {
    /// Width over height of a picture that has not arrived, or never will.
    fn aspect(self) -> f32 {
        match self {
            Shape::Page => 0.707,
            Shape::Sheet => 1.43,
            Shape::Slide => 16.0 / 9.0,
        }
    }

    /// Width of the large picture.
    fn hero(self) -> f32 {
        match self {
            Shape::Page => 250.0,
            Shape::Sheet => 400.0,
            Shape::Slide => 420.0,
        }
    }

    /// The small picture of a way to start, and the height of its row.
    fn start(self) -> (Vec2, f32) {
        match self {
            Shape::Page => (vec2(40.0, 54.0), 68.0),
            Shape::Sheet | Shape::Slide => (vec2(60.0, 40.0), 54.0),
        }
    }

    /// The small picture of a row of the table.
    fn row(self) -> Vec2 {
        match self {
            Shape::Page => vec2(40.0, 46.0),
            Shape::Sheet | Shape::Slide => vec2(64.0, 40.0),
        }
    }
}

/// Paints a small picture over a whole rect.
pub type Draw<'a> = dyn Fn(&Painter, Rect) + 'a;

/// A way to start a new document. The first one of [`Home::starts`] is the blank document.
#[derive(Clone, Copy)]
pub struct Start<'a> {
    pub name: &'a str,
    /// What it is for, in a few words (two short lines at most).
    pub detail: &'a str,
    /// Paints a small picture of it over the whole rect. `None` draws a plus: the blank document.
    pub draw: Option<&'a Draw<'a>>,
}

/// What the page shows.
#[derive(Clone, Copy)]
pub struct Home<'a> {
    pub words: &'static Words,
    pub shape: Shape,
    /// The blank document first, then a few templates.
    pub starts: &'a [Start<'a>],
    /// The paths of the recent files, newest first. The first that is still there is the large one.
    pub recent: &'a [String],
    /// Something the app has to say (a recent file that could not be opened), over the table.
    pub note: &'a str,
    /// Lays the page out from the right, for a right-to-left interface.
    pub rtl: bool,
    /// Sets a file or folder name apart in mixed-direction text; returns it as it is by default.
    pub isolate: fn(&str) -> String,
}

impl Home<'_> {
    pub fn new(words: &'static Words, shape: Shape) -> Self {
        Home {
            words,
            shape,
            starts: &[],
            recent: &[],
            note: "",
            rtl: false,
            isolate: str::to_string,
        }
    }
}

/// Which files the table lists.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Period {
    #[default]
    All,
    /// Changed in the last seven days.
    Week,
    /// Changed in the last thirty days.
    Month,
}

/// What the page remembers between frames. Keep it while the page is open.
#[derive(Clone, Debug, Default)]
pub struct State {
    pub period: Period,
    pub query: String,
    pub facts: Facts,
}

/// What the person asked for. The numbers are indexes into [`Home::recent`] and [`Home::starts`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// Open this recent file.
    Open(usize),
    /// Open this recent file's contents as a new document that isn't saved yet.
    OpenCopy(usize),
    /// Take this file off the recent list.
    Remove(usize),
    /// Start a new document this way.
    Start(usize),
    /// Show every template.
    Templates,
}

/// What [`home`] drew.
#[derive(Default)]
pub struct Shown {
    pub act: Option<Act>,
    /// The table's rows on screen, by their index into [`Home::recent`], for an app that adds to
    /// them (a description for screen readers, a tooltip).
    pub rows: Vec<(usize, Response)>,
}

/// Gives the picture of a recent file, small or large, when there is one. Asked every frame, and only
/// about the files in view.
pub type Pictures<'a> = dyn FnMut(&egui::Context, &str, bool) -> Option<(TextureId, Vec2)> + 'a;

/// One recent file in words.
struct Row {
    index: usize,
    title: String,
    folder: String,
    when: String,
    size: String,
    gone: bool,
    label: String,
}

/// Draws the page.
pub fn home(
    ui: &mut Ui,
    look: &Look,
    home: &Home,
    state: &mut State,
    pictures: &mut Pictures,
) -> Shown {
    office::wide(ui);
    ui.spacing_mut().item_spacing = Vec2::ZERO;
    state.facts.watch(ui.ctx(), home.recent);
    let mut shown = Shown::default();
    let now = now();
    let hero = home
        .recent
        .iter()
        .position(|p| state.facts.get(p) != Some(Fact::Gone));
    let width = ui.available_width().min(WIDEST);
    match hero {
        Some(i) if width >= TWO_COLUMNS => {
            let (thumb, row) = home.shape.start();
            let side = 30.0 + row * home.starts.len() as f32;
            let (all, _) = ui.allocate_exact_size(vec2(width, HERO.max(side)), Sense::hover());
            let flow = Flow::new(all, home.rtl);
            let split = width - SIDE - GUTTER;
            hero_card(
                ui,
                look,
                home,
                state,
                i,
                now,
                flow.rect(0.0, 0.0, split, HERO),
                pictures,
                &mut shown,
            );
            let column = Flow::new(flow.rect(split + GUTTER, 0.0, SIDE, all.height()), home.rtl);
            new_heading(ui, look, home, &column, &mut shown);
            for (k, start) in home.starts.iter().enumerate() {
                let at = column.rect(0.0, 30.0 + row * k as f32, SIDE, row);
                start_row(ui, look, home, k, start, at, thumb, &mut shown);
            }
        }
        Some(i) => {
            let (all, _) = ui.allocate_exact_size(vec2(width, HERO_NARROW), Sense::hover());
            hero_card(ui, look, home, state, i, now, all, pictures, &mut shown);
            ui.add_space(22.0);
            start_grid(ui, look, home, width, &mut shown);
        }
        None => start_tiles(ui, look, home, width, &mut shown),
    }
    ui.add_space(24.0);
    recents(
        ui, look, home, state, hero, now, width, pictures, &mut shown,
    );
    shown
}

// --- The last document ------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn hero_card(
    ui: &mut Ui,
    look: &Look,
    home: &Home,
    state: &State,
    index: usize,
    now: f64,
    card: Rect,
    pictures: &mut Pictures,
    shown: &mut Shown,
) {
    let p = &look.palette;
    let w = home.words;
    let Some(path) = home.recent.get(index) else {
        return;
    };
    let radius = CornerRadius::same(HERO_RADIUS);
    ui.painter()
        .rect_filled(card, radius, color(p.accent_subtle));
    let flow = Flow::new(card, home.rtl);
    // The picture: one taller than the card rises from its bottom edge, one that fits is centred.
    let mut text_x = 32.0;
    if card.width() >= 520.0 {
        let picture = pictures(ui.ctx(), path, true).filter(|(_, s)| s.x > 0.0 && s.y > 0.0);
        let aspect = picture.map_or(home.shape.aspect(), |(_, s)| s.x / s.y);
        let paper_w = home.shape.hero().min(card.width() * 0.45);
        // A page's picture is as narrow as its card is low, or only its margin would show.
        let paper_w = if home.shape == Shape::Page {
            paper_w.min(card.height() * 0.83)
        } else {
            paper_w
        };
        let paper_h = paper_w / aspect.clamp(0.2, 5.0);
        let room = card.height() - 26.0;
        let (y, h, corner) = if paper_h > room - 26.0 {
            let top = CornerRadius {
                nw: 6,
                ne: 6,
                sw: 0,
                se: 0,
            };
            (26.0, room, top)
        } else {
            (
                (card.height() - paper_h) / 2.0,
                paper_h,
                CornerRadius::same(6),
            )
        };
        // A page wider than it is tall enough for the room shows down to its own end.
        let h = h.min(paper_h);
        let paper = flow.rect(28.0, y, paper_w, h);
        let painter = ui.painter().with_clip_rect(card.intersect(ui.clip_rect()));
        painter.add(shadow(p.elevation_raised).as_shape(paper, corner));
        match picture {
            Some((id, _)) => {
                let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, (h / paper_h).min(1.0)));
                textured(&painter, paper, corner, id, uv);
            }
            None => {
                painter.rect_filled(paper, corner, color(p.surface_raised));
                glyph(
                    &painter,
                    paper.center(),
                    44.0,
                    "file-text",
                    color(p.accent_text).gamma_multiply(0.35),
                );
            }
        }
        // The picture opens the document too; the button beside it is the one with a name.
        let id = ui.scope_id().with("ndl_home_hero");
        if ui
            .interact(paper, id, Sense::CLICK)
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            shown.act = Some(Act::Open(index));
        }
        text_x = 28.0 + paper_w + 32.0;
    }
    let room = (card.width() - text_x - 28.0).max(80.0);
    let (name, folder) = split(path);
    let painter = ui.painter().clone();
    let eyebrow = Text::new(w.resume, look.bold_font(13.0), color(p.accent_text));
    let eyebrow = eyebrow.layout(&painter, room, 2);
    let title = Text::new(
        &(home.isolate)(stem(name)),
        look.bold_font(28.0),
        color(p.text_primary),
    );
    let title = title.layout(&painter, room, 2);
    let place = office::tail_that_fits(&painter, &folder, &look.font(14.0), room);
    let place = Text::new(
        &(home.isolate)(&place),
        look.font(14.0),
        color(p.text_secondary),
    );
    let place = place.layout(&painter, room, 1);
    let edited = match state.facts.get(path) {
        Some(Fact::There {
            modified: Some(at), ..
        }) => w.edited.replace("{when}", &lower_first(&age(w, now - at))),
        _ => String::new(),
    };
    let edited = Text::new(&edited, look.font(14.0), color(p.text_secondary));
    let edited = edited.layout(&painter, room, 1);
    let about = [name, folder.as_str(), edited.text()].map(str::trim);
    let about: Vec<&str> = about.into_iter().filter(|t| !t.is_empty()).collect();
    ui.interact(card, ui.scope_id().with("ndl_home_card"), Sense::hover())
        .widget_info(|| WidgetInfo::labeled(Role::Label, true, about.join(", ")));
    let parts = [(eyebrow, 6.0), (title, 10.0), (place, 3.0), (edited, 24.0)];
    let text: f32 = parts.iter().map(|(g, gap)| g.size().y + gap).sum();
    let mut y = ((card.height() - text - office_file::BUTTON_HEIGHT) / 2.0).max(16.0);
    for (galley, gap) in parts {
        let size = galley.size();
        let at = flow.rect(text_x, y, size.x, size.y).min;
        painter.galley(at, galley, color(p.text_primary));
        y += size.y + gap;
    }
    let buttons = flow.rect(text_x, y, room, office_file::BUTTON_HEIGHT);
    let layout = if home.rtl {
        egui::Layout::right_to_left(egui::Align::Center)
    } else {
        egui::Layout::left_to_right(egui::Align::Center)
    };
    let mut row = on_top(ui, "ndl_home_buttons", buttons, layout);
    row.spacing_mut().item_spacing.x = 8.0;
    if office_file::button(&mut row, look, "", w.open, ButtonKind::Primary, true).clicked() {
        shown.act = Some(Act::Open(index));
    }
    if office_file::button(&mut row, look, "", w.copy, ButtonKind::OnTint, true).clicked() {
        shown.act = Some(Act::OpenCopy(index));
    }
}

/// A place for widgets inside something already laid out. `Ui::put` and `Ui::scope_builder` would
/// take the page back up to where the widget ends.
fn on_top(ui: &mut Ui, id: &str, at: Rect, layout: egui::Layout) -> Ui {
    ui.new_child(UiBuilder::new().id_salt(id).max_rect(at).layout(layout))
}

// --- New --------------------------------------------------------------------------------------

/// "New" and the link to every template, on the first 30 points of `flow`.
fn new_heading(ui: &mut Ui, look: &Look, home: &Home, flow: &Flow, shown: &mut Shown) {
    let p = &look.palette;
    heading(ui, look, flow, 11.0, home.words.new);
    let galley = Text::new(
        home.words.templates,
        look.bold_font(13.5),
        color(p.accent_text),
    );
    let galley = galley.layout(ui.painter(), 200.0, 1);
    let width = galley.size().x + 6.0 + 14.0;
    let end = flow.width();
    let hit = flow.rect(end - width - 6.0, -2.0, width + 10.0, 26.0);
    let resp = ui
        .interact(
            hit,
            ui.scope_id().with("ndl_home_templates"),
            Sense::click(),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    resp.widget_info(|| WidgetInfo::labeled(Role::Link, true, home.words.templates));
    if resp.hovered() {
        ui.painter()
            .rect_filled(hit, component::CONTROL_RADIUS, color(p.control_bg_hover));
    }
    focus_ring(ui, look, &resp, hit, component::CONTROL_RADIUS);
    let size = galley.size();
    let at = flow
        .rect(end - width, 11.0 - size.y / 2.0, size.x, size.y)
        .min;
    let ink = color(p.accent_text);
    ui.painter().galley(at, galley, ink);
    let arrow = if home.rtl {
        "arrow-left"
    } else {
        "arrow-right"
    };
    let at = flow.rect(end - 14.0, 4.0, 14.0, 14.0).center();
    glyph(ui.painter(), at, 14.0, arrow, ink);
    if resp.clicked() {
        shown.act = Some(Act::Templates);
    }
}

/// One way to start as a row: its small picture, its name and what it is for.
#[allow(clippy::too_many_arguments)]
fn start_row(
    ui: &mut Ui,
    look: &Look,
    home: &Home,
    index: usize,
    start: &Start,
    row: Rect,
    thumb: Vec2,
    shown: &mut Shown,
) {
    let p = &look.palette;
    let id = ui.scope_id().with(("ndl_home_start", index));
    let resp = ui.interact(row, id, Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, start.name));
    let over = row.expand2(vec2(8.0, -1.0));
    if resp.hovered() {
        ui.painter()
            .rect_filled(over, component::CONTROL_RADIUS, color(p.control_bg_hover));
    }
    focus_ring(ui, look, &resp, over, component::CONTROL_RADIUS);
    let flow = Flow::new(row, home.rtl);
    let picture = flow.rect(0.0, (row.height() - thumb.y) / 2.0, thumb.x, thumb.y);
    let under = if resp.hovered() {
        p.control_bg_hover
    } else {
        p.surface_raised
    };
    start_picture(ui.painter(), look, start, picture, color(under));
    let x = thumb.x + 14.0;
    let room = row.width() - x;
    let name = Text::new(start.name, look.bold_font(13.5), color(p.text_primary));
    let name = name.layout(ui.painter(), room, 1);
    let detail = Text::new(start.detail, look.font(12.0), color(p.text_secondary));
    let detail = detail.layout(ui.painter(), room, 2);
    let gap = if start.detail.is_empty() {
        0.0
    } else {
        1.0 + detail.size().y
    };
    let mut y = (row.height() - name.size().y - gap) / 2.0;
    for galley in [name, detail] {
        let size = galley.size();
        let at = flow.rect(x, y, size.x, size.y).min;
        ui.painter().galley(at, galley, color(p.text_primary));
        y += size.y + 1.0;
    }
    if resp.clicked() {
        shown.act = Some(Act::Start(index));
    }
}

/// The ways to start under the card, in as many columns as fit.
fn start_grid(ui: &mut Ui, look: &Look, home: &Home, width: f32, shown: &mut Shown) {
    let (thumb, row) = home.shape.start();
    let columns = ((width / 260.0).floor() as usize).clamp(1, home.starts.len().max(1));
    let cell = width / columns as f32;
    let lines = home.starts.len().div_ceil(columns);
    let height = 34.0 + row * lines as f32;
    let (all, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let flow = Flow::new(all, home.rtl);
    new_heading(ui, look, home, &flow, shown);
    for (k, start) in home.starts.iter().enumerate() {
        let (x, y) = (
            (k % columns) as f32 * cell,
            (k / columns) as f32 * row + 34.0,
        );
        let at = flow.rect(x, y, cell - 16.0, row);
        start_row(ui, look, home, k, start, at, thumb, shown);
    }
}

/// The ways to start as large tiles: the page of a person with nothing to go back to.
fn start_tiles(ui: &mut Ui, look: &Look, home: &Home, width: f32, shown: &mut Shown) {
    let p = &look.palette;
    const GAP: f32 = 16.0;
    let count = home.starts.len().max(1);
    let columns = (((width + GAP) / (190.0 + GAP)).floor() as usize).clamp(1, count);
    let tile = ((width + GAP) / columns as f32 - GAP).min(300.0);
    let stage = 176.0;
    let height = stage + 58.0;
    let lines = home.starts.len().div_ceil(columns);
    let total = 40.0 + lines as f32 * (height + 10.0);
    let (all, _) = ui.allocate_exact_size(vec2(width, total), Sense::hover());
    let flow = Flow::new(all, home.rtl);
    new_heading(ui, look, home, &flow, shown);
    for (k, start) in home.starts.iter().enumerate() {
        let x = (k % columns) as f32 * (tile + GAP);
        let y = 40.0 + (k / columns) as f32 * (height + 10.0);
        let at = flow.rect(x, y, tile, height);
        let resp = ui.interact(at, ui.scope_id().with(("ndl_home_tile", k)), Sense::click());
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, start.name));
        let card = Rect::from_min_size(at.min, vec2(tile, stage));
        let radius = f32::from(HERO_RADIUS) - 4.0;
        let fill = if resp.hovered() {
            p.control_bg_hover
        } else if start.draw.is_none() {
            p.accent_subtle
        } else {
            field_fill(p)
        };
        ui.painter().rect_filled(card, radius, color(fill));
        focus_ring(ui, look, &resp, card, radius);
        match start.draw {
            None => glyph(
                ui.painter(),
                card.center(),
                30.0,
                "plus",
                color(p.accent_text),
            ),
            Some(_) => {
                let (thumb, _) = home.shape.start();
                let scale = ((stage - 36.0) / thumb.y).min((tile - 36.0) / thumb.x);
                let paper = Rect::from_center_size(card.center(), thumb * scale);
                let corner = CornerRadius::same(4);
                ui.painter()
                    .add(shadow(p.elevation_raised).as_shape(paper, corner));
                start_picture(ui.painter(), look, start, paper, color(fill));
            }
        }
        let cell = Flow::new(at, home.rtl);
        let mut y = stage + 10.0;
        for (text, font, ink, rows) in [
            (start.name, look.bold_font(13.5), p.text_primary, 1),
            (start.detail, look.font(12.0), p.text_secondary, 1),
        ] {
            let galley = Text::new(text, font, color(ink)).layout(ui.painter(), tile - 4.0, rows);
            let size = galley.size();
            let at = cell.rect(2.0, y, size.x, size.y).min;
            ui.painter().galley(at, galley, color(ink));
            y += size.y + 2.0;
        }
        if resp.clicked() {
            shown.act = Some(Act::Start(k));
        }
    }
}

/// The small picture of a way to start: what the app draws, or a plus on the accent's tint.
/// The small picture of a way to start, on the colour `under`.
fn start_picture(painter: &Painter, look: &Look, start: &Start, at: Rect, under: Color32) {
    let p = &look.palette;
    match start.draw {
        Some(draw) => {
            painter.rect_filled(at, 4.0, Color32::WHITE);
            draw(
                &painter.with_clip_rect(at.intersect(painter.clip_rect())),
                at,
            );
            // The app paints to the edges: its corners are rounded here.
            round_corners(painter, at, 4.0, under);
            painter.rect_stroke(
                at,
                4.0,
                Stroke::new(1.0, color(p.border_subtle)),
                StrokeKind::Outside,
            );
        }
        None => {
            painter.rect_filled(at, 6.0, color(p.accent_subtle));
            glyph(painter, at.center(), 16.0, "plus", color(p.accent_text));
        }
    }
}

/// Covers what lies outside `rect`'s rounded corners with the colour behind it.
fn round_corners(painter: &Painter, rect: Rect, radius: f32, under: Color32) {
    const STEPS: u32 = 6;
    let mut mesh = egui::Mesh::default();
    for (corner, sx, sy) in [
        (rect.left_top(), 1.0, 1.0),
        (rect.right_top(), -1.0, 1.0),
        (rect.right_bottom(), -1.0, -1.0),
        (rect.left_bottom(), 1.0, -1.0),
    ] {
        let first = mesh.vertices.len() as u32;
        mesh.colored_vertex(corner, under);
        for step in 0..=STEPS {
            let (sin, cos) = (std::f32::consts::FRAC_PI_2 * step as f32 / STEPS as f32).sin_cos();
            let at = corner + vec2(sx * radius * (1.0 - cos), sy * radius * (1.0 - sin));
            mesh.colored_vertex(at, under);
        }
        for step in 1..=STEPS {
            mesh.add_triangle(first, first + step, first + step + 1);
        }
    }
    painter.add(mesh);
}

// --- Recent -----------------------------------------------------------------------------------

/// The columns that fit, as distances from the row's start: folder, date, and the width of the row.
struct Columns {
    name: f32,
    folder: Option<f32>,
    when: Option<f32>,
    size: Option<f32>,
    width: f32,
}

impl Columns {
    fn new(shape: Shape, width: f32) -> Self {
        let name = shape.row().x + 18.0;
        let size = (width >= 560.0).then_some(width - 90.0);
        let when =
            (width >= 420.0).then(|| size.unwrap_or(width) - (width * 0.18).clamp(120.0, 190.0));
        // With no room for a folder column the folder goes under the name.
        let folder = when
            .filter(|_| width >= 720.0)
            .map(|end| name + (end - name) * 0.56);
        Columns {
            name,
            folder,
            when,
            size,
            width,
        }
    }

    /// Where the name has to end.
    fn name_end(&self) -> f32 {
        self.folder.or(self.when).unwrap_or(self.width) - 16.0
    }
}

#[allow(clippy::too_many_arguments)]
fn recents(
    ui: &mut Ui,
    look: &Look,
    home: &Home,
    state: &mut State,
    hero: Option<usize>,
    now: f64,
    width: f32,
    pictures: &mut Pictures,
    shown: &mut Shown,
) {
    let p = &look.palette;
    let w = home.words;
    toolbar(ui, look, home, state, width);
    if !home.note.is_empty() {
        ui.add_space(8.0);
        ui.label(
            egui::RichText::new(home.note)
                .font(look.font(13.0))
                .color(color(p.status_danger_fg)),
        );
    }
    ui.add_space(8.0);
    let filtered = state.period != Period::All || !state.query.trim().is_empty();
    // The large document is not repeated under itself, but a search finds it.
    let skip = hero.filter(|_| !filtered && home.recent.len() > 1);
    let rows: Vec<Row> = rows(home, state, now)
        .into_iter()
        .filter(|r| Some(r.index) != skip)
        .collect();
    if rows.is_empty() {
        ui.add_space(8.0);
        let text = if home.recent.is_empty() {
            w.none
        } else {
            w.no_match
        };
        let (line, _) = ui.allocate_exact_size(vec2(width, 24.0), Sense::hover());
        let galley = Text::new(text, look.font(13.5), color(p.text_secondary));
        let galley = galley.layout(ui.painter(), width, 1);
        let flow = Flow::new(line, home.rtl);
        said(ui, &flow, 12.0, galley, color(p.text_secondary), text);
        return;
    }
    let columns = Columns::new(home.shape, width);
    ui.add_space(6.0);
    let (head, _) = ui.allocate_exact_size(vec2(width, 28.0), Sense::hover());
    let flow = Flow::new(head, home.rtl);
    let ink = color(p.text_secondary);
    let label = |x: f32, text: &str, end: bool| {
        let galley = Text::new(text, look.font(12.0), ink).layout(ui.painter(), 200.0, 1);
        let size = galley.size();
        let x = if end { x - size.x } else { x };
        let at = flow.rect(x, 13.0 - size.y / 2.0, size.x, size.y).min;
        ui.painter().galley(at, galley, ink);
    };
    label(columns.name, w.name, false);
    if let Some(x) = columns.folder {
        label(x, w.folder, false);
    }
    if let Some(x) = columns.when {
        label(x, w.modified, false);
    }
    if columns.size.is_some() {
        label(width, w.size, true);
    }
    for row in rows {
        recent_row(ui, look, home, &row, &columns, pictures, shown);
    }
}

/// "Recent", the period filter and the search field: on one line, or two when they don't fit.
fn toolbar(ui: &mut Ui, look: &Look, home: &Home, state: &mut State, width: f32) {
    let p = &look.palette;
    let w = home.words;
    if home.recent.is_empty() {
        let (line, _) = ui.allocate_exact_size(vec2(width, 24.0), Sense::hover());
        heading(ui, look, &Flow::new(line, home.rtl), 12.0, w.recent);
        return;
    }
    let chips = [
        (Period::All, w.all),
        (Period::Week, w.week),
        (Period::Month, w.month),
    ];
    // Bold is the wider of the two, so a chip keeps its place when it is chosen.
    let wide = |text: &str| {
        let galley = Text::new(text, look.bold_font(13.0), Color32::WHITE);
        galley.layout(ui.painter(), 240.0, 1).size().x + 26.0
    };
    let widths = chips.map(|(_, text)| wide(text));
    let title = Text::new(w.recent, look.bold_font(16.0), Color32::WHITE);
    let title = title.layout(ui.painter(), width, 1).size().x + 20.0;
    // The chips follow the title, on as many lines as they need.
    let (mut x, mut y) = (title, 0.0);
    let places = widths.map(|chip| {
        if x + chip > width && x > 0.0 {
            (x, y) = (0.0, y + 34.0);
        }
        let place = (x, y);
        x += chip + 4.0;
        place
    });
    let left = x + 4.0;
    let one_line = y == 0.0 && left + 16.0 + 180.0 <= width;
    let height = if one_line { 34.0 } else { y + 76.0 };
    let (all, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let flow = Flow::new(all, home.rtl);
    heading(ui, look, &flow, 17.0, w.recent);
    for (((period, text), chip), (x, y)) in chips.into_iter().zip(widths).zip(places) {
        let at = flow.rect(x, y + 3.0, chip.min(width), 28.0);
        let on = state.period == period;
        let resp = ui.interact(
            at,
            ui.scope_id().with(("ndl_home_period", text)),
            Sense::click(),
        );
        resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, on, text));
        let (fill, ink, font) = if on {
            (Some(p.accent_subtle), p.accent_text, look.bold_font(13.0))
        } else if resp.hovered() {
            (Some(p.control_bg_hover), p.text_primary, look.font(13.0))
        } else {
            (None, p.text_secondary, look.font(13.0))
        };
        if let Some(fill) = fill {
            ui.painter().rect_filled(at, 14.0, color(fill));
        }
        focus_ring(ui, look, &resp, at, 14.0);
        ui.painter()
            .text(at.center(), Align2::CENTER_CENTER, text, font, color(ink));
        if resp.clicked() {
            state.period = period;
        }
    }
    let field = if one_line {
        let field_w = SEARCH.min(width - left - 16.0);
        flow.rect(width - field_w, 0.0, field_w, 34.0)
    } else {
        flow.rect(0.0, y + 42.0, width, 34.0)
    };
    search(ui, look, home, field, &mut state.query);
}

fn search(ui: &mut Ui, look: &Look, home: &Home, field: Rect, query: &mut String) {
    let p = &look.palette;
    ui.painter()
        .rect_filled(field, field.height() / 2.0, color(field_fill(p)));
    let flow = Flow::new(field, home.rtl);
    let mark = flow.rect(13.0, 9.5, 15.0, 15.0).center();
    glyph(ui.painter(), mark, 15.0, "search", color(p.text_secondary));
    let clear = !query.is_empty();
    let end = if clear { 34.0 } else { 14.0 };
    let text = flow.rect(37.0, 0.0, field.width() - 37.0 - end, field.height());
    let edit = egui::TextEdit::singleline(query)
        .frame(egui::Frame::NONE)
        .font(look.font(13.5))
        .text_color(color(p.text_primary))
        .hint_text(egui::RichText::new(home.words.search).color(color(p.text_secondary)))
        .align(if home.rtl {
            Align2::RIGHT_CENTER
        } else {
            Align2::LEFT_CENTER
        })
        .desired_width(text.width());
    let layout = egui::Layout::centered_and_justified(egui::Direction::TopDown);
    let resp = on_top(ui, "ndl_home_search", text, layout).add(edit);
    ui.ctx()
        .accesskit_node_builder(resp.id, |node| node.set_label(home.words.search));
    focus_ring(ui, look, &resp, field, field.height() / 2.0);
    if clear {
        let at = flow.rect(field.width() - 30.0, 5.0, 24.0, 24.0);
        let clear = ui.interact(at, ui.scope_id().with("ndl_home_clear"), Sense::click());
        clear.widget_info(|| WidgetInfo::labeled(Role::Button, true, "×"));
        let ink = if clear.hovered() {
            p.text_primary
        } else {
            p.text_secondary
        };
        glyph(ui.painter(), at.center(), 12.0, "close", color(ink));
        if clear.clicked() || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)))
        {
            query.clear();
        }
    }
}

fn recent_row(
    ui: &mut Ui,
    look: &Look,
    home: &Home,
    row: &Row,
    columns: &Columns,
    pictures: &mut Pictures,
    shown: &mut Shown,
) {
    let p = &look.palette;
    let (rect, resp) = ui.allocate_exact_size(vec2(columns.width, ROW), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, &row.label));
    let flow = Flow::new(rect, home.rtl);
    // In the page's margin, past the row's end, so a tap on the row can't remove it.
    let cross = flow.rect(columns.width + 2.0, 17.0, REMOVE - 2.0, 26.0);
    let remove = ui.interact(
        cross,
        ui.scope_id().with(("ndl_home_remove", row.index)),
        Sense::click(),
    );
    remove.widget_info(|| WidgetInfo::labeled(Role::Button, true, home.words.remove));
    if remove.clicked() {
        shown.act = Some(Act::Remove(row.index));
    } else if resp.clicked() {
        shown.act = Some(Act::Open(row.index));
    }
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let near = resp.hovered() || resp.has_focus() || remove.hovered() || remove.has_focus();
        let over = Rect::from_min_max(rect.min - vec2(8.0, -1.0), rect.max + vec2(8.0, 0.0));
        let line = color(p.border_subtle);
        painter.hline(rect.x_range(), rect.top(), Stroke::new(1.0, line));
        if resp.hovered() {
            painter.rect_filled(over, component::CONTROL_RADIUS, color(p.control_bg_hover));
        }
        focus_ring(ui, look, &resp, over, component::CONTROL_RADIUS);
        focus_ring(ui, look, &remove, cross, component::CONTROL_RADIUS);
        if remove.hovered() {
            painter.rect_filled(cross, component::CONTROL_RADIUS, color(p.control_bg_hover));
        }
        if near {
            let ink = if remove.hovered() {
                p.text_primary
            } else {
                p.text_secondary
            };
            glyph(painter, cross.center(), 12.0, "close", color(ink));
        }
        let small = home.shape.row();
        let at = flow.rect(0.0, (ROW - small.y) / 2.0, small.x, small.y);
        let path = home.recent.get(row.index).map_or("", String::as_str);
        let picture = if row.gone {
            None
        } else {
            pictures(ui.ctx(), path, false)
        };
        match picture.filter(|(_, s)| s.x > 0.0 && s.y > 0.0) {
            Some((id, size)) => {
                // Filled from the top: the start of a document says more than its shape.
                let (have, want) = (size.x / size.y, at.width() / at.height());
                let uv = if have > want {
                    let cut = (1.0 - want / have) / 2.0;
                    Rect::from_min_max(pos2(cut, 0.0), pos2(1.0 - cut, 1.0))
                } else {
                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, have / want))
                };
                textured(ui.painter(), at, CornerRadius::same(4), id, uv);
                let edge = Stroke::new(1.0, line);
                ui.painter().rect_stroke(at, 4.0, edge, StrokeKind::Outside);
            }
            None => {
                let ink = if row.gone {
                    p.text_disabled
                } else {
                    p.accent_text
                };
                ui.painter().rect_filled(at, 4.0, color(field_fill(p)));
                glyph(ui.painter(), at.center(), 20.0, "file-text", color(ink));
            }
        }
        let painter = ui.painter();
        let put = |x: f32, y: f32, text: &str, font: FontId, ink: Color32, room: f32, end: bool| {
            let galley = Text::new(text, font, ink).layout(painter, room.max(0.0), 1);
            let size = galley.size();
            let x = if end { x - size.x } else { x };
            let at = flow.rect(x, y - size.y / 2.0, size.x, size.y).min;
            painter.galley(at, galley, ink);
        };
        let dim = color(p.text_secondary);
        let ink = if row.gone { dim } else { color(p.text_primary) };
        let room = columns.name_end() - columns.name;
        let middle = ROW / 2.0;
        let place = |room: f32, font: &FontId| {
            (home.isolate)(&office::tail_that_fits(painter, &row.folder, font, room))
        };
        // Cut before it is set apart, so the ellipsis follows the name's last letter whichever
        // way it reads.
        let title = (home.isolate)(&head_that_fits(painter, &row.title, &look.font(14.0), room));
        match columns.folder {
            Some(x) => {
                put(
                    columns.name,
                    middle,
                    &title,
                    look.font(14.0),
                    ink,
                    room,
                    false,
                );
                let room = columns.when.unwrap_or(columns.width) - x - 16.0;
                let folder = place(room, &look.font(13.5));
                put(x, middle, &folder, look.font(13.5), dim, room, false);
            }
            None => {
                put(
                    columns.name,
                    middle - 9.0,
                    &title,
                    look.font(14.0),
                    ink,
                    room,
                    false,
                );
                let folder = place(room, &look.font(12.0));
                put(
                    columns.name,
                    middle + 10.0,
                    &folder,
                    look.font(12.0),
                    dim,
                    room,
                    false,
                );
            }
        }
        if let Some(x) = columns.when {
            let room = columns.size.unwrap_or(columns.width) - x - 8.0;
            put(x, middle, &row.when, look.font(13.5), dim, room, false);
        }
        if let Some(x) = columns.size {
            let room = columns.width - x;
            put(
                columns.width,
                middle,
                &row.size,
                look.font(13.5),
                dim,
                room,
                true,
            );
        }
    }
    shown.rows.push((row.index, resp));
}

/// The recent files the filter and the search keep, in words.
fn rows(home: &Home, state: &State, now: f64) -> Vec<Row> {
    const DAY: f64 = 86_400.0;
    let query = state.query.trim().to_lowercase();
    let names: Vec<&str> = home.recent.iter().map(|p| split(p).0).collect();
    let mut out = Vec::new();
    for (index, path) in home.recent.iter().enumerate() {
        let (name, folder) = split(path);
        if !query.is_empty()
            && !name.to_lowercase().contains(&query)
            && !folder.to_lowercase().contains(&query)
        {
            continue;
        }
        let fact = state.facts.get(path);
        let old = match fact {
            Some(Fact::There {
                modified: Some(at), ..
            }) => Some(now - at),
            _ => None,
        };
        let limit = match state.period {
            Period::All => None,
            Period::Week => Some(7.0 * DAY),
            Period::Month => Some(30.0 * DAY),
        };
        if limit.is_some_and(|limit| old.is_none_or(|old| old >= limit)) {
            continue;
        }
        // The extension only where two files would read the same without it.
        let title = stem(name);
        let twin = names
            .iter()
            .enumerate()
            .any(|(i, n)| i != index && stem(n) == title);
        let (when, size) = match fact {
            Some(Fact::Gone) => (home.words.missing.to_string(), String::new()),
            Some(Fact::There { bytes, .. }) => (
                old.map_or_else(String::new, |old| upper_first(&age(home.words, old))),
                size_text(bytes, home.words.decimal),
            ),
            None => (String::new(), String::new()),
        };
        out.push(Row {
            index,
            title: if twin { name } else { title }.to_string(),
            folder,
            when,
            size,
            gone: fact == Some(Fact::Gone),
            // Files of one name are told apart by their path, as on screen by their folder.
            label: if names.iter().filter(|n| **n == name).count() > 1 {
                format!("{name}, {path}")
            } else {
                name.to_string()
            },
        });
    }
    out
}

// --- Words ------------------------------------------------------------------------------------

/// The name of a file and its folder in words. Nothing is read from the disk.
fn split(path: &str) -> (&str, String) {
    // Windows paths have either separator, others only the slash.
    let is_separator = |c: char| c == '/' || (cfg!(windows) && c == '\\');
    let (folder, name) = path.rsplit_once(is_separator).unwrap_or(("", path));
    let variable = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    let home = std::env::var(variable).unwrap_or_default();
    (
        name,
        folder_words(folder, home.trim_end_matches(is_separator)),
    )
}

/// `folder` as the person knows it: under their own folder, its parts from there ("Documents /
/// Letters"); elsewhere, the path as it is.
fn folder_words(folder: &str, home: &str) -> String {
    let separator = |c: char| c == '/' || c == '\\';
    let inside = (!home.is_empty())
        .then(|| folder.strip_prefix(home))
        .flatten()
        .filter(|rest| rest.is_empty() || rest.starts_with(separator));
    match inside {
        Some("") => home.rsplit(separator).next().unwrap_or(home).to_string(),
        Some(rest) => {
            let parts: Vec<&str> = rest.split(separator).filter(|p| !p.is_empty()).collect();
            parts.join(" / ")
        }
        None => folder.to_string(),
    }
}

/// A file name without its extension; one that starts with a dot keeps it all.
fn stem(name: &str) -> &str {
    match name.rsplit_once('.') {
        Some((stem, ext))
            if !stem.is_empty() && !ext.is_empty() && ext.len() <= 6 && !ext.contains(' ') =>
        {
            stem
        }
        _ => name,
    }
}

/// As much of the start of `text` as fits in `width`, then "…".
fn head_that_fits(painter: &Painter, text: &str, font: &FontId, width: f32) -> String {
    let fits = |text: &str| {
        let ink = Color32::WHITE;
        painter
            .layout_no_wrap(text.to_string(), font.clone(), ink)
            .size()
            .x
            <= width
    };
    if fits(text) {
        return text.to_string();
    }
    let ends: Vec<usize> = text.char_indices().map(|(i, _)| i).collect();
    let cut = |end: usize| format!("{}…", text.get(..end).unwrap_or_default().trim_end());
    let kept = ends.partition_point(|&end| fits(&cut(end)));
    cut(ends.get(kept.saturating_sub(1)).copied().unwrap_or(0))
}

/// How long ago, in words. The clock's time zone isn't known here, so the list tells ages rather
/// than dates, which could be a day out. From two days on the counts are never one, so each
/// language needs one form of "days", "weeks", "months" and "years".
pub fn age(w: &Words, seconds: f64) -> String {
    const DAY: f64 = 86_400.0;
    let s = if seconds.is_finite() {
        seconds.max(0.0)
    } else {
        0.0
    };
    let counted = |text: &str, n: f64| text.replace("{n}", &format!("{}", n.floor() as u64));
    if s < 60.0 {
        w.now.to_string()
    } else if s < 3600.0 {
        counted(w.minutes, s / 60.0)
    } else if s < DAY {
        counted(w.hours, s / 3600.0)
    } else if s < 2.0 * DAY {
        w.yesterday.to_string()
    } else if s < 14.0 * DAY {
        counted(w.days, s / DAY)
    } else if s < 61.0 * DAY {
        counted(w.weeks, s / (7.0 * DAY))
    } else if s < 731.0 * DAY {
        counted(w.months, s / (30.44 * DAY))
    } else {
        counted(w.years, s / (365.25 * DAY))
    }
}

/// A file's size, in the units its folder shows it in: "48 KB", "1.2 MB".
pub fn size_text(bytes: u64, decimal: char) -> String {
    let mut value = bytes as f64;
    let mut unit = "B";
    for next in ["KB", "MB", "GB", "TB"] {
        if value < 1000.0 {
            break;
        }
        value /= 1000.0;
        unit = next;
    }
    let text = if value < 10.0 && matches!(unit, "MB" | "GB" | "TB") {
        format!("{value:.1}")
    } else {
        format!("{value:.0}")
    };
    format!("{} {unit}", text.replace('.', &decimal.to_string()))
}

/// The first letter small, for an age inside a sentence.
fn lower_first(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map_or_else(String::new, |c| c.to_lowercase().chain(chars).collect())
}

/// The first letter capital, for an age on its own. Georgian text has no capitals to start with.
fn upper_first(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(c) if !('\u{10D0}'..='\u{10FF}').contains(&c) => {
            c.to_uppercase().chain(chars).collect()
        }
        _ => text.to_string(),
    }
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

// --- Drawing ----------------------------------------------------------------------------------

/// A rectangle measured from the side reading starts from.
struct Flow {
    rect: Rect,
    rtl: bool,
}

impl Flow {
    fn new(rect: Rect, rtl: bool) -> Self {
        Flow { rect, rtl }
    }

    fn width(&self) -> f32 {
        self.rect.width()
    }

    /// The part of it `x` points from the reading side and `y` from the top.
    fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        let left = if self.rtl {
            self.rect.right() - x - w
        } else {
            self.rect.left() + x
        };
        Rect::from_min_size(pos2(left, self.rect.top() + y), vec2(w, h))
    }
}

/// Text to be fitted in a width and a number of lines, with an ellipsis for the rest.
struct Text(LayoutJob);

impl Text {
    fn new(text: &str, font: FontId, ink: Color32) -> Self {
        Text(LayoutJob::simple(
            text.to_string(),
            font,
            ink,
            f32::INFINITY,
        ))
    }

    fn layout(mut self, painter: &Painter, room: f32, rows: usize) -> std::sync::Arc<egui::Galley> {
        self.0.wrap = TextWrapping {
            max_width: room,
            max_rows: rows,
            break_anywhere: rows == 1,
            ..Default::default()
        };
        painter.layout_job(self.0)
    }
}

/// A 16 pt bold heading at the start of `flow`, centred on `middle`.
fn heading(ui: &Ui, look: &Look, flow: &Flow, middle: f32, text: &str) {
    let ink = color(look.palette.text_primary);
    let galley = Text::new(text, look.bold_font(16.0), ink).layout(ui.painter(), flow.width(), 1);
    said(ui, flow, middle, galley, ink, text);
}

/// Text on its own at the start of `flow`, which a screen reader finds as a label.
fn said(
    ui: &Ui,
    flow: &Flow,
    middle: f32,
    galley: std::sync::Arc<egui::Galley>,
    ink: Color32,
    text: &str,
) {
    let size = galley.size();
    let at = flow.rect(0.0, middle - size.y / 2.0, size.x, size.y);
    ui.interact(
        at,
        ui.scope_id().with(("ndl_home_text", text)),
        Sense::hover(),
    )
    .widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
    ui.painter().galley(at.min, galley, ink);
}

fn glyph(painter: &Painter, center: egui::Pos2, side: f32, name: &str, ink: Color32) {
    if let Some(icon) = icons::get(name) {
        let at = Rect::from_center_size(center, vec2(side, side));
        icons::paint(painter, at, icon, icons::Style::bold(ink));
    }
}

fn textured(painter: &Painter, at: Rect, corner: CornerRadius, id: TextureId, uv: Rect) {
    painter.add(egui::epaint::RectShape::filled(at, corner, Color32::WHITE).with_texture(id, uv));
}

fn focus_ring(ui: &Ui, look: &Look, resp: &Response, at: Rect, radius: f32) {
    if resp.has_focus() {
        ui.painter().rect_stroke(
            at,
            radius,
            Stroke::new(2.0, color(look.palette.border_focus)),
            StrokeKind::Inside,
        );
    }
}

#[cfg(test)]
mod tests;
