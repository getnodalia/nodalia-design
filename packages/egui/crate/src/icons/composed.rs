//! The Office suite's coloured icons under their older names: these functions paint the
//! [`suite`](super::suite) drawings in the colours of what they show.

use egui::{Color32, Painter, Rect};

use super::suite::{self, Colors, Finish};

/// The tools that draw in a colour of their own.
const TINTED: [&str; 3] = ["highlight", "pen", "pencil"];

/// Paints the drawing tool called `name` (`pen`, `pencil`, `highlight`) with its tip in the colour
/// it draws in, so a black pen, a red pen and a yellow highlighter are told apart. False, with
/// nothing painted, for any other name.
pub fn paint_tinted(p: &Painter, rect: Rect, name: &str, tint: Color32, ink: Color32) -> bool {
    let Some(icon) = suite::get(name).filter(|_| TINTED.contains(&name)) else {
        return false;
    };
    let dark = p.ctx().global_style().visuals.dark_mode;
    let colors = Colors::new(dark, ink).with_node(tint);
    suite::paint(p, rect, icon, Finish::Color, &colors);
    true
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
}
