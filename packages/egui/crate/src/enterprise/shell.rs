//! The enterprise window of the 2027 redesign: a rail of sections at the left, the section's
//! sidebar, the page and the detail panel as islands with the same gap between all of them, and
//! settings as a whole page instead of a pop-up, so nothing resizes when the person changes pane.
//!
//! ```text
//! ┌──────────────────────────────────────────────────────────────────────────┐
//! │ ≡ ◆ App / Workspace ⌄      [ search           Ctrl K ]   ● (New) – ◻ ✕  │
//! ├──────┬───────────────┬──────────────────────────────┬────────────────────┤
//! │ rail │ section       │ page                         │ detail (optional)  │
//! │  ▣   │ sidebar       │                              │                    │
//! │  ⚙ ● │               │                              │                    │
//! └──────┴───────────────┴──────────────────────────────┴────────────────────┘
//! ```
//!
//! Like the rest of the suite the module only draws: labels arrive translated and the app acts on
//! what was clicked.

use egui::{
    pos2, vec2, Align, Align2, Color32, CornerRadius, FontId, Id, Layout, Rect, Response, RichText,
    Role, Sense, Stroke, StrokeKind, Ui, UiBuilder, WidgetInfo,
};

use super::{avatar, icon, layout as base, Account};
use crate::creator::{self as cr, Look};
use crate::for_egui::color;
use crate::{font_size, icons};

/// The redesign's measures, in points.
pub mod layout {
    /// The rail of sections.
    pub const RAIL: f32 = 68.0;
    /// A rail entry: an icon over its name.
    pub const RAIL_ITEM: f32 = 52.0;
    /// The section's sidebar.
    pub const SIDE: f32 = 244.0;
    /// The optional right island.
    pub const DETAIL: f32 = 312.0;
    /// The narrowest the page may get before the detail island, and then the sidebar, give way.
    pub const MIN_PAGE: f32 = 420.0;
    /// The column a settings page is laid out in.
    pub const SETTINGS_COLUMN: f32 = 720.0;
}

/// Where the window's parts go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Panes {
    pub bar: Rect,
    pub rail: Rect,
    /// The section's sidebar, when the app has one for this section and it fits.
    pub side: Option<Rect>,
    pub center: Rect,
    pub detail: Option<Rect>,
    /// The detail island was asked for but the window is too narrow for it: the app draws the
    /// detail in the page's place.
    pub squeezed: bool,
}

impl Panes {
    /// Split `full` into the bar, the rail and the islands, all `GAP` apart and `GAP` from the
    /// window's edges. `side` asks for the sidebar and `detail` for the right island.
    pub fn new(full: Rect, side: bool, detail: bool) -> Panes {
        let gap = base::GAP;
        let bar = full.with_max_y(full.top() + base::APP_BAR);
        let left = full.left() + gap;
        let right = (full.right() - gap).max(left);
        let top = bar.bottom();
        let bottom = (full.bottom() - gap).max(top);
        let column = |from: f32, to: f32| Rect::from_min_max(pos2(from, top), pos2(to, bottom));

        let rail = column(left, (left + layout::RAIL).min(right));
        let mut start = (rail.right() + gap).min(right);
        let side_fits = right - start > layout::SIDE + gap + layout::MIN_PAGE / 2.0;
        let side = (side && side_fits).then(|| column(start, start + layout::SIDE));
        if let Some(side) = side {
            start = (side.right() + gap).min(right);
        }
        let detail_fits = right - start >= layout::DETAIL + gap + layout::MIN_PAGE;
        let detail_rect = (detail && detail_fits).then(|| column(right - layout::DETAIL, right));
        let end = detail_rect.map_or(right, |r| (r.left() - gap).max(start));
        Panes {
            bar,
            rail,
            side,
            center: column(start, end),
            detail: detail_rect,
            squeezed: detail && detail_rect.is_none(),
        }
    }
}

/// One section of the rail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RailItem<'a> {
    /// An NDL icon name.
    pub icon: &'a str,
    pub label: &'a str,
    /// Things waiting there; 0 for none.
    pub badge: u32,
}

/// What the person clicked on the rail.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RailOut {
    /// The index of a section.
    pub item: Option<usize>,
    pub settings: bool,
    pub account: bool,
    /// Where the person's face was drawn, for an app that draws their picture over it.
    pub face: Option<Rect>,
}

