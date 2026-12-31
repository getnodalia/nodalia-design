//! The pieces shared by the Nodalia engineering apps (Torno, Vortia, Forja), so the three read as
//! one suite: one typeface and type scale, one shell layout, and the panel parts every one of
//! them draws (islands, panel headers, property rows, tree rows, the ribbon).
//!
//! The specification is `docs/suites/engineering.md`. The module only draws: each app supplies
//! its labels, icons and values and acts on the responses by running its own commands.
//!
//! ```no_run
//! # fn draw(ctx: &egui::Context, ui: &mut egui::Ui) {
//! use nodalia_theme::engineering::{self as eng, Look};
//! use nodalia_theme::{Accent, Mode};
//!
//! eng::install_fonts(ctx); // once, at start-up
//! let look = Look::new(Mode::Dark.palette_with(Accent::Torno));
//! eng::island(&look).show(ui, |ui| {
//!     eng::panel_header(ui, &look, "Properties", |_| {});
//!     eng::properties(ui, "selection", |ui| {
//!         eng::property(ui, &look, "Length", |ui| eng::value(ui, &look, "12.500 mm"));
//!     });
//! });
//! # }
//! ```

pub mod chart;
pub mod density;
pub mod home;
pub mod menu;
pub mod mode;
pub mod preferences;
pub mod ribbon_fit;
pub mod sections;
pub mod semantic;
pub mod split;
pub mod steps;
pub mod workspace;

use std::sync::Arc;

use egui::{
    pos2, vec2, Align2, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame, Margin,
    Rect, Response, RichText, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo,
};

pub use split::{
    ribbon_group_more, ribbon_small_split_tool, ribbon_split_tool, GroupOut, SplitOut, SplitTool,
};

use crate::{
    for_egui::{self, color},
    icons, Accent, Mode, Palette, Rgba,
};

// --- Type -------------------------------------------------------------------------------------

/// Nodalia Arco Técnica, the suite's own face, at 400, 500, 600 and 700 (SIL OFL 1.1,
/// `fonts/nodalia-arco-tecnica/OFL.txt`). Drawn in getnodalia/foundation, branch `nodalia/fonts`.
pub const ARCO_REGULAR: &[u8] =
    include_bytes!("../fonts/nodalia-arco-tecnica/NodaliaArcoTecnica-Regular.ttf");
/// See [`ARCO_REGULAR`].
pub const ARCO_MEDIUM: &[u8] =
    include_bytes!("../fonts/nodalia-arco-tecnica/NodaliaArcoTecnica-Medium.ttf");
/// See [`ARCO_REGULAR`].
pub const ARCO_SEMIBOLD: &[u8] =
    include_bytes!("../fonts/nodalia-arco-tecnica/NodaliaArcoTecnica-SemiBold.ttf");
/// See [`ARCO_REGULAR`].
pub const ARCO_BOLD: &[u8] =
    include_bytes!("../fonts/nodalia-arco-tecnica/NodaliaArcoTecnica-Bold.ttf");
/// IBM Plex Mono Regular (SIL OFL 1.1, `fonts/ibm-plex-mono/OFL.txt`).
pub const PLEX_MONO: &[u8] = include_bytes!("../fonts/ibm-plex-mono/IBMPlexMono-Regular.ttf");

/// The family of medium (500) text: tool labels, tabs, the selected tree row.
pub const MEDIUM: &str = "ndl-sans-medium";
/// The family of semibold (600) text: panel titles, dialog titles, group headings.
pub const SEMIBOLD: &str = "ndl-sans-semibold";
/// The family of bold (700) text: page titles on Home.
pub const BOLD: &str = "ndl-sans-bold";

/// The faces, as (font name, file, family). The regular one leads egui's Proportional family; the
/// others lead their named families.
const SANS: [(&str, &[u8], Option<&str>); 4] = [
    ("ndl-arco-tecnica-400", ARCO_REGULAR, None),
    ("ndl-arco-tecnica-500", ARCO_MEDIUM, Some(MEDIUM)),
    ("ndl-arco-tecnica-600", ARCO_SEMIBOLD, Some(SEMIBOLD)),
    ("ndl-arco-tecnica-700", ARCO_BOLD, Some(BOLD)),
];
/// Fixed-width values, technical listings and keyboard input.
pub const ARCO_MONO: &[u8] =
    include_bytes!("../fonts/nodalia-arco-mono/NodaliaArcoMono-Regular.ttf");
// Retain the public stack key used by existing clients.
const MONO: &str = "ndl-plex-mono-400";

fn family(name: Option<&str>) -> FontFamily {
    name.map_or(FontFamily::Proportional, |n| FontFamily::Name(n.into()))
}

/// Puts the suite's faces first in `fonts`: Nodalia Arco Técnica at 400 in Proportional and at 500, 600 and
/// 700 in [`MEDIUM`], [`SEMIBOLD`] and [`BOLD`], and Arco Mono in Monospace, each with Arco's Korean, Arabic and Armenian behind it. Whatever the
/// definitions already held (egui's faces, an app's script fallbacks) stays behind them, so a
/// glyph Arco lacks still draws. Call it on the definitions an app builds, then `set_fonts`.
pub fn add_fonts(fonts: &mut FontDefinitions) {
    let fallbacks = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    for (name, bytes, fam) in SANS {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
        let list: Vec<String> = std::iter::once(name.to_owned())
            .chain(fallbacks.iter().filter(|f| *f != name).cloned())
            .collect();
        fonts.families.insert(family(fam), list);
    }
    fonts
        .font_data
        .insert(MONO.to_owned(), Arc::new(FontData::from_static(ARCO_MONO)));
    let mono = fonts.families.entry(FontFamily::Monospace).or_default();
    mono.retain(|f| f != MONO);
    mono.insert(0, MONO.to_owned());
    let mut fonts = fonts;
    nodalia_arco::scripts!(egui, fonts);
}

/// egui's default definitions with the suite's faces in front ([`add_fonts`]).
pub fn font_definitions() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    add_fonts(&mut fonts);
    fonts
}

/// Installs [`font_definitions`] and the suite's text styles ([`apply_text_styles`]). For an app
/// that adds no faces of its own; one that does calls [`add_fonts`] on its definitions instead.
pub fn install_fonts(ctx: &egui::Context) {
    ctx.set_fonts(font_definitions());
    apply_text_styles(ctx);
}

/// The type scale, in points. Every engineering app draws its text at these sizes.
pub mod size {
    /// Ribbon group names, status bar, hints under a field.
    pub const CAPTION: f32 = 11.0;
    /// Tree rows, property labels and values, menus, tool labels.
    pub const BODY: f32 = 12.5;
    /// Panel titles and the selected workspace tab.
    pub const PANEL_TITLE: f32 = 13.0;
    /// Dialog titles.
    pub const DIALOG_TITLE: f32 = 17.0;
    /// The title of a Home page or Preferences page.
    pub const PAGE_TITLE: f32 = 26.0;
    /// Numbers, coordinates, expressions, the command line and logs.
    pub const VALUE: f32 = 12.0;
}

/// Regular body text.
pub fn body() -> FontId {
    FontId::new(size::BODY, FontFamily::Proportional)
}
/// Medium body text: tool labels, tabs, a selected row.
pub fn label() -> FontId {
    FontId::new(size::BODY, family(Some(MEDIUM)))
}
/// Captions: ribbon group names, the status bar, hints.
pub fn caption() -> FontId {
    FontId::new(size::CAPTION, FontFamily::Proportional)
}
/// Semibold panel titles ("Browser", "Properties").
pub fn panel_title() -> FontId {
    FontId::new(size::PANEL_TITLE, family(Some(SEMIBOLD)))
}
/// Semibold dialog titles.
pub fn dialog_title() -> FontId {
    FontId::new(size::DIALOG_TITLE, family(Some(SEMIBOLD)))
}
/// Bold page titles.
pub fn page_title() -> FontId {
    FontId::new(size::PAGE_TITLE, family(Some(BOLD)))
}
/// Monospaced values: lengths, coordinates, residuals, the command line.
pub fn value_font() -> FontId {
    FontId::new(size::VALUE, FontFamily::Monospace)
}

