//! Ribbon parts that hold more than the ribbon has room for: a **split tool** (one tool with its
//! variants behind an arrow) and a **group with a panel** (the group's caption opens the rest of
//! its tools).
//!
//! Both draw with the same parts as the rest of the ribbon (`ribbon_tool`, `ribbon_group`,
//! [`menu`]), so an app adds an arrow to a tool or a group without a new look. The module only
//! draws: the app decides which variant the tool runs, builds the menu rows and acts on the
//! responses.
//!
//! ```no_run
//! # fn draw(ui: &mut egui::Ui) {
//! use nodalia_theme::engineering::{self as eng, menu, Look, SplitTool};
//! use nodalia_theme::{Accent, Mode};
//!
//! let look = Look::new(Mode::Dark.palette_with(Accent::Forja));
//! let tool = SplitTool { icon: "rectangle", text: "Rectangle", menu_label: "More shapes", active: false };
//! let out = eng::ribbon_split_tool(ui, &look, &tool, |ui| {
//!     if menu::item(ui, &look, &menu::Item::new("Polygon").icon("polygon")).clicked() {
//!         ui.close(); // run the Polygon command, and let the tool remember it if the app wants
//!     }
//! });
//! if out.run.clicked() { /* run the tool's current variant */ }
//! # }
//! ```

use egui::{
    pos2, vec2, Align2, FontFamily, FontId, Rect, Response, Role, Sense, Stroke, Ui, WidgetInfo,
};

use super::{caption, layout, menu, size, Look};
use crate::{for_egui::color, icons};

/// The part of a large split tool that runs it: the icon. The rest (label and arrow) is the menu.
const RUN_HEIGHT: f32 = 30.0;
/// Width of the arrow's room next to a large tool's label and of a small tool's arrow half.
const ARROW: f32 = 12.0;
/// A small tool's square.
const SMALL: f32 = 24.0;

/// A large ribbon tool that stands for a family of commands.
#[derive(Clone, Debug, PartialEq)]
pub struct SplitTool<'a> {
    /// An NDL icon name.
    pub icon: &'a str,
    /// The label under the icon, already translated.
    pub text: &'a str,
    /// What the arrow does, for a screen reader ("More rectangle tools"), already translated.
    pub menu_label: &'a str,
    /// Drawn as the current tool.
    pub active: bool,
}

/// The two halves of a split tool. `run.clicked()` runs the tool's current variant; the menu half
/// opens the variants by itself, so `menu.clicked()` is only a signal that it was pressed.
#[derive(Debug)]
pub struct SplitOut {
    pub run: Response,
    pub menu: Response,
}

fn fill(ui: &Ui, rect: Rect, on: bool, look: &Look) {
    if on {
        ui.painter().rect_filled(
            rect,
            layout::ROW_RADIUS,
            color(look.palette.control_bg_hover),
        );
    }
}

fn chevron(ui: &Ui, look: &Look, at: egui::Pos2) {
    if let Some(glyph) = icons::get("chevron-down") {
        icons::paint(
            ui.painter(),
            Rect::from_center_size(at, vec2(10.0, 10.0)),
            glyph,
            icons::Style::bold(color(look.palette.text_secondary)),
        );
    }
}

fn variants_open(ui: &Ui, button: &Response) -> bool {
    egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(button))
}

fn open_variants(menu: &Response, look: &Look, variants: impl FnOnce(&mut Ui)) {
    menu::popup(egui::Popup::menu(menu), look).show(|ui| {
        ui.set_min_width(menu::metric::MIN_WIDTH);
        variants(ui);
    });
}

/// A large ribbon tool with an arrow: the icon runs the tool, the label row with its arrow opens
/// `variants` (menu rows, built only while the menu is open).
pub fn ribbon_split_tool(
    ui: &mut Ui,
    look: &Look,
    tool: &SplitTool,
    variants: impl FnOnce(&mut Ui),
) -> SplitOut {
    let p = &look.palette;
    let font = FontId::new(size::CAPTION + 0.5, FontFamily::Proportional);
    let galley = ui.painter().layout_no_wrap(
        tool.text.to_owned(),
        font.clone(),
        egui::Color32::PLACEHOLDER,
    );
    let width = layout::TOOL.x.max(galley.size().x + 14.0 + ARROW);
    let id = ui.next_auto_id();
    let (cell, _) = ui.allocate_exact_size(vec2(width, layout::TOOL.y), Sense::hover());
    let run_rect = Rect::from_min_size(cell.min, vec2(width, RUN_HEIGHT));
    let menu_rect = Rect::from_min_max(pos2(cell.left(), cell.top() + RUN_HEIGHT), cell.max);
    let run = ui.interact(run_rect, id.with("run"), Sense::click());
    let menu = ui.interact(menu_rect, id.with("menu"), Sense::click());
    run.widget_info(|| WidgetInfo::selected(Role::Button, true, tool.active, tool.text));
    menu.widget_info(|| WidgetInfo::labeled(Role::Button, true, tool.menu_label));

    let menu_open = variants_open(ui, &menu);
    if tool.active {
        ui.painter()
            .rect_filled(cell, layout::ROW_RADIUS, color(p.accent_subtle));
    }
    fill(ui, run_rect, run.hovered() && !tool.active, look);
    fill(
        ui,
        menu_rect,
        (menu.hovered() || menu_open) && !tool.active,
        look,
    );
    if let Some(glyph) = icons::get(tool.icon) {
        let r = Rect::from_center_size(pos2(cell.center().x, cell.top() + 16.0), vec2(22.0, 22.0));
        let style = icons::Style {
            accent: Some(color(p.accent_default)),
            ..icons::Style::regular(color(p.text_primary))
        };
        icons::paint(ui.painter(), r, glyph, style);
    }
    let text_w = galley.size().x;
    let y = cell.bottom() - 9.0;
    let start = cell.center().x - (text_w + ARROW - 2.0) / 2.0;
    ui.painter().text(
        pos2(start, y),
        Align2::LEFT_CENTER,
        tool.text,
        font,
        color(p.text_primary),
    );
    chevron(ui, look, pos2(start + text_w + 7.0, y + 0.5));
    open_variants(&menu, look, variants);
    SplitOut { run, menu }
}