/// What the foot of the rail shows: the settings entry and, under it, the person's face.
#[derive(Clone, Copy, Debug)]
pub struct RailFoot<'a> {
    pub settings: &'a str,
    /// Settings are on screen.
    pub in_settings: bool,
    pub account: Account<'a>,
    /// The accessible name of the face, such as "Your profile".
    pub account_label: &'a str,
}

/// The rail's content, inside its island: the sections from the top, settings and the person at
/// the foot. `selected` is the section on screen (none while in settings).
pub fn rail(
    ui: &mut Ui,
    look: &Look,
    items: &[RailItem<'_>],
    selected: Option<usize>,
    foot: &RailFoot<'_>,
) -> RailOut {
    let mut out = RailOut::default();
    let full = ui.max_rect();
    // Wide enough for the longest section name in the common languages.
    let width = (full.width() - 4.0).max(0.0);
    let x = full.left() + 2.0;
    let mut y = full.top() + 8.0;
    for (i, item) in items.iter().enumerate() {
        let rect = Rect::from_min_size(pos2(x, y), vec2(width, layout::RAIL_ITEM));
        let on = selected == Some(i) && !foot.in_settings;
        if rail_entry(ui, look, rect, item, on).clicked() {
            out.item = Some(i);
        }
        y = rect.bottom() + 4.0;
    }
    let face = 36.0;
    let face_rect = Rect::from_center_size(
        pos2(full.center().x, full.bottom() - 10.0 - face / 2.0),
        vec2(face, face),
    );
    let settings_rect = Rect::from_min_size(
        pos2(x, face_rect.top() - 6.0 - layout::RAIL_ITEM),
        vec2(width, layout::RAIL_ITEM),
    );
    // A window too short for everything keeps the sections and drops the foot's overlap.
    if settings_rect.top() >= y {
        let item = RailItem {
            icon: "settings",
            label: foot.settings,
            badge: 0,
        };
        if rail_entry(ui, look, settings_rect, &item, foot.in_settings).clicked() {
            out.settings = true;
        }
        ui.scope_builder(UiBuilder::new().max_rect(face_rect), |ui| {
            let a = &foot.account;
            avatar(ui, look, a.seed, a.name, face, a.online);
        });
        let open = ui
            .interact(face_rect, Id::unique("rail-account"), Sense::click())
            .on_hover_text(foot.account_label);
        open.widget_info(|| WidgetInfo::labeled(Role::Button, true, foot.account_label));
        if open.clicked() {
            out.account = true;
        }
        out.face = Some(face_rect);
    }
    out
}

fn rail_entry(
    ui: &mut Ui,
    look: &Look,
    rect: Rect,
    item: &RailItem<'_>,
    selected: bool,
) -> Response {
    let p = &look.palette;
    let response = ui.interact(rect, Id::unique(("rail", item.label)), Sense::click());
    let radius = CornerRadius::same(12);
    let fill = if selected {
        color(p.accent_subtle)
    } else if response.hovered() {
        color(p.control_bg_hover)
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, radius, fill);
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            radius,
            Stroke::new(2.0, color(p.border_focus)),
            StrokeKind::Inside,
        );
    }
    let ink = color(if selected {
        p.text_primary
    } else {
        p.text_secondary
    });
    let glyph = Rect::from_center_size(pos2(rect.center().x, rect.top() + 19.0), vec2(22.0, 22.0));
    if let Some(i) = icons::get(item.icon) {
        icons::suite::paint_tool(ui.painter(), glyph, i, ink, color(p.accent_default));
    }
    let mut job = egui::text::LayoutJob::simple_singleline(
        item.label.to_owned(),
        if selected {
            FontId::new(10.5, look.strong.clone())
        } else {
            FontId::proportional(10.5)
        },
        ink,
    );
    job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width());
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(
        pos2(
            rect.center().x - galley.size().x / 2.0,
            rect.bottom() - 7.0 - galley.size().y,
        ),
        galley,
        ink,
    );
    if item.badge > 0 {
        let text = if item.badge > 99 {
            "99+".to_owned()
        } else {
            item.badge.to_string()
        };
        let galley = ui.painter().layout_no_wrap(
            text,
            FontId::new(10.0, look.strong.clone()),
            color(p.text_on_accent),
        );
        let size = vec2((galley.size().x + 8.0).max(16.0), 16.0);
        let pill = Rect::from_min_size(pos2(rect.right() - size.x - 4.0, rect.top() + 3.0), size);
        ui.painter()
            .rect_filled(pill, CornerRadius::same(8), color(p.accent_default));
        ui.painter().galley(
            pill.center() - galley.size() / 2.0,
            galley,
            color(p.text_on_accent),
        );
    }
    let name = if item.badge > 0 {
        format!("{} ({})", item.label, item.badge)
    } else {
        item.label.to_owned()
    };
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, selected, &name));
    response
}