/// Sets egui's text styles to the suite's scale: Body and Button [`body`], Small [`caption`],
/// Heading [`panel_title`], Monospace [`value_font`], and the menu surface ([`menu::install`]). Call it after the NDL style is applied
/// (`for_egui::apply` sets sizes only); it changes every theme's style.
pub fn apply_text_styles(ctx: &egui::Context) {
    ctx.all_styles_mut(|style| {
        use egui::TextStyle;
        style.text_styles.insert(TextStyle::Body, body());
        style.text_styles.insert(TextStyle::Button, body());
        style.text_styles.insert(TextStyle::Small, caption());
        style.text_styles.insert(TextStyle::Heading, panel_title());
        style.text_styles.insert(TextStyle::Monospace, value_font());
    });
    menu::install(ctx);
}

// --- Shell layout -----------------------------------------------------------------------------

/// The shell's metrics, in points (see the specification's layout diagram).
pub mod layout {
    /// The title bar: app mark, Home, File, quick access, document tabs, search, menu, controls.
    pub const TITLE_BAR: f32 = 40.0;
    /// The ribbon: workspace tabs over a row of tool groups.
    pub const RIBBON: f32 = 92.0;
    /// The workspace tab row at the top of the ribbon.
    pub const RIBBON_TABS: f32 = 28.0;
    /// A ribbon tool: 22 pt icon over a one-line label.
    pub const TOOL: egui::Vec2 = egui::Vec2::new(60.0, 48.0);
    /// A ribbon tool of a CAD editor's tall ribbon ([`super::Look::with_tall_ribbon`]): a 32 pt
    /// icon over its label.
    pub const TOOL_TALL: egui::Vec2 = egui::Vec2::new(60.0, 60.0);
    /// The island of the tall ribbon, and of the mode selector beside it ([`super::mode`]).
    pub const RIBBON_TALL: f32 = 128.0;
    /// The model tree island on the left.
    pub const BROWSER_WIDTH: f32 = 264.0;
    /// The properties island on the right.
    pub const PROPERTIES_WIDTH: f32 = 304.0;
    /// The status bar (coordinates, units, snaps) under everything.
    pub const STATUS_BAR: f32 = 30.0;
    /// A panel's title row.
    pub const PANEL_HEADER: f32 = 34.0;
    /// A model tree row.
    pub const TREE_ROW: f32 = 26.0;
    /// Indent of a tree level.
    pub const TREE_INDENT: f32 = 16.0;
    /// A property row.
    pub const PROPERTY_ROW: f32 = 28.0;
    /// The label column of a property grid.
    pub const PROPERTY_LABEL: f32 = 112.0;
    /// Gap between islands and from the window's edges.
    pub const GAP: f32 = 8.0;
    /// Radius of an island.
    pub const ISLAND_RADIUS: f32 = 12.0;
    /// Radius of a row, a tool or a tab highlight.
    pub const ROW_RADIUS: f32 = 7.0;
}

/// The palette of every engineering app: Forja, Torno, Vortia, Ábaco and Circuito take theirs
/// here, so the frame, the islands and the controls are the same colours in all five and only the
/// accent tells them apart. Light and the high-contrast modes are NDL's. Dark is NDL's with its
/// surfaces, controls and borders lifted: a near-black frame reads as too dark over a long
/// drawing session. The steps between surfaces stay NDL's and text keeps 4.5:1 on each (tested).
pub fn palette(mode: Mode, accent: Accent) -> Palette {
    let p = mode.palette_with(accent);
    if mode == Mode::Dark {
        lifted_dark(p)
    } else {
        p
    }
}

/// The dark half of [`palette`], for an app that adjusts the accent ramp first.
pub const fn lifted_dark(mut p: Palette) -> Palette {
    const fn rgb(r: u8, g: u8, b: u8) -> Rgba {
        Rgba::new(r, g, b, 255)
    }
    /// A sixth of the way from the panel to the accent: the selected fill is the panel with the
    /// app's colour in it, never a block of saturated colour.
    const fn sixth(a: u8, b: u8) -> u8 {
        ((a as u16 * 5 + b as u16) / 6) as u8
    }
    p.surface_window = rgb(25, 27, 33);
    p.surface_panel = rgb(36, 39, 48);
    p.surface_raised = rgb(45, 49, 60);
    p.surface_sunken = rgb(30, 32, 40);
    p.surface_overlay = rgb(45, 49, 60);
    p.text_tertiary = rgb(152, 158, 177);
    p.border_subtle = rgb(52, 57, 70);
    p.border_default = rgb(82, 89, 108);
    p.control_bg = rgb(45, 49, 60);
    p.control_bg_hover = rgb(54, 59, 72);
    p.control_bg_pressed = rgb(65, 71, 87);
    p.control_bg_disabled = rgb(36, 39, 48);
    p.control_field_bg = rgb(30, 32, 40);
    p.selection_bg_inactive = rgb(45, 49, 60);
    let (s, a) = (p.surface_panel, p.accent_default);
    p.accent_subtle = rgb(sixth(s.r, a.r), sixth(s.g, a.g), sixth(s.b, a.b));
    p.selection_bg = p.accent_subtle;
    p
}

/// What a scroll bar takes from its panel in the engineering apps.
const SCROLL_GUTTER: f32 = 10.0;

/// Dresses egui for an engineering app: [`palette`], flat controls and the suite's text sizes.
/// The app loads the fonts once ([`install_fonts`] or [`add_fonts`]) and calls this whenever the
/// person changes the appearance. With `follow_system` both themes are installed and the desktop
/// picks; `appearance.mode` then only decides the contrast.
pub fn apply(ctx: &egui::Context, appearance: &for_egui::Appearance, follow_system: bool) {
    let install = |mode: Mode| {
        let a = for_egui::Appearance {
            mode,
            ..*appearance
        };
        let theme = if mode.is_dark() {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        };
        let mut style = for_egui::style_of(&a, &palette(mode, a.accent));
        flat_controls(&mut style.visuals);
        // Panels here are columns of fields as wide as the panel: the bar gets a gutter of its own
        // (only while there is something to scroll) instead of covering their right edge.
        style.spacing.scroll.floating_allocated_width = SCROLL_GUTTER;
        ctx.set_style_of(theme, style);
        theme
    };
    if follow_system {
        let (light, dark) = if appearance.mode.is_high_contrast() {
            (Mode::LightHc, Mode::DarkHc)
        } else {
            (Mode::Light, Mode::Dark)
        };
        install(light);
        install(dark);
        ctx.set_theme(egui::ThemePreference::System);
    } else {
        ctx.set_theme(install(appearance.mode));
    }
    apply_text_styles(ctx);
}

/// The colours the shared parts draw with.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub palette: Palette,
    /// Whether ribbon tools and menu rows draw the coloured drafting icon of the name they are
    /// given, larger than a flat one, when there is one. Off by default.
    pub drafting: bool,
    /// Whether the ribbon's tools take a CAD editor's tall cell, with a larger icon and label.
    /// Off by default.
    pub tall: bool,
}

impl Look {
    pub fn new(palette: Palette) -> Self {
        Look {
            palette,
            drafting: false,
            tall: false,
        }
    }

    /// The same look for a CAD editor, whose tools wear the drafting icons
    /// ([`icons::drafting`]).
    pub fn with_drafting(mut self) -> Self {
        self.drafting = true;
        self
    }

    /// The same look with the tall ribbon of a CAD editor.
    pub fn with_tall_ribbon(mut self) -> Self {
        self.tall = true;
        self
    }

    /// A ribbon tool's cell.
    pub fn tool(&self) -> egui::Vec2 {
        if self.tall {
            layout::TOOL_TALL
        } else {
            layout::TOOL
        }
    }

    /// The font of a ribbon tool's label.
    pub fn tool_label(&self) -> FontId {
        let size = if self.tall {
            size::BODY
        } else {
            size::CAPTION + 0.5
        };
        FontId::new(size, FontFamily::Proportional)
    }
}

