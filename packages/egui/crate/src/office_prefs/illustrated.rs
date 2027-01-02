//! Small vector previews. Nothing is loaded from disk or rasterised at a fixed DPI.
use egui::{pos2, vec2, Color32, Painter, Rect, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo};

use crate::{for_egui::color, office::Look, Accent, Mode};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picture {
    System,
    Light,
    Dark,
    Wide,
    Standard,
    Sheet,
    Workbook,
    Auto,
    Portrait,
    Landscape,
}

/// Keep the command values independent of the translated captions.
pub fn theme_cards(
    ui: &mut Ui,
    look: &Look,
    title: &str,
    current: &str,
    labels: [&str; 3],
) -> Option<&'static str> {
    pictures(
        ui,
        look,
        title,
        current,
        &[
            ("system", labels[0], Picture::System),
            ("light", labels[1], Picture::Light),
            ("dark", labels[2], Picture::Dark),
        ],
    )
}

/// Draw outside a settings grid. All captions share the tallest line box in the row.
/// Changing the selection never changes the geometry, even with translated captions.
pub fn pictures<'a>(
    ui: &mut Ui,
    look: &Look,
    title: &str,
    current: &str,
    items: &[(&'a str, &str, Picture)],
) -> Option<&'a str> {
    if items.is_empty() {
        return None;
    }
    let p = &look.palette;
    let ink = color(p.text_primary);
    let accent = color(p.accent_default);
    let label = ui.label(egui::RichText::new(title).font(look.bold_font(14.0)).color(ink));
    let room = ui.available_width().max(1.0);
    let gap = 8.0;
    let cols = (((room + gap) / (104.0 + gap)).floor() as usize).clamp(1, items.len());
    let width = ((room + gap) / cols as f32 - gap).max(1.0);
    let mut picked = None;
    for row in items.chunks(cols) {
        let captions: Vec<_> = row
            .iter()
            .map(|(_, text, _)| {
                ui.painter().layout(text.to_string(), look.bold_font(13.0), ink, (width - 12.0).max(1.0))
            })
            .collect();
        let height = captions.iter().map(|g| g.size().y).fold(16.0, f32::max);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (&(value, name, picture), caption) in row.iter().zip(captions) {
                let (r, resp) = ui.allocate_exact_size(vec2(width, height + 80.0), Sense::click());
                let resp = resp.labelled_by(label.id);
                let selected = current == value;
                resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), selected, name));
                let pen = ui.painter_at(r);
                let fill = if selected {
                    p.accent_subtle
                } else if resp.hovered() {
                    p.control_bg_hover
                } else {
                    p.surface_sunken
                };
                pen.rect_filled(r, 12.0, color(fill));
                let edge = if resp.has_focus() {
                    Stroke::new(3.0, color(p.border_focus))
                } else if selected {
                    Stroke::new(2.0, accent)
                } else {
                    Stroke::new(1.0, color(p.border_subtle))
                };
                pen.rect_stroke(r, 12.0, edge, StrokeKind::Inside);
                let center = pos2(r.center().x, r.top() + 38.0);
                draw(&pen, center, picture, accent);
                if selected {
                    let mark = r.right_top() + vec2(-14.0, 14.0);
                    pen.circle_filled(mark, 8.0, accent);
                    let check = Stroke::new(1.8, color(p.text_on_accent));
                    let joint = mark + vec2(-1.0, 2.5);
                    pen.line_segment([mark + vec2(-4.0, -0.5), joint], check);
                    pen.line_segment([joint, mark + vec2(4.0, -3.0)], check);
                }
                let at = pos2(center.x - caption.size().x * 0.5, r.top() + 70.0);
                pen.galley(at, caption, ink);
                if resp.clicked() && !selected {
                    picked = Some(value);
                }
            }
        });
    }
    ui.add_space(10.0);
    picked
}

fn draw(pen: &Painter, center: egui::Pos2, picture: Picture, accent: Color32) {
    use Picture::*;
    let window = Rect::from_center_size(center, vec2(82.0, 50.0));
    if matches!(picture, System | Light | Dark) {
        for mode in [Mode::Light, Mode::Dark] {
            let dark = mode == Mode::Dark;
            if (dark && picture == Light) || (!dark && picture == Dark) {
                continue;
            }
            let mut clip = window;
            if picture == System {
                if dark {
                    clip.min.x = center.x;
                } else {
                    clip.max.x = center.x;
                }
            }
            let pen = pen.with_clip_rect(clip.intersect(pen.clip_rect()));
            let palette = mode.palette_with(Accent::Letra);
            let ink = color(palette.text_secondary);
            pen.rect_filled(window, 5.0, color(palette.surface_sunken));
            pen.rect_stroke(window, 5.0, Stroke::new(1.0, ink.gamma_multiply(0.35)), StrokeKind::Inside);
            let bar = Rect::from_min_size(window.min, vec2(82.0, 10.0));
            pen.rect_filled(bar, 3.0, accent);
            for x in [6.0, 11.0, 16.0] {
                pen.circle_filled(window.min + vec2(x, 5.0), 1.4, Color32::WHITE);
            }
            for y in [16.0, 23.0, 30.0, 37.0] {
                pen.rect_filled(Rect::from_min_size(window.min + vec2(5.0, y), vec2(13.0, 3.0)), 1.5, ink);
            }
            let page = Rect::from_center_size(center + vec2(8.0, 5.0), vec2(43.0, 32.0));
            pen.rect_filled(page, 2.0, color(palette.surface_panel));
            lines(&pen, page, accent, ink);
        }
        return;
    }
    let size = match picture {
        Wide => vec2(80.0, 45.0),
        Standard => vec2(60.0, 45.0),
        Sheet | Workbook => vec2(56.0, 40.0),
        Landscape => vec2(60.0, 42.0),
        _ => vec2(36.0, 51.0),
    };
    let page = Rect::from_center_size(center, size);
    let edge = Stroke::new(1.0, accent);
    let sheet = |r: Rect| {
        pen.rect_filled(r, 2.0, Color32::WHITE);
        pen.rect_stroke(r, 2.0, edge, StrokeKind::Inside);
    };
    if picture == Workbook {
        for n in [2.0, 1.0] {
            sheet(page.translate(vec2(4.0, -3.0) * n));
        }
    } else if picture == Auto {
        sheet(Rect::from_center_size(center, vec2(60.0, 38.0)));
    }
    sheet(page);
    if matches!(picture, Sheet | Workbook) {
        pen.rect_filled(Rect::from_min_size(page.min, vec2(size.x, 8.0)), 2.0, accent);
        for x in [14.0, 28.0, 42.0] {
            pen.vline(page.left() + x, page.y_range(), edge);
        }
        for y in [16.0, 24.0, 32.0] {
            pen.hline(page.x_range(), page.top() + y, edge);
        }
    } else {
        lines(pen, page, accent, Color32::from_gray(130));
    }
}

fn lines(pen: &Painter, page: Rect, accent: Color32, ink: Color32) {
    for (n, fraction) in [0.55, 0.95, 0.85, 0.65].into_iter().enumerate() {
        let start = page.min + vec2(5.0, 6.0 + n as f32 * page.height() / 5.0);
        let width = (page.width() - 10.0) * fraction;
        pen.rect_filled(Rect::from_min_size(start, vec2(width, 2.5)), 1.0, if n == 0 { accent } else { ink });
    }
}