/// The head of a section's sidebar: its name, large, and the button that makes something new
/// there. True when that button was clicked.
pub fn side_title(ui: &mut Ui, look: &Look, title: &str, new: Option<&str>) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        ui.set_height(34.0);
        ui.add_space(8.0);
        ui.label(
            RichText::new(title)
                .size(17.0)
                .strong()
                .color(color(look.palette.text_primary)),
        );
        if let Some(label) = new {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                clicked = super::icon_button(ui, look, "new-item", label, false).clicked();
            });
        }
    });
    ui.add_space(4.0);
    clicked
}

/// The workspace after the app's name in the bar: "/ Name ⌄", opening `menu`.
pub fn bar_workspace(
    ui: &mut Ui,
    look: &Look,
    name: &str,
    label: &str,
    menu: impl FnOnce(&mut Ui),
) -> Response {
    let p = &look.palette;
    ui.label(RichText::new("/").color(color(p.text_tertiary)));
    let mut job = egui::text::LayoutJob::simple_singleline(
        name.to_owned(),
        FontId::new(font_size::BODY, look.strong.clone()),
        color(p.text_primary),
    );
    job.wrap = egui::text::TextWrapping::truncate_at_width(180.0);
    let galley = ui.painter().layout_job(job);
    let size = vec2(galley.size().x + 30.0, base::ICON_BUTTON);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(cr::layout::CONTROL_RADIUS),
            color(p.control_bg_hover),
        );
    }
    ui.painter().galley(
        pos2(rect.left() + 8.0, rect.center().y - galley.size().y / 2.0),
        galley,
        color(p.text_primary),
    );
    if let Some(chevron) = icons::get("chevron-down") {
        let r =
            Rect::from_center_size(pos2(rect.right() - 11.0, rect.center().y), vec2(10.0, 10.0));
        icons::paint(
            ui.painter(),
            r,
            chevron,
            icons::Style::bold(color(p.text_tertiary)),
        );
    }
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    egui::Popup::menu(&response).show(|ui| {
        ui.set_min_width(220.0);
        menu(ui);
    });
    response
}

/// The bar's search field with its keyboard shortcut shown inside, centred in the window.
pub fn bar_search(
    ui: &mut Ui,
    look: &Look,
    text: &mut String,
    hint: &str,
    keys: &str,
    trailing: f32,
) -> Response {
    let rest = ui.available_width();
    let width = (rest - trailing).clamp(160.0, 480.0);
    let full = ui.ctx().content_rect().center().x;
    let left = ui.cursor().left();
    let lead = (full - width / 2.0 - left)
        .min(rest - trailing - width)
        .max(8.0);
    ui.add_space(lead);
    let response = super::search_field(ui, look, text, hint, width);
    if text.is_empty() && !response.has_focus() && !keys.is_empty() {
        let p = &look.palette;
        let galley = ui.painter().layout_no_wrap(
            keys.to_owned(),
            FontId::proportional(font_size::CAPTION),
            color(p.text_secondary),
        );
        let size = galley.size() + vec2(12.0, 4.0);
        let chip = Rect::from_min_size(
            pos2(
                response.rect.right() - size.x - 2.0,
                response.rect.center().y - size.y / 2.0,
            ),
            size,
        );
        ui.painter()
            .rect_filled(chip, CornerRadius::same(6), color(p.control_bg_hover));
        ui.painter().galley(
            chip.center() - galley.size() / 2.0,
            galley,
            color(p.text_secondary),
        );
    }
    response
}