/// Take the outline off resting and hovered controls (buttons, combo boxes, drop-downs), so they
/// read as a surface rather than a boxed line. The focus ring (active controls and the text
/// cursor's field) and the separators of static content keep theirs. Call it on the visuals an
/// engineering app installs.
pub fn flat_controls(v: &mut egui::Visuals) {
    for (w, lift) in [
        (&mut v.widgets.inactive, 0.10),
        (&mut v.widgets.hovered, 0.18),
        (&mut v.widgets.open, 0.18),
    ] {
        // Without the line the surface has to carry the control: lift it toward the text colour.
        let ink = w.fg_stroke.color;
        w.weak_bg_fill = w.weak_bg_fill.lerp_to_gamma(ink, lift);
        w.bg_fill = w.bg_fill.lerp_to_gamma(ink, lift);
        w.bg_stroke = egui::Stroke::NONE;
    }
}

/// The frame of a text field: rounded like a row, with no outline, and a fill that reads on both
/// surfaces a field sits on, the panel and the raised card or dialog. Pass it to
/// `TextEdit::frame`.
pub fn field(look: &Look) -> Frame {
    let p = &look.palette;
    // The lifted dark gives `control_bg` the raised surface's own colour: go one step up there.
    let fill = if p.control_bg == p.surface_raised {
        p.control_bg_hover
    } else {
        p.control_bg
    };
    Frame::NONE
        .fill(color(fill))
        .corner_radius(CornerRadius::same(layout::ROW_RADIUS as u8))
        .inner_margin(Margin::symmetric(8, 6))
}

/// The frame of an island: the panel surface, rounded, padded, no stroke and no shadow.
pub fn island(look: &Look) -> Frame {
    Frame::NONE
        .fill(color(look.palette.surface_panel))
        .corner_radius(CornerRadius::same(layout::ISLAND_RADIUS as u8))
        .inner_margin(Margin::symmetric(8, 6))
}

/// A panel's title row: the semibold title on the left, `trailing` (a count, a filter, a menu)
/// laid out from the right.
pub fn panel_header(ui: &mut Ui, look: &Look, title: &str, trailing: impl FnOnce(&mut Ui)) {
    let width = ui.available_width();
    ui.allocate_ui_with_layout(
        vec2(width, layout::PANEL_HEADER),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.add_space(4.0);
            ui.label(
                RichText::new(title)
                    .font(panel_title())
                    .color(color(look.palette.text_primary)),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), trailing);
        },
    );
}

/// A grid for [`property`] rows, so their controls start at the same x.
pub fn properties<R>(ui: &mut Ui, id: &str, rows: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Grid::new(("ndl_eng_properties", id))
        .num_columns(2)
        .min_col_width(layout::PROPERTY_LABEL)
        .min_row_height(layout::PROPERTY_ROW)
        .spacing(vec2(10.0, 2.0))
        .show(ui, rows)
        .inner
}

/// A property row: the label right-aligned in the label column, then `control`.
pub fn property<R>(ui: &mut Ui, look: &Look, label: &str, control: impl FnOnce(&mut Ui) -> R) -> R {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.label(
            RichText::new(label)
                .font(body())
                .color(color(look.palette.text_secondary)),
        );
    });
    let out = control(ui);
    ui.end_row();
    out
}

/// A read-only value in the monospaced face (a length, a coordinate, a residual).
pub fn value(ui: &mut Ui, look: &Look, text: &str) -> Response {
    ui.label(
        RichText::new(text)
            .font(value_font())
            .color(color(look.palette.text_primary)),
    )
}

/// One model tree row. `depth` indents it; `expanded` draws a disclosure arrow (`None`: a leaf).
#[derive(Clone, Debug, PartialEq)]
pub struct TreeRow<'a> {
    pub depth: usize,
    pub expanded: Option<bool>,
    /// An NDL icon name; an unknown name draws no icon.
    pub icon: &'a str,
    pub label: &'a str,
    pub selected: bool,
    /// Dims the row (a hidden body, a suppressed feature).
    pub muted: bool,
}

/// What a click on a [`tree_row`] hit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeHit {
    None,
    Row,
    Disclosure,
}

/// Draws a model tree row the full width of `ui`. Selected rows take the accent's soft tint
/// with accent ink and the medium face.
pub fn tree_row(ui: &mut Ui, look: &Look, row: &TreeRow) -> (Response, TreeHit) {
    let p = &look.palette;
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(width, layout::TREE_ROW), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::TreeItem, true, row.selected, row.label));
    let painter = ui.painter();
    let ink = if row.selected {
        painter.rect_filled(rect, layout::ROW_RADIUS, color(p.accent_subtle));
        color(p.accent_text)
    } else {
        if resp.hovered() {
            painter.rect_filled(rect, layout::ROW_RADIUS, color(p.control_bg_hover));
        }
        if row.muted {
            color(p.text_tertiary)
        } else {
            color(p.text_primary)
        }
    };
    let mut x = rect.left() + 4.0 + row.depth as f32 * layout::TREE_INDENT;
    let disclosure = Rect::from_min_size(pos2(x, rect.top()), vec2(16.0, rect.height()));
    if let Some(open) = row.expanded {
        let name = if open {
            "chevron-down"
        } else {
            "chevron-right"
        };
        if let Some(icon) = icons::get(name) {
            let glyph = Rect::from_center_size(disclosure.center(), vec2(12.0, 12.0));
            icons::paint(
                painter,
                glyph,
                icon,
                icons::Style::bold(color(p.text_secondary)),
            );
        }
    }
    x += 18.0;
    if let Some(icon) = icons::get(row.icon) {
        let glyph = Rect::from_min_size(pos2(x, rect.center().y - 8.0), vec2(16.0, 16.0));
        let accent = if row.muted {
            ink
        } else {
            color(p.accent_default)
        };
        icons::suite::paint_color_tool(painter, glyph, icon, ink, accent);
        x += 22.0;
    }
    let font = if row.selected { label() } else { body() };
    painter.text(
        pos2(x, rect.center().y),
        Align2::LEFT_CENTER,
        row.label,
        font,
        ink,
    );
    let hit = if !resp.clicked() {
        TreeHit::None
    } else if row.expanded.is_some()
        && resp
            .interact_pointer_pos()
            .is_some_and(|pos| disclosure.contains(pos))
    {
        TreeHit::Disclosure
    } else {
        TreeHit::Row
    };
    (resp, hit)
}

/// A workspace tab of the ribbon: medium text, the accent's underline when selected, no box.
pub fn ribbon_tab(ui: &mut Ui, look: &Look, text: &str, selected: bool) -> Response {
    let p = &look.palette;
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), label(), color(p.text_primary));
    let size = vec2(galley.size().x + 20.0, layout::RIBBON_TABS);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::Tab, true, selected, text));
    let ink = if selected {
        color(p.accent_text)
    } else if resp.hovered() {
        color(p.text_primary)
    } else {
        color(p.text_secondary)
    };
    let painter = ui.painter();
    painter.text(rect.center(), Align2::CENTER_CENTER, text, label(), ink);
    if selected {
        let y = rect.bottom() - 2.0;
        painter.line_segment(
            [pos2(rect.left() + 8.0, y), pos2(rect.right() - 8.0, y)],
            Stroke::new(2.0, color(p.accent_default)),
        );
    }
    resp
}

/// The tab row of the ribbon: `tabs` on the left (the workspaces, in the order of the app's
/// flow), `trailing` laid out from the right (a search, a share button), and a hairline under
/// the row. `selected` is the open tab (`None`: none is, as on Home). Returns the tab clicked.
pub fn ribbon_tabs(
    ui: &mut Ui,
    look: &Look,
    tabs: &[&str],
    selected: Option<usize>,
    trailing: impl FnOnce(&mut Ui),
) -> Option<usize> {
    let width = ui.available_width();
    let mut clicked = None;
    let row = ui.allocate_ui_with_layout(
        vec2(width, layout::RIBBON_TABS),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (i, text) in tabs.iter().enumerate() {
                if ribbon_tab(ui, look, text, selected == Some(i)).clicked() {
                    clicked = Some(i);
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), trailing);
        },
    );
    let rect = row.response.rect;
    ui.painter().hline(
        rect.x_range(),
        rect.bottom(),
        Stroke::new(1.0, color(look.palette.border_subtle)),
    );
    ui.add_space(4.0);
    clicked
}