/// A small ribbon tool with an arrow: a 24 pt square that runs the tool and a narrow arrow beside
/// it that opens `variants`.
pub fn ribbon_small_split_tool(
    ui: &mut Ui,
    look: &Look,
    tool: &SplitTool,
    variants: impl FnOnce(&mut Ui),
) -> SplitOut {
    let p = &look.palette;
    let id = ui.next_auto_id();
    let (cell, _) = ui.allocate_exact_size(vec2(SMALL + ARROW, SMALL), Sense::hover());
    let run_rect = Rect::from_min_size(cell.min, vec2(SMALL, SMALL));
    let menu_rect = Rect::from_min_max(pos2(cell.left() + SMALL, cell.top()), cell.max);
    let run = ui.interact(run_rect, id.with("run"), Sense::click());
    let menu = ui.interact(menu_rect, id.with("menu"), Sense::click());
    run.widget_info(|| WidgetInfo::selected(Role::Button, true, tool.active, tool.text));
    menu.widget_info(|| WidgetInfo::labeled(Role::Button, true, tool.menu_label));
    let menu_open = variants_open(ui, &menu);
    if tool.active {
        ui.painter()
            .rect_filled(run_rect, layout::ROW_RADIUS, color(p.accent_subtle));
    }
    fill(ui, run_rect, run.hovered() && !tool.active, look);
    fill(ui, menu_rect, menu.hovered() || menu_open, look);
    if let Some(glyph) = icons::get(tool.icon) {
        let style = icons::Style {
            accent: Some(color(p.accent_default)),
            ..icons::Style::regular(color(p.text_primary))
        };
        icons::paint(ui.painter(), run_rect.shrink(4.0), glyph, style);
    }
    chevron(ui, look, menu_rect.center());
    open_variants(&menu, look, variants);
    SplitOut { run, menu }
}

/// What [`ribbon_group_more`] returns: whatever the tools returned, and the caption's response
/// (`clicked()` when the panel was asked to open or close).
pub struct GroupOut<R> {
    pub inner: R,
    pub caption: Response,
}

/// A ribbon group whose caption is a button with an arrow: it opens `more`, a panel under the
/// group with the tools that do not fit in the row (menu rows, built only while it is open).
/// `more_label` names the caption button for a screen reader ("More drawing tools").
pub fn ribbon_group_more<R>(
    ui: &mut Ui,
    look: &Look,
    name: &str,
    more_label: &str,
    tools: impl FnOnce(&mut Ui) -> R,
    more: impl FnOnce(&mut Ui),
) -> GroupOut<R> {
    let p = &look.palette;
    let (inner, caption_resp) = ui
        .vertical(|ui| {
            ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
            let row = ui.horizontal(tools);
            ui.add_space(2.0);
            let galley =
                ui.painter()
                    .layout_no_wrap(name.to_owned(), caption(), color(p.text_secondary));
            let label_w = galley.size().x + ARROW;
            let width = row.response.rect.width().max(label_w + 8.0);
            let (rect, resp) =
                ui.allocate_exact_size(vec2(width, galley.size().y + 2.0), Sense::click());
            resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, more_label));
            let open = variants_open(ui, &resp);
            let pill = Rect::from_center_size(rect.center(), vec2(label_w + 8.0, rect.height()));
            fill(ui, pill, resp.hovered() || open, look);
            let start = rect.center().x - label_w / 2.0;
            ui.painter().galley(
                pos2(start, rect.center().y - galley.size().y / 2.0),
                galley.clone(),
                color(p.text_secondary),
            );
            chevron(
                ui,
                look,
                pos2(start + galley.size().x + 7.0, rect.center().y + 0.5),
            );
            open_variants(&resp, look, more);
            (row.inner, resp)
        })
        .inner;
    let (rect, _) = ui.allocate_exact_size(vec2(9.0, layout::TOOL.y + 14.0), Sense::hover());
    ui.painter().line_segment(
        [
            pos2(rect.center().x, rect.top() + 6.0),
            pos2(rect.center().x, rect.bottom() - 4.0),
        ],
        Stroke::new(1.0, color(super::group_divider(p))),
    );
    GroupOut {
        inner,
        caption: caption_resp,
    }
}