/// One entry of the settings sidebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SettingsEntry<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub icon: &'a str,
}

/// The settings sidebar: groups with a heading, and their entries. Returns the entry clicked.
pub fn settings_nav<'a>(
    ui: &mut Ui,
    look: &Look,
    groups: &[(&str, &[SettingsEntry<'a>])],
    selected: &str,
) -> Option<&'a str> {
    let mut clicked = None;
    for (heading, entries) in groups {
        if entries.is_empty() {
            continue;
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            ui.label(
                RichText::new(*heading)
                    .size(font_size::SMALL)
                    .strong()
                    .color(color(look.palette.text_tertiary)),
            );
        });
        ui.add_space(2.0);
        for entry in *entries {
            let row = super::Row::new(entry.label)
                .icon(entry.icon)
                .selected(entry.id == selected);
            if row.show(ui, look).clicked() {
                clicked = Some(entry.id);
            }
        }
    }
    clicked
}

/// A page inside the centre island: its title and a line under it, then `add`, in a column that
/// stays the same width and in the same place whatever it holds, scrolling when it is long.
/// `salt` keeps each page's scroll position apart.
pub fn page(
    ui: &mut Ui,
    look: &Look,
    salt: &str,
    title: &str,
    subtitle: &str,
    add: impl FnOnce(&mut Ui),
) {
    let full = ui.max_rect();
    egui::ScrollArea::vertical()
        .id_salt(("nodalia-page", salt))
        .auto_shrink([false, false])
        .max_height(full.height())
        .show(ui, |ui| {
            let room = ui.available_width() - 48.0;
            let width = room.clamp(0.0, layout::SETTINGS_COLUMN);
            let side = ((ui.available_width() - width) / 2.0).max(0.0);
            let top = ui.cursor().top();
            let left = ui.cursor().left() + side;
            let column = Rect::from_min_size(pos2(left, top), vec2(width, f32::INFINITY));
            let inner = ui.scope_builder(
                UiBuilder::new()
                    .max_rect(column)
                    .layout(Layout::top_down(Align::Min)),
                |ui| {
                    ui.set_width(width);
                    ui.add_space(24.0);
                    ui.label(
                        RichText::new(title)
                            .size(22.0)
                            .strong()
                            .color(color(look.palette.text_primary)),
                    );
                    if !subtitle.is_empty() {
                        ui.label(RichText::new(subtitle).color(color(look.palette.text_secondary)));
                    }
                    ui.add_space(16.0);
                    add(ui);
                    ui.add_space(24.0);
                },
            );
            ui.allocate_rect(inner.response.rect, Sense::hover());
        });
}

/// A group of related rows: a sunken rounded surface with a hairline.
pub fn card<R>(ui: &mut Ui, look: &Look, add: impl FnOnce(&mut Ui) -> R) -> R {
    let p = &look.palette;
    let out = egui::Frame::NONE
        .fill(color(p.surface_sunken))
        .stroke(Stroke::new(1.0, color(p.border_subtle)))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(16)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        });
    ui.add_space(12.0);
    out.inner
}

/// A row in a list of the page or a side panel: an icon, a title and a second line, with `end`
/// drawn at the right. The whole row is clickable.
pub fn list_row(
    ui: &mut Ui,
    look: &Look,
    id: impl std::hash::Hash + std::fmt::Debug,
    glyph: &str,
    title: &str,
    detail: &str,
    end: impl FnOnce(&mut Ui),
) -> Response {
    let p = &look.palette;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::hover());
    let response = ui.interact(rect, Id::unique(("list-row", id)), Sense::click());
    let radius = CornerRadius::same(cr::layout::CONTROL_RADIUS);
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, radius, color(p.control_bg_hover));
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            radius,
            Stroke::new(2.0, color(p.border_focus)),
            StrokeKind::Inside,
        );
    }
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.shrink2(vec2(10.0, 0.0)))
            .layout(Layout::left_to_right(Align::Center)),
    );
    icon(&mut child, glyph, 20.0, color(p.text_secondary));
    child.add_space(10.0);
    child.with_layout(Layout::right_to_left(Align::Center), |ui| {
        end(ui);
        ui.add_space(8.0);
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            ui.vertical(|ui| {
                let offset = if detail.is_empty() { 14.0 } else { 6.0 };
                ui.add_space(offset);
                ui.add(
                    egui::Label::new(RichText::new(title).strong().color(color(p.text_primary)))
                        .truncate()
                        .selectable(false),
                );
                if !detail.is_empty() {
                    ui.add(
                        egui::Label::new(
                            RichText::new(detail)
                                .size(font_size::SMALL)
                                .color(color(p.text_secondary)),
                        )
                        .truncate()
                        .selectable(false),
                    );
                }
            });
        });
    });
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, title));
    response
}