/// The size of a ribbon tool: the standard cell, widened when its label needs more room so two
/// neighbouring labels never overlap ("Compare" next to "Save report").
fn tool_size(ui: &Ui, look: &Look, text: &str) -> egui::Vec2 {
    let label = ui.painter().layout_no_wrap(
        text.to_owned(),
        look.tool_label(),
        egui::Color32::PLACEHOLDER,
    );
    let cell = look.tool();
    vec2(cell.x.max(label.size().x + 14.0), cell.y)
}

/// The surface of a ribbon tool: the accent's tint, with its edge under it, while the tool runs.
fn tool_surface(painter: &egui::Painter, rect: Rect, look: &Look, active: bool, hovered: bool) {
    let p = &look.palette;
    if active {
        if look.tall {
            // The edge is the bottom of the same rounded shape, so it follows the corners.
            painter.rect_filled(rect, layout::ROW_RADIUS, color(p.accent_default));
            let clip = rect
                .with_max_y(rect.bottom() - 2.0)
                .intersect(painter.clip_rect());
            let top = painter.with_clip_rect(clip);
            top.rect_filled(rect, layout::ROW_RADIUS, color(p.surface_panel));
            top.rect_filled(rect, layout::ROW_RADIUS, color(p.accent_subtle));
        } else {
            painter.rect_filled(rect, layout::ROW_RADIUS, color(p.accent_subtle));
        }
    } else if hovered {
        painter.rect_filled(rect, layout::ROW_RADIUS, color(p.control_bg_hover));
    }
}

/// A ribbon tool: a 22 pt CAD icon (accent parts tinted) over a one-line label.
pub fn ribbon_tool(ui: &mut Ui, look: &Look, icon: &str, text: &str, active: bool) -> Response {
    let p = &look.palette;
    let (rect, resp) = ui.allocate_exact_size(tool_size(ui, look, text), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::Button, true, active, text));
    let painter = ui.painter();
    tool_surface(painter, rect, look, active, resp.hovered());
    let label = paint_large_tool(painter, rect, look, icon);
    painter.text(
        pos2(rect.center().x, rect.bottom() - label),
        Align2::CENTER_CENTER,
        text,
        look.tool_label(),
        color(p.text_primary),
    );
    resp
}

/// Paints a large ribbon tool's icon at the top of its cell and returns how far above the cell's
/// bottom its label is centred. The drafting icon is taller than the flat one, and every tool of
/// a drafting look leaves it the same room, so labels stay on one line.
fn paint_large_tool(painter: &egui::Painter, cell: Rect, look: &Look, icon: &str) -> f32 {
    let at = |side: f32, top: f32| {
        Rect::from_center_size(
            pos2(cell.center().x, cell.top() + top + side / 2.0),
            vec2(side, side),
        )
    };
    let (side, top) = if look.tall { (32.0, 4.0) } else { (30.0, 1.0) };
    if look.drafting && paint_drafting(painter, at(side, top), look, icon) {
        return if look.tall { 13.0 } else { 7.0 };
    }
    if look.tall {
        paint_flat_tool(painter, at(26.0, 7.0), look, icon);
        return 13.0;
    }
    paint_flat_tool(painter, at(22.0, 5.0), look, icon);
    if look.drafting {
        7.0
    } else {
        9.0
    }
}

/// Paints a tool's flat icon, with the parts it creates in the accent.
fn paint_flat_tool(painter: &egui::Painter, rect: Rect, look: &Look, icon: &str) {
    let p = &look.palette;
    if let Some(glyph) = icons::get(icon) {
        let (ink, accent) = (color(p.text_primary), color(p.accent_default));
        icons::suite::paint_color_tool(painter, rect, glyph, ink, accent);
    }
}

/// Whether this look is a dark interface.
fn is_dark(look: &Look) -> bool {
    let w = look.palette.surface_window;
    (u32::from(w.r) * 299 + u32::from(w.g) * 587 + u32::from(w.b) * 114) / 1000 < 128
}

/// The drafting icon colours for this look: the app's accent marks what a tool makes.
pub fn drafting_roles(look: &Look) -> icons::drafting::Roles {
    let p = &look.palette;
    icons::drafting::Roles::new(
        is_dark(look),
        color(p.accent_default),
        color(p.accent_subtle),
        color(p.surface_panel),
    )
}

/// Paints the drafting icon `name` into `rect` with this look's colours. False when there is no
/// such icon.
pub fn paint_drafting(painter: &egui::Painter, rect: Rect, look: &Look, name: &str) -> bool {
    match icons::drafting::get(name) {
        Some(icon) => icons::drafting::paint(painter, rect, icon, &drafting_roles(look)),
        None => false,
    }
}

/// The volumetric icon colours for this look: NDL's display colours for a light or dark
/// interface with the accent ramp taken from the app's accent (light fill, mid, dark line).
pub fn volumetric_roles(look: &Look) -> icons::volumetric::Roles {
    let p = &look.palette;
    let base = if is_dark(look) {
        icons::volumetric::Roles::dark()
    } else {
        icons::volumetric::Roles::light()
    };
    let a = color(p.accent_default);
    let mix = |to: u8, t: f32| {
        let m = |c: u8| {
            (c as f32 + (to as f32 - c as f32) * t)
                .round()
                .clamp(0.0, 255.0) as u8
        };
        egui::Color32::from_rgb(m(a.r()), m(a.g()), m(a.b()))
    };
    base.with_accent(mix(255, 0.62), mix(255, 0.1), mix(0, 0.38))
}

/// Paints the volumetric icon `name` into `rect` with this look's colours. False when there is
/// no such icon.
pub fn paint_volumetric(painter: &egui::Painter, rect: Rect, look: &Look, name: &str) -> bool {
    match icons::volumetric::get(name) {
        Some(icon) => icons::volumetric::paint(painter, rect, icon, &volumetric_roles(look)),
        None => false,
    }
}

/// A ribbon tool with a 30 pt volumetric icon over a one-line label. Falls back to the flat
/// icon of the same name when there is no volumetric one.
pub fn ribbon_tool_3d(ui: &mut Ui, look: &Look, icon: &str, text: &str, active: bool) -> Response {
    let p = &look.palette;
    let (rect, resp) = ui.allocate_exact_size(tool_size(ui, look, text), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::Button, true, active, text));
    let painter = ui.painter();
    tool_surface(painter, rect, look, active, resp.hovered());
    let (middle, side, label) = if look.tall {
        (20.0, 34.0, 13.0)
    } else {
        (17.0, 30.0, 7.0)
    };
    let r = Rect::from_center_size(pos2(rect.center().x, rect.top() + middle), vec2(side, side));
    if !paint_volumetric(painter, r, look, icon) {
        paint_flat_tool(painter, r.shrink(4.0), look, icon);
    }
    painter.text(
        pos2(rect.center().x, rect.bottom() - label),
        Align2::CENTER_CENTER,
        text,
        look.tool_label(),
        color(p.text_primary),
    );
    resp
}

/// A ribbon group: its tools in a row with the group's name under them as a caption, and a thin
/// divider after it. Returns what `tools` returned.
pub fn ribbon_group<R>(
    ui: &mut Ui,
    look: &Look,
    name: &str,
    tools: impl FnOnce(&mut Ui) -> R,
) -> R {
    let p = &look.palette;
    let out = ui
        .vertical(|ui| {
            ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
            let row = ui.horizontal(tools);
            ui.add_space(2.0);
            // The caption is centred under the group's own tools, not across the row's width.
            let galley =
                ui.painter()
                    .layout_no_wrap(name.to_owned(), caption(), color(p.text_secondary));
            let width = row.response.rect.width().max(galley.size().x);
            let (r, resp) = ui.allocate_exact_size(vec2(width, galley.size().y), Sense::hover());
            resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, name));
            ui.painter().galley(
                pos2(r.center().x - galley.size().x / 2.0, r.top()),
                galley,
                color(p.text_secondary),
            );
            row.inner
        })
        .inner;
    let (rect, _) = ui.allocate_exact_size(vec2(9.0, look.tool().y + 14.0), Sense::hover());
    ui.painter().line_segment(
        [
            pos2(rect.center().x, rect.top() + 6.0),
            pos2(rect.center().x, rect.bottom() - 4.0),
        ],
        Stroke::new(1.0, color(group_divider(p))),
    );
    out
}

