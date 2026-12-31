// SPDX-License-Identifier: MIT
//! The section sidebar of a settings window: an optional search field, then the sections in
//! groups, each a row with an icon and a label. It is what Preferences uses in every engineering
//! app, so the window reads the same in Torno, Vortia, Forja, Circuito and Ábaco.
//!
//! The module only draws and reports the click. The app owns the selection, the pages and what a
//! search matches.

use egui::{
    pos2, vec2, Align2, FontId, Rect, Response, RichText, Role, Sense, Stroke, StrokeKind,
    TextEdit, Ui, WidgetInfo,
};

use super::{body, caption, family, layout, Look, SEMIBOLD};
use crate::{for_egui::color, icons};

/// One section of the window.
#[derive(Clone, Debug, PartialEq)]
pub struct Section<'a> {
    /// An NDL icon name; an unknown name draws no icon.
    pub icon: &'a str,
    /// The label, already translated.
    pub label: &'a str,
    /// The heading of the group this section starts, already translated.
    pub group: Option<&'a str>,
}

/// Height of a section row.
pub const SECTION_ROW: f32 = 30.0;

/// The search field of a settings window: a rounded field with a magnifier, no outline.
/// Returns the text edit's response.
pub fn search_field(ui: &mut Ui, look: &Look, text: &mut String, hint: &str) -> Response {
    let p = &look.palette;
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 32.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, layout::ROW_RADIUS, color(p.control_field_bg));
    if let Some(glyph) = icons::get("search") {
        let r = Rect::from_center_size(pos2(rect.left() + 16.0, rect.center().y), vec2(14.0, 14.0));
        super::paint_system(ui.painter(), r, look, glyph, color(p.text_tertiary));
    }
    let inner = Rect::from_min_max(pos2(rect.left() + 30.0, rect.top()), rect.right_bottom());
    ui.put(
        inner,
        TextEdit::singleline(text)
            .hint_text(RichText::new(hint).color(color(p.text_tertiary)))
            .font(body())
            .frame(egui::Frame::NONE)
            .align(egui::Align2::LEFT_CENTER)
            .desired_width(inner.width() - 6.0),
    )
}

/// What [`section_nav`] reports.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NavOutput {
    /// The index clicked this frame; the caller stores it.
    pub clicked: Option<usize>,
    /// The rectangle of every row, in section order (for tests and automation).
    pub rows: Vec<Rect>,
}

/// Draws the sections as rows, with a small caption where a group starts, the way Home draws its
/// own: line icons in the ink of the words, and on the selected row the accent's soft tint, an
/// edge in the accent and semibold words. Returns the index clicked this frame, if any; the
/// caller stores it.
pub fn section_nav(ui: &mut Ui, look: &Look, selected: usize, sections: &[Section]) -> NavOutput {
    let p = &look.palette;
    let mut out = NavOutput::default();
    for (index, section) in sections.iter().enumerate() {
        if let Some(group) = section.group {
            ui.add_space(if index == 0 { 2.0 } else { 12.0 });
            let (rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::hover());
            ui.painter().text(
                pos2(rect.left() + 10.0, rect.center().y),
                Align2::LEFT_CENTER,
                group,
                caption(),
                color(p.text_secondary),
            );
        }
        let on = index == selected;
        let (rect, resp) =
            ui.allocate_exact_size(vec2(ui.available_width(), SECTION_ROW), Sense::click());
        resp.widget_info(|| WidgetInfo::selected(Role::Tab, true, on, section.label));
        let painter = ui.painter();
        if on {
            painter.rect_filled(rect, layout::ROW_RADIUS, color(p.accent_subtle));
            let edge =
                Rect::from_min_size(rect.min + vec2(0.0, 7.0), vec2(3.0, rect.height() - 14.0));
            painter.rect_filled(edge, 1.5, color(p.accent_default));
        } else if resp.hovered() {
            painter.rect_filled(rect, layout::ROW_RADIUS, color(p.control_bg_hover));
        }
        if resp.has_focus() {
            let ring = Stroke::new(2.0, color(p.accent_default));
            painter.rect_stroke(rect, layout::ROW_RADIUS, ring, StrokeKind::Inside);
        }
        let ink = color(p.text_primary);
        let strong = FontId::new(super::size::BODY, family(Some(SEMIBOLD)));
        if let Some(glyph) = icons::get(section.icon) {
            let at = pos2(rect.left() + 19.0, rect.center().y);
            let r = Rect::from_center_size(at, vec2(16.0, 16.0));
            icons::paint(painter, r, glyph, icons::Style::regular(ink));
        }
        painter.text(
            pos2(rect.left() + 38.0, rect.center().y),
            Align2::LEFT_CENTER,
            section.label,
            if on { strong } else { body() },
            ink,
        );
        if resp.clicked() {
            out.clicked = Some(index);
        }
        out.rows.push(rect);
        ui.add_space(2.0);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Accent, Mode};

    fn run(selected: usize, sections: &[Section]) -> (NavOutput, f32) {
        let ctx = egui::Context::default();
        let look = Look::new(Mode::Dark.palette_with(Accent::Torno));
        let mut out = (NavOutput::default(), 0.0);
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(300.0, 600.0))),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            let top = ui.cursor().top();
            out.0 = section_nav(ui, &look, selected, sections);
            out.1 = ui.cursor().top() - top;
        });
        output.textures_delta.clear();
        out
    }

    #[test]
    fn rows_and_group_captions_take_their_height() {
        let sections = [
            Section {
                icon: "settings",
                label: "General",
                group: Some("App"),
            },
            Section {
                icon: "",
                label: "Mouse",
                group: None,
            },
            Section {
                icon: "",
                label: "Sketch",
                group: Some("Design"),
            },
        ];
        let (nav, height) = run(0, &sections);
        assert_eq!(nav.clicked, None);
        assert_eq!(nav.rows.len(), 3);
        // Three rows plus two captions and their gaps.
        assert!(height > 3.0 * SECTION_ROW + 2.0 * 20.0, "{height}");
    }

    #[test]
    fn an_empty_list_draws_nothing() {
        assert_eq!(run(0, &[]), (NavOutput::default(), 0.0));
    }
}