/// Tabs at the head of a side panel, all the same width. Returns the tab clicked.
pub fn tabs(ui: &mut Ui, look: &Look, labels: &[&str], selected: usize) -> Option<usize> {
    let p = &look.palette;
    let mut clicked = None;
    let count = labels.len().max(1) as f32;
    let (track, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
    ui.painter()
        .rect_filled(track, CornerRadius::same(10), color(p.surface_sunken));
    let inner = track.shrink(3.0);
    let width = inner.width() / count;
    for (i, label) in labels.iter().enumerate() {
        let rect = Rect::from_min_size(
            pos2(inner.left() + width * i as f32, inner.top()),
            vec2(width, inner.height()),
        );
        let response = ui.interact(rect, Id::unique(("panel-tab", *label)), Sense::click());
        let on = i == selected;
        if on {
            ui.painter()
                .rect_filled(rect, CornerRadius::same(8), color(p.surface_panel));
        } else if response.hovered() {
            ui.painter()
                .rect_filled(rect, CornerRadius::same(8), color(p.control_bg_hover));
        }
        let ink = color(if on { p.text_primary } else { p.text_secondary });
        let font = if on {
            FontId::new(font_size::SMALL, look.strong.clone())
        } else {
            FontId::proportional(font_size::SMALL)
        };
        ui.painter()
            .text(rect.center(), Align2::CENTER_CENTER, *label, font, ink);
        response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, *label));
        if response.clicked() {
            clicked = Some(i);
        }
    }
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(width: f32) -> Rect {
        Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 800.0))
    }

    #[test]
    fn every_island_is_one_gap_from_the_next_and_from_the_window() {
        let p = Panes::new(window(1440.0), true, true);
        let gap = base::GAP;
        let side = p.side.expect("room for the sidebar");
        let detail = p.detail.expect("room for the detail");
        assert_eq!(p.rail.left(), gap);
        assert_eq!(side.left() - p.rail.right(), gap);
        assert_eq!(p.center.left() - side.right(), gap);
        assert_eq!(detail.left() - p.center.right(), gap);
        assert_eq!(1440.0 - detail.right(), gap);
        assert_eq!(800.0 - p.center.bottom(), gap);
        assert!(!p.squeezed);
    }

    #[test]
    fn a_narrow_window_gives_up_the_detail_and_keeps_the_page_inside() {
        let p = Panes::new(window(900.0), true, true);
        assert!(p.detail.is_none());
        assert!(p.squeezed);
        assert!(p.center.width() >= layout::MIN_PAGE);
        assert!(p.center.right() <= 900.0 - base::GAP);
    }

    #[test]
    fn a_tiny_window_never_makes_an_inside_out_island() {
        for width in [0.0, 60.0, 200.0, 420.0] {
            let p = Panes::new(window(width), true, true);
            assert!(p.center.width() >= 0.0, "{width}: {:?}", p.center);
            assert!(p.rail.width() >= 0.0);
        }
    }

    #[test]
    fn a_page_is_the_same_column_whatever_it_holds() {
        let ctx = egui::Context::default();
        let look = Look::new(*crate::Mode::Light.palette());
        let mut seen = Vec::new();
        for rows in [1, 60] {
            let mut at = Rect::NOTHING;
            for _ in 0..3 {
                let input = egui::RawInput {
                    screen_rect: Some(window(1100.0)),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    page(ui, &look, "test", "Title", "Line", |ui| {
                        at = ui.max_rect();
                        for _ in 0..rows {
                            ui.label("row");
                        }
                    });
                });
                out.textures_delta.clear();
            }
            seen.push((at.left(), at.width()));
        }
        assert_eq!(seen[0], seen[1]);
    }
}