/// The colour of the thin line between ribbon groups. In the light theme `border_subtle` is the
/// window colour itself (228, 230, 235), so a line in it vanishes on the ribbon; the default
/// border is the lightest token that still reads there. The dark theme keeps the subtle one.
pub fn group_divider(p: &Palette) -> crate::Rgba {
    let luma =
        |c: crate::Rgba| 0.299 * f32::from(c.r) + 0.587 * f32::from(c.g) + 0.114 * f32::from(c.b);
    if luma(p.surface_panel) > 128.0 {
        p.border_default
    } else {
        p.border_subtle
    }
}

// --- Title bar --------------------------------------------------------------------------------

/// An open document's tab in the [`title_bar`].
#[derive(Clone, Debug, PartialEq)]
pub struct Document<'a> {
    pub name: &'a str,
    /// Unsaved changes: a dot before the close button.
    pub modified: bool,
}

/// The accessible labels (and tooltips-free names) of the title bar's controls, in the app's
/// language.
#[derive(Clone, Debug, PartialEq)]
pub struct TitleLabels<'a> {
    pub home: &'a str,
    pub file: &'a str,
    pub save: &'a str,
    pub undo: &'a str,
    pub redo: &'a str,
    pub new_document: &'a str,
    /// Prefix of a tab's close button label, followed by the document's name ("Close Bracket").
    pub close_document: &'a str,
    /// The placeholder of the command search field ("Search commands").
    pub search: &'a str,
    pub menu: &'a str,
}

/// What the [`title_bar`] shows. The app's mark and name lead it; window controls are the app's
/// (`window_controls::show` on Linux, native elsewhere) in the space `controls_width` reserves.
#[derive(Clone, Debug, PartialEq)]
pub struct TitleBar<'a> {
    /// The app's name: shown when there is no `icon`, and the icon's accessible label.
    pub app: &'a str,
    /// The app's own icon, drawn at the bar's start in place of the name. Every app of the
    /// suite passes its icon so the three bars start the same way.
    pub icon: Option<egui::TextureId>,
    pub documents: &'a [Document<'a>],
    pub active: Option<usize>,
    pub labels: TitleLabels<'a>,
    /// The quick-access buttons after File, in order: any of [`TitleAction::Save`],
    /// [`TitleAction::Undo`] and [`TitleAction::Redo`] (others are ignored). An app lists only
    /// what it supports, so no button is dead.
    pub quick_access: &'a [TitleAction],
    /// Width kept free at the right edge for window controls (0 for native controls).
    pub controls_width: f32,
    /// Width kept free at the left edge (macOS traffic lights; 0 elsewhere).
    pub leading_width: f32,
}

/// What a click in the [`title_bar`] asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleAction {
    Home,
    File,
    Save,
    Undo,
    Redo,
    Document(usize),
    CloseDocument(usize),
    NewDocument,
    Search,
    Menu,
}

/// What the [`title_bar`] drew.
pub struct TitleOutput {
    pub action: Option<TitleAction>,
    /// Where the app draws its window controls.
    pub controls: Rect,
    /// The empty part of the bar (what `background` returned): drag the window with it,
    /// double-click to maximize.
    pub drag: Response,
    /// Each control's rectangle, in the order drawn, so an app can publish them as targets for
    /// scripts and tests. A document tab's close button is [`TitleAction::CloseDocument`].
    pub targets: Vec<(TitleAction, Rect)>,
}

/// A button of the title bar, with the system's icon.
fn icon_button(ui: &mut Ui, look: &Look, icon: &str, label: &str, size: f32) -> Response {
    let p = &look.palette;
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), label));
    let painter = ui.painter();
    let ink = if resp.hovered() {
        p.text_primary
    } else {
        p.text_secondary
    };
    if resp.hovered() {
        painter.rect_filled(rect, layout::ROW_RADIUS, color(p.control_bg_hover));
    }
    let r = Rect::from_center_size(rect.center(), vec2(18.0, 18.0));
    paint_named(painter, r, look, icon, color(ink));
    resp
}

/// Paints the icon called `name` as the suite does: a glyph as [`paint_system`], and a drawing with
/// no glyph (a module's) with every piece in its colour. False when there is no such icon.
pub(crate) fn paint_named(
    painter: &egui::Painter,
    rect: Rect,
    look: &Look,
    name: &str,
    ink: egui::Color32,
) -> bool {
    if let Some(glyph) = icons::get(name) {
        paint_system(painter, rect, look, glyph, ink);
    } else if let Some(drawing) = icons::suite::get(name) {
        let accent = color(look.palette.accent_default);
        icons::suite::paint_color_drawing(painter, rect, drawing, ink, accent);
    } else {
        return paint_drafting(painter, rect, look, name);
    }
    true
}

/// Paints a glyph of the window's own controls (title bar, view bar, settings) as every Nodalia
/// app does: the suite drawing in `ink`, with its node in the accent.
pub(crate) fn paint_system(
    painter: &egui::Painter,
    rect: Rect,
    look: &Look,
    glyph: &icons::Icon,
    ink: egui::Color32,
) {
    icons::suite::paint_tool(
        painter,
        rect,
        glyph,
        ink,
        color(look.palette.accent_default),
    );
}

fn text_button(ui: &mut Ui, look: &Look, text: &str) -> Response {
    let p = &look.palette;
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), label(), color(p.text_primary));
    let (rect, resp) = ui.allocate_exact_size(vec2(galley.size().x + 20.0, 30.0), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), text));
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, layout::ROW_RADIUS, color(p.control_bg_hover));
    }
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        label(),
        color(if resp.hovered() {
            p.text_primary
        } else {
            p.text_secondary
        }),
    );
    resp
}

/// The app icon's side in the [`title_bar`].
const APP_ICON: f32 = 24.0;

/// The widest a document tab gets; a longer name ends in "…".
const TAB_MAX: f32 = 240.0;

fn document_tab(
    ui: &mut Ui,
    look: &Look,
    doc: &Document,
    active: bool,
    close: &str,
) -> (Response, bool, Rect) {
    let p = &look.palette;
    let ink = if active {
        p.text_primary
    } else {
        p.text_secondary
    };
    let font = if active {
        FontId::new(label().size, FontFamily::Name(SEMIBOLD.into()))
    } else {
        label()
    };
    // 12 of padding before the name, 30 for the close button after it.
    let mut job = egui::text::LayoutJob::simple_singleline(doc.name.to_owned(), font, color(ink));
    job.wrap = egui::text::TextWrapping::truncate_at_width(TAB_MAX - 42.0);
    let galley = ui.ctx().fonts_mut(|f| f.layout_job(job));
    let width = (galley.size().x + 52.0).clamp(96.0, TAB_MAX);
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 30.0), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::Tab, true, active, doc.name));
    let painter = ui.painter();
    if active {
        painter.rect_filled(rect, layout::ROW_RADIUS, color(p.surface_panel));
    } else if resp.hovered() {
        painter.rect_filled(rect, layout::ROW_RADIUS, color(p.control_bg_hover));
    }
    let at = pos2(rect.left() + 12.0, rect.center().y - galley.size().y / 2.0);
    painter.galley(at, galley, color(ink));
    let x = Rect::from_center_size(pos2(rect.right() - 16.0, rect.center().y), vec2(20.0, 20.0));
    let close_resp = ui.interact(x, resp.id.with("close"), Sense::click());
    close_resp
        .widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("{close} {}", doc.name)));
    if close_resp.hovered() {
        painter.rect_filled(x, 6.0, color(p.control_bg_pressed));
    }
    // A tab behind shows its × only under the pointer.
    let over = resp.hovered() || close_resp.hovered();
    if doc.modified && !close_resp.hovered() {
        painter.circle_filled(x.center(), 3.5, color(p.text_secondary));
    } else if let Some(glyph) = icons::get("close").filter(|_| active || over) {
        let r = Rect::from_center_size(x.center(), vec2(12.0, 12.0));
        icons::paint(painter, r, glyph, icons::Style::bold(color(ink)));
    }
    (resp, close_resp.clicked(), x)
}

