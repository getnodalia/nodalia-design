//! The Office suite's coloured icons under their older names: these functions paint the
//! [`suite`](super::suite) drawings in the colours of what they show.

use egui::{Color32, Painter, Rect};

use super::suite::{self, Colors, Finish};

/// Paints the drawing tool called `name` (`pen`, `pencil`, `highlight`) with its body, or the
/// highlighter's tip and stroke, in the colour it draws in, so a black pen, a red pen and a yellow
/// highlighter are told apart. False, with nothing painted, for any other name.
pub fn paint_tinted(p: &Painter, rect: Rect, name: &str, tint: Color32, ink: Color32) -> bool {
    let dark = p.ctx().global_style().visuals.dark_mode;
    let tint = Some(visible(tint, dark));
    let mut colors = Colors::new(dark, ink);
    match name {
        "pen" => (colors.body, colors.node) = (tint, Some(colors.second)),
        "pencil" => colors.body = tint,
        "highlight" => colors.node = tint,
        _ => return false,
    }
    let Some(icon) = suite::get(name) else {
        return false;
    };
    suite::paint(p, rect, icon, Finish::Color, &colors);
    true
}

/// `tint`, moved to a grey when it is so near the colour of the interface that the tool would not
/// show: black in the dark theme and white in the light one.
fn visible(tint: Color32, dark: bool) -> Color32 {
    let light = tint.r().max(tint.g()).max(tint.b());
    let least = tint.r().min(tint.g()).min(tint.b());
    if dark && light < 72 {
        Color32::from_rgb(0x5C, 0x64, 0x76)
    } else if !dark && least > 224 {
        Color32::from_rgb(0xC3, 0xC9, 0xD4)
    } else {
        tint
    }
}

/// Whether the icon called `name` has a coloured drawing.
pub fn is_composed(name: &str) -> bool {
    suite::get(name).is_some()
}

/// Paints the coloured icon called `name` into the square `rect`. False, with nothing painted, when
/// there is no such drawing.
pub fn paint_composed(p: &Painter, rect: Rect, name: &str, ink: Color32, dark: bool) -> bool {
    let Some(icon) = suite::get(name) else {
        return false;
    };
    suite::paint(p, rect, icon, Finish::Color, &Colors::new(dark, ink));
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drawing_tool_is_painted_with_the_colour_it_draws_in() {
        let ctx = egui::Context::default();
        let red = Color32::from_rgb(200, 30, 40);
        let mut painted = Vec::new();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let rect = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(28.0, 28.0));
            for name in ["pen", "pencil", "highlight", "save"] {
                painted.push(paint_tinted(ui.painter(), rect, name, red, Color32::BLACK));
            }
        });
        out.textures_delta.clear();
        assert_eq!(painted, [true, true, true, false]);
        let tinted = out.shapes.iter().filter(|s| match &s.shape {
            egui::Shape::Mesh(mesh) => mesh.vertices.iter().any(|v| v.color == red),
            _ => false,
        });
        assert!(tinted.count() >= 3);
    }

    #[test]
    fn a_black_pen_shows_on_dark_and_a_white_one_on_light() {
        let red = Color32::from_rgb(200, 30, 40);
        for dark in [false, true] {
            assert_eq!(visible(red, dark), red);
        }
        assert_eq!(visible(Color32::BLACK, false), Color32::BLACK);
        assert_ne!(visible(Color32::BLACK, true), Color32::BLACK);
        assert_ne!(visible(Color32::WHITE, false), Color32::WHITE);
    }
}