/// The command search's widest in the [`title_bar`], and its width as a lone magnifier.
const SEARCH_WIDTH: egui::Rangef = egui::Rangef {
    min: 30.0,
    max: 360.0,
};

/// Where the command search goes: in the middle of the window, moved aside and then narrowed
/// when the tabs or the buttons at the right leave no room there. `free` is what they leave and
/// `whole` the width its words need: with less than that it is a magnifier alone, never half a
/// word.
fn search_rect(middle: egui::Pos2, free: egui::Rangef, whole: f32) -> Rect {
    let (left, right) = (free.min + 12.0, free.max - 8.0);
    let room = right - left;
    let width = if room < whole {
        SEARCH_WIDTH.min
    } else {
        room.min(SEARCH_WIDTH.max)
    };
    let x = (middle.x - width / 2.0).max(left).min(right - width);
    Rect::from_min_size(pos2(x, middle.y - 15.0), vec2(width, 30.0))
}

/// The window's title bar ([`layout::TITLE_BAR`] high): app name, Home, File, quick access
/// (save, undo, redo), document tabs with a new-document button, the command search in the
/// middle of the window, then from the right the window controls' space and the menu.
pub fn title_bar(ui: &mut Ui, look: &Look, bar: &TitleBar) -> TitleOutput {
    title_bar_with(ui, look, bar, |ui, rect| {
        ui.interact(
            rect,
            ui.scope_id().with("ndl_eng_title_drag"),
            Sense::click_and_drag(),
        )
    })
}

/// [`title_bar`] with the app's own handling of the empty area: `background` is called with
/// the bar's rect before any control is laid out, so the controls win the pointer over it.
/// Use it to plug in a platform's window-move logic (native drag on macOS, double-click
/// actions) instead of a plain drag response.
pub fn title_bar_with(
    ui: &mut Ui,
    look: &Look,
    bar: &TitleBar,
    background: impl FnOnce(&mut Ui, Rect) -> Response,
) -> TitleOutput {
    title_bar_trailing(ui, look, bar, background, |_| {})
}

/// [`title_bar_with`] with room for the app's own buttons between the command search and the
/// menu, laid out from the right: where every engineering app keeps its assistant button.
pub fn title_bar_trailing(
    ui: &mut Ui,
    look: &Look,
    bar: &TitleBar,
    background: impl FnOnce(&mut Ui, Rect) -> Response,
    trailing: impl FnOnce(&mut Ui),
) -> TitleOutput {
    let p = &look.palette;
    let full = ui.available_rect_before_wrap();
    let rect = Rect::from_min_size(full.min, vec2(full.width(), layout::TITLE_BAR));
    let drag = background(ui, rect);
    let mut action = None;
    let mut targets: Vec<(TitleAction, Rect)> = Vec::new();
    let controls = Rect::from_min_max(
        pos2(rect.right() - bar.controls_width, rect.top()),
        rect.right_bottom(),
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink2(vec2(8.0, 0.0)))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    let ui = &mut child;
    ui.spacing_mut().item_spacing.x = 2.0;
    ui.add_space(bar.leading_width);
    if let Some(texture) = bar.icon {
        let (r, resp) = ui.allocate_exact_size(vec2(APP_ICON, APP_ICON), Sense::hover());
        resp.widget_info(|| WidgetInfo::labeled(Role::Image, true, bar.app));
        ui.painter().image(
            texture,
            r,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            egui::Color32::WHITE,
        );
    } else {
        ui.label(
            RichText::new(bar.app)
                .font(panel_title())
                .color(color(p.text_primary)),
        );
    }
    ui.add_space(10.0);
    let l = &bar.labels;
    let home = icon_button(ui, look, "home", l.home, 30.0);
    targets.push((TitleAction::Home, home.rect));
    if home.clicked() {
        action = Some(TitleAction::Home);
    }
    let file = text_button(ui, look, l.file);
    targets.push((TitleAction::File, file.rect));
    if file.clicked() {
        action = Some(TitleAction::File);
    }
    for &a in bar.quick_access {
        let (icon, name) = match a {
            TitleAction::Save => ("save", l.save),
            TitleAction::Undo => ("undo", l.undo),
            TitleAction::Redo => ("redo", l.redo),
            _ => continue,
        };
        let button = icon_button(ui, look, icon, name, 30.0);
        targets.push((a, button.rect));
        if button.clicked() {
            action = Some(a);
        }
    }
    ui.add_space(6.0);
    let (line, _) = ui.allocate_exact_size(vec2(1.0, 20.0), Sense::hover());
    ui.painter().rect_filled(line, 0.0, color(p.border_default));
    ui.add_space(6.0);
    for (i, doc) in bar.documents.iter().enumerate() {
        let (tab, closed, x) = document_tab(ui, look, doc, bar.active == Some(i), l.close_document);
        targets.push((TitleAction::Document(i), tab.rect));
        targets.push((TitleAction::CloseDocument(i), x));
        if closed {
            action = Some(TitleAction::CloseDocument(i));
        } else if tab.clicked() {
            action = Some(TitleAction::Document(i));
        }
    }
    let plus = icon_button(ui, look, "plus", l.new_document, 28.0);
    targets.push((TitleAction::NewDocument, plus.rect));
    if plus.clicked() {
        action = Some(TitleAction::NewDocument);
    }
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.add_space(bar.controls_width);
        let menu = icon_button(ui, look, "menu", l.menu, 30.0);
        targets.push((TitleAction::Menu, menu.rect));
        if menu.clicked() {
            action = Some(TitleAction::Menu);
        }
        trailing(ui);
        let words =
            ui.painter()
                .layout_no_wrap(l.search.to_owned(), body(), color(p.text_tertiary));
        // The magnifier before the words, and room for a key cap after them.
        let whole = 30.0 + words.size().x + 40.0;
        let r = search_rect(
            rect.center(),
            ui.available_rect_before_wrap().x_range(),
            whole,
        );
        let alone = r.width() < whole.min(SEARCH_WIDTH.max);
        let search = ui.interact(
            r,
            ui.scope_id().with("ndl_eng_title_search"),
            Sense::click(),
        );
        search.widget_info(|| WidgetInfo::labeled(Role::SearchInput, true, l.search));
        let painter = ui.painter();
        let border = if search.hovered() {
            p.border_default
        } else {
            p.border_subtle
        };
        painter.rect(
            r,
            layout::ROW_RADIUS,
            color(p.surface_panel),
            Stroke::new(1.0, color(border)),
            egui::StrokeKind::Inside,
        );
        if let Some(glyph) = icons::get("search") {
            let x = if alone { r.center().x } else { r.left() + 16.0 };
            let g = Rect::from_center_size(pos2(x, r.center().y), vec2(14.0, 14.0));
            paint_system(painter, g, look, glyph, color(p.text_secondary));
        }
        if !alone {
            let at = pos2(r.left() + 30.0, r.center().y - words.size().y / 2.0);
            painter
                .with_clip_rect(r)
                .galley(at, words, color(p.text_tertiary));
        }
        targets.push((TitleAction::Search, r));
        if search.clicked() {
            action = Some(TitleAction::Search);
        }
    });
    TitleOutput {
        action,
        controls,
        drag,
        targets,
    }
}

// --- Status bar and view bar ------------------------------------------------------------------

/// The status bar ([`layout::STATUS_BAR`] high, caption type): `left` holds what is the app's
/// (history, layout tabs, the run state), `right` is laid out from the right edge (coordinates
/// and units with [`status_value`], then [`status_toggle`]s).
pub fn status_bar(ui: &mut Ui, left: impl FnOnce(&mut Ui), right: impl FnOnce(&mut Ui)) {
    let width = ui.available_width();
    ui.allocate_ui_with_layout(
        vec2(width, layout::STATUS_BAR),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.style_mut().override_font_id = Some(caption());
            ui.add_space(8.0);
            left(ui);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(8.0);
                right(ui);
            });
        },
    );
}

/// A value in the status bar: Plex Mono at caption size (coordinates, units, residuals).
pub fn status_value(ui: &mut Ui, look: &Look, text: &str) -> Response {
    ui.label(
        RichText::new(text)
            .font(FontId::new(size::CAPTION + 0.5, FontFamily::Monospace))
            .color(color(look.palette.text_primary)),
    )
}

/// A drafting aid in the status bar (grid, snap, ortho…): an icon in one ink, as the whole bar is,
/// accent-tinted when on.
pub fn status_toggle(ui: &mut Ui, look: &Look, icon: &str, name: &str, on: bool) -> Response {
    let p = &look.palette;
    let (rect, resp) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::Button, true, on, name));
    let painter = ui.painter();
    if on {
        painter.rect_filled(rect, 6.0, color(p.accent_subtle));
    } else if resp.hovered() {
        painter.rect_filled(rect, 6.0, color(p.control_bg_hover));
    }
    let ink = if on { p.accent_text } else { p.text_secondary };
    if let Some(glyph) = icons::get(icon) {
        let r = Rect::from_center_size(rect.center(), vec2(16.0, 16.0));
        icons::suite::paint_tool(painter, r, glyph, color(ink), color(ink));
    }
    resp
}

/// One item of the [`view_bar`].
#[derive(Clone, Debug, PartialEq)]
pub enum ViewItem<'a> {
    Tool {
        icon: &'a str,
        name: &'a str,
        active: bool,
    },
    Separator,
}

/// The floating view bar: a pill-shaped island of view tools (orbit, pan, zoom, fit, visual
/// style…) over the viewport. The app places it (an `egui::Area` anchored at the bottom centre
/// of the viewport). Returns the index of the item clicked this frame.
pub fn view_bar(ui: &mut Ui, look: &Look, items: &[ViewItem]) -> Option<usize> {
    let p = &look.palette;
    let mut clicked = None;
    Frame::NONE
        .fill(color(p.surface_raised))
        .stroke(Stroke::new(1.0, color(p.border_subtle)))
        .corner_radius(CornerRadius::same(20))
        .inner_margin(Margin::symmetric(6, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (i, item) in items.iter().enumerate() {
                    match item {
                        ViewItem::Tool { icon, name, active } => {
                            let (rect, resp) =
                                ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
                            resp.widget_info(|| {
                                WidgetInfo::selected(Role::Button, true, *active, *name)
                            });
                            let painter = ui.painter();
                            if *active {
                                painter.rect_filled(rect, 15.0, color(p.accent_subtle));
                            } else if resp.hovered() {
                                painter.rect_filled(rect, 15.0, color(p.control_bg_hover));
                            }
                            let ink = if *active {
                                p.accent_text
                            } else {
                                p.text_primary
                            };
                            if let Some(glyph) = icons::get(icon) {
                                let r = Rect::from_center_size(rect.center(), vec2(18.0, 18.0));
                                paint_system(painter, r, look, glyph, color(ink));
                            }
                            if resp.clicked() {
                                clicked = Some(i);
                            }
                        }
                        ViewItem::Separator => {
                            let (rect, _) = ui.allocate_exact_size(vec2(9.0, 30.0), Sense::hover());
                            ui.painter().line_segment(
                                [
                                    pos2(rect.center().x, rect.top() + 7.0),
                                    pos2(rect.center().x, rect.bottom() - 7.0),
                                ],
                                Stroke::new(1.0, color(p.border_subtle)),
                            );
                        }
                    }
                }
            });
        });
    clicked
}

// --- Home ---------------------------------------------------------------------------------------

/// Home is the office suite's File view ([`crate::office::file_view`]) drawn in the suite's
/// type: a navigation island and the page in an island beside it. This is the
/// [`crate::office::Look`] to pass it, with Arco for the text and its semibold for headings and
/// the selected entry.
pub fn home_look(look: &Look) -> crate::office::Look {
    crate::office::Look::new(look.palette).with_bold(family(Some(SEMIBOLD)))
}

/// The look the shared About window (`about::heading` and `about::page`) is drawn with: the same
/// page as every Nodalia app, in the suite's faces, so a title is Arco semibold here as it is
/// Inter semibold in the creator apps.
pub fn about_look(look: &Look) -> crate::creator::Look {
    crate::creator::Look::new(look.palette)
        .strong_family(family(Some(SEMIBOLD)))
        .medium_family(family(Some(MEDIUM)))
}

/// The top of Home: the app's icon (or nothing), its name as the page title and a caption under
/// it (the version, or what the app is for).
pub fn home_header(
    ui: &mut Ui,
    look: &Look,
    icon: Option<egui::TextureId>,
    app: &str,
    caption_text: &str,
) {
    let p = &look.palette;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 14.0;
        if let Some(texture) = icon {
            let (r, resp) = ui.allocate_exact_size(vec2(HOME_ICON, HOME_ICON), Sense::hover());
            resp.widget_info(|| WidgetInfo::labeled(Role::Image, true, app));
            ui.painter().image(
                texture,
                r,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        }
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(
                RichText::new(app)
                    .font(page_title())
                    .color(color(p.text_primary)),
            );
            ui.label(
                RichText::new(caption_text)
                    .font(body())
                    .color(color(p.text_secondary)),
            );
        });
    });
    ui.add_space(22.0);
}

/// The app icon's side at the top of Home.
const HOME_ICON: f32 = 52.0;

/// A way to start a document on Home: a CAD icon from the shared set (group `cad`, tinted in the
/// accent), a name and one line saying what it starts with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StartCard<'a> {
    pub icon: &'a str,
    pub name: &'a str,
    pub detail: &'a str,
}

/// A start card's size.
pub const START_CARD: egui::Vec2 = egui::Vec2::new(176.0, 116.0);

/// The start cards in a row that wraps to the width. Returns the index of the one clicked.
pub fn start_cards(ui: &mut Ui, look: &Look, cards: &[StartCard]) -> Option<usize> {
    start_cards_with(ui, look, cards, |_, _| {})
}

/// [`start_cards`], calling `on_item` with each card's index and response as it is drawn, so an
/// app can register the cards with its automation (agents, tests) by position or click.
pub fn start_cards_with(
    ui: &mut Ui,
    look: &Look,
    cards: &[StartCard],
    mut on_item: impl FnMut(usize, &Response),
) -> Option<usize> {
    let p = &look.palette;
    let mut picked = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
        for (i, card) in cards.iter().enumerate() {
            let (rect, resp) = ui.allocate_exact_size(START_CARD, Sense::click());
            resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, card.name));
            let painter = ui.painter();
            let (fill, edge) = if resp.hovered() {
                (p.control_bg_hover, p.accent_default)
            } else {
                (p.surface_raised, p.border_subtle)
            };
            painter.rect(
                rect,
                layout::ISLAND_RADIUS,
                color(fill),
                Stroke::new(1.0, color(edge)),
                StrokeKind::Inside,
            );
            let badge = Rect::from_min_size(rect.min + vec2(14.0, 14.0), vec2(40.0, 40.0));
            painter.rect_filled(badge, 10.0, color(p.accent_subtle));
            if let Some(glyph) = icons::get(card.icon) {
                icons::suite::paint_color_tool(
                    painter,
                    badge.shrink(8.0),
                    glyph,
                    color(p.text_primary),
                    color(p.accent_default),
                );
            }
            // The name wraps to a second line and the detail ends in "…", so a long translation
            // stays inside its card; the full name is still the card's accessible label.
            let width = rect.width() - 28.0;
            let detail = fitted(
                ui,
                card.detail,
                caption(),
                color(p.text_secondary),
                width,
                1,
            );
            let name = fitted(ui, card.name, label(), color(p.text_primary), width, 2);
            let detail_top = rect.bottom() - 17.0 - detail.size().y / 2.0;
            let name_top = detail_top - 3.0 - name.size().y;
            painter.galley(
                pos2(rect.left() + 14.0, name_top),
                name,
                color(p.text_primary),
            );
            painter.galley(
                pos2(rect.left() + 14.0, detail_top),
                detail,
                color(p.text_secondary),
            );
            on_item(i, &resp);
            if resp.clicked() {
                picked = Some(i);
            }
        }
    });
    picked
}

/// `text` laid out within `width` in at most `rows` lines, the last one ending in "…" when it
/// does not fit.
fn fitted(
    ui: &Ui,
    text: &str,
    font: FontId,
    ink: egui::Color32,
    width: f32,
    rows: usize,
) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple(text.to_owned(), font, ink, width);
    job.wrap.max_rows = rows;
    job.wrap.break_anywhere = false;
    job.wrap.overflow_character = Some('…');
    ui.fonts_mut(|f| f.layout_job(job))
}

/// A recent document on Home: its name, its folder, when it was last changed (already in words)
/// and, when the app has one, a thumbnail of it (see [`crate::thumbs`]), drawn
/// whole whatever its proportions. `icon` (a CAD icon) stands in for the thumbnail.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RecentDocument<'a> {
    pub name: &'a str,
    pub folder: &'a str,
    pub when: &'a str,
    pub icon: &'a str,
    pub thumbnail: Option<egui::TextureId>,
}

/// Where a texture goes to be seen whole and undistorted, centred in `frame`. One egui does not
/// know the size of (an app's own GPU texture) fills it.
fn whole_in(ui: &Ui, texture: egui::TextureId, frame: Rect) -> Rect {
    let size = ui.ctx().tex_manager().read().meta(texture).map(|m| m.size);
    match size {
        Some([w, h]) if w > 0 && h > 0 => {
            let size = vec2(w as f32, h as f32);
            let fit = (frame.width() / size.x).min(frame.height() / size.y);
            Rect::from_center_size(frame.center(), size * fit)
        }
        _ => frame,
    }
}

/// A recent document's row height.
pub const RECENT_ROW: f32 = 56.0;

/// Recent documents, newest first, one row each: thumbnail, name over folder, and the date in
/// Plex Mono at the right. `empty` is shown when there are none. Returns the index clicked.
pub fn recent_documents(
    ui: &mut Ui,
    look: &Look,
    list: &[RecentDocument],
    empty: &str,
) -> Option<usize> {
    recent_documents_with(ui, look, list, empty, |_, _| {})
}

/// [`recent_documents`], calling `on_item` with each row's index and response as it is drawn.
pub fn recent_documents_with(
    ui: &mut Ui,
    look: &Look,
    list: &[RecentDocument],
    empty: &str,
    mut on_item: impl FnMut(usize, &Response),
) -> Option<usize> {
    let p = &look.palette;
    if list.is_empty() {
        ui.label(
            RichText::new(empty)
                .font(body())
                .color(color(p.text_secondary)),
        );
        return None;
    }
    let width = ui.available_width();
    let date = if width >= 460.0 { 150.0 } else { 0.0 };
    let mut picked = None;
    for (i, doc) in list.iter().enumerate() {
        let (rect, resp) = ui.allocate_exact_size(vec2(width, RECENT_ROW), Sense::click());
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, doc.name));
        let painter = ui.painter();
        if resp.hovered() {
            painter.rect_filled(rect, layout::ROW_RADIUS + 2.0, color(p.control_bg_hover));
        }
        let thumb =
            Rect::from_min_size(pos2(rect.left() + 8.0, rect.top() + 7.0), vec2(64.0, 42.0));
        painter.rect(
            thumb,
            6.0,
            color(p.surface_sunken),
            Stroke::new(1.0, color(p.border_subtle)),
            StrokeKind::Inside,
        );
        if let Some(texture) = doc.thumbnail {
            painter.image(
                texture,
                whole_in(ui, texture, thumb.shrink(1.0)),
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        } else if let Some(glyph) = icons::get(doc.icon) {
            let g = Rect::from_center_size(thumb.center(), vec2(22.0, 22.0));
            icons::suite::paint_color_tool(
                painter,
                g,
                glyph,
                color(p.text_secondary),
                color(p.accent_default),
            );
        }
        let room = rect.right() - date - 12.0;
        let text = painter.with_clip_rect(
            Rect::from_min_max(rect.min, pos2(room, rect.bottom())).intersect(painter.clip_rect()),
        );
        text.text(
            pos2(thumb.right() + 14.0, rect.center().y - 9.0),
            Align2::LEFT_CENTER,
            doc.name,
            label(),
            color(p.text_primary),
        );
        text.text(
            pos2(thumb.right() + 14.0, rect.center().y + 10.0),
            Align2::LEFT_CENTER,
            doc.folder,
            caption(),
            color(p.text_secondary),
        );
        if date > 0.0 {
            painter.text(
                pos2(rect.right() - date, rect.center().y),
                Align2::LEFT_CENTER,
                doc.when,
                value_font(),
                color(p.text_secondary),
            );
        }
        on_item(i, &resp);
        if resp.clicked() {
            picked = Some(i);
        }
    }
    picked
}

#[cfg(test)]
mod shell_tests {
    use super::*;

    #[test]
    fn the_header_search_shows_its_words_whole_or_only_the_magnifier() {
        let middle = pos2(500.0, 22.0);
        let roomy = search_rect(middle, egui::Rangef::new(200.0, 900.0), 180.0);
        assert_eq!((roomy.center().x, roomy.width()), (500.0, 360.0));
        let tight = search_rect(middle, egui::Rangef::new(600.0, 800.0), 180.0);
        assert_eq!((tight.left(), tight.right()), (612.0, 792.0));
        // One point less than the words need.
        let alone = search_rect(middle, egui::Rangef::new(601.0, 800.0), 180.0);
        assert_eq!((alone.left(), alone.width()), (613.0, 30.0));
    }

    #[test]
    fn a_recent_thumbnail_is_seen_whole_and_undistorted() {
        let ctx = egui::Context::default();
        let page = ctx.load_texture(
            "page",
            egui::ColorImage::filled([100, 200], egui::Color32::WHITE),
            Default::default(),
        );
        let frame = Rect::from_min_size(pos2(10.0, 10.0), vec2(62.0, 40.0));
        let (mut upright, mut unknown) = (Rect::NOTHING, Rect::NOTHING);
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            upright = whole_in(ui, page.id(), frame);
            unknown = whole_in(ui, egui::TextureId::User(7), frame);
        });
        out.textures_delta.clear();
        assert_eq!(upright.size(), vec2(20.0, 40.0));
        assert_eq!(upright.center(), frame.center());
        assert_eq!(unknown, frame);
    }

    #[test]
    fn the_tab_row_draws_and_reports_no_click_without_input() {
        let ctx = egui::Context::default();
        let look = Look::new(crate::Mode::Dark.palette_with(crate::Accent::Abaco));
        let mut clicked = Some(9);
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            clicked = ribbon_tabs(ui, &look, &["Document", "Script"], Some(0), |_| {});
        });
        out.textures_delta.clear();
        assert_eq!(clicked, None);
    }

    #[test]
    fn a_field_stands_out_from_the_panel_and_from_a_raised_card() {
        for mode in [Mode::Dark, Mode::Light] {
            for accent in [crate::Accent::Forja, crate::Accent::Vortia] {
                let look = Look::new(palette(mode, accent));
                let fill = field(&look).fill;
                assert_ne!(fill, color(look.palette.surface_panel), "{mode:?}");
                assert_ne!(fill, color(look.palette.surface_raised), "{mode:?}");
            }
        }
    }

    #[test]
    fn flat_controls_removes_resting_outlines_only() {
        let mut v = egui::Visuals::dark();
        v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, egui::Color32::WHITE);
        v.widgets.active.bg_stroke = egui::Stroke::new(1.0, egui::Color32::WHITE);
        flat_controls(&mut v);
        assert_eq!(v.widgets.inactive.bg_stroke, egui::Stroke::NONE);
        assert_eq!(v.widgets.hovered.bg_stroke, egui::Stroke::NONE);
        assert_eq!(v.widgets.active.bg_stroke.width, 1.0);
    }
}
