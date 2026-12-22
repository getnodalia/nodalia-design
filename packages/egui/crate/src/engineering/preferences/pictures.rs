// SPDX-License-Identifier: MIT
//! Drawings for the cards of Preferences. Each is drawn in code with the colours of the theme on a
//! sheet of 120 by 64 units fitted to the card, so it is crisp at any scale and in both themes.
//! The ones every engineering app needs are here; an app draws its own with the same [`Sheet`].

use egui::{vec2, Align2, Color32, FontFamily, FontId, Painter, Pos2, Rect, Shape, Stroke};

use crate::engineering::{self as eng, Look, SEMIBOLD};
use crate::for_egui::color;
use crate::{Accent, Mode, Palette};

/// Width and height of the sheet, in its own units.
pub const SHEET: egui::Vec2 = vec2(120.0, 64.0);

/// The paper a picture is drawn on.
pub struct Sheet<'a> {
    painter: Painter,
    rect: Rect,
    scale: f32,
    look: &'a Look,
}

impl<'a> Sheet<'a> {
    /// A sheet centred in `rect`, as large as fits.
    pub fn new(painter: &Painter, rect: Rect, look: &'a Look) -> Self {
        let scale = (rect.width() / SHEET.x)
            .min(rect.height() / SHEET.y)
            .max(0.01);
        Sheet {
            painter: painter.with_clip_rect(rect.intersect(painter.clip_rect())),
            rect: Rect::from_center_size(rect.center(), SHEET * scale),
            scale,
            look,
        }
    }

    /// The height of a picture as wide as `width`.
    pub fn height_for(width: f32) -> f32 {
        (width * SHEET.y / SHEET.x).round()
    }

    pub fn look(&self) -> &Look {
        self.look
    }

    pub fn painter(&self) -> &Painter {
        &self.painter
    }

    /// Points per unit.
    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// The point of the screen at `x`, `y` of the sheet.
    pub fn at(&self, x: f32, y: f32) -> Pos2 {
        self.rect.min + vec2(x, y) * self.scale
    }

    /// The main ink of a drawing.
    pub fn ink(&self) -> Color32 {
        color(self.look.palette.text_secondary)
    }

    /// Secondary lines: grids, guides, what the setting is not about.
    pub fn faint(&self) -> Color32 {
        color(self.look.palette.border_default)
    }

    /// A soft fill.
    pub fn soft(&self) -> Color32 {
        color(self.look.palette.border_subtle)
    }

    /// What the setting changes.
    pub fn accent(&self) -> Color32 {
        color(self.look.palette.accent_default)
    }

    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32, radius: f32, fill: Color32) {
        let r = Rect::from_min_max(self.at(x, y), self.at(x + w, y + h));
        self.painter.rect_filled(r, radius * self.scale, fill);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn frame(&self, x: f32, y: f32, w: f32, h: f32, radius: f32, width: f32, ink: Color32) {
        let r = Rect::from_min_max(self.at(x, y), self.at(x + w, y + h));
        self.painter.rect_stroke(
            r,
            radius * self.scale,
            Stroke::new(width * self.scale, ink),
            egui::StrokeKind::Middle,
        );
    }

    /// An open line through `points`.
    pub fn path(&self, points: &[(f32, f32)], width: f32, ink: Color32) {
        let points = points.iter().map(|p| self.at(p.0, p.1)).collect();
        let stroke = Stroke::new(width * self.scale, ink);
        self.painter.add(Shape::line(points, stroke));
    }

    pub fn line(&self, a: (f32, f32), b: (f32, f32), width: f32, ink: Color32) {
        self.path(&[a, b], width, ink);
    }

    /// The curve `y = f(x)` between two abscissas of the sheet.
    pub fn curve(&self, from: f32, to: f32, width: f32, ink: Color32, f: impl Fn(f32) -> f32) {
        let points: Vec<_> = (0..=48)
            .map(|i| {
                let x = from + (to - from) * i as f32 / 48.0;
                (x, f(x))
            })
            .collect();
        self.path(&points, width, ink);
    }

    /// A filled convex outline.
    pub fn shape(&self, points: &[(f32, f32)], fill: Color32) {
        let points = points.iter().map(|p| self.at(p.0, p.1)).collect();
        self.painter
            .add(Shape::convex_polygon(points, fill, Stroke::NONE));
    }

    pub fn dot(&self, x: f32, y: f32, radius: f32, fill: Color32) {
        self.painter
            .circle_filled(self.at(x, y), radius * self.scale, fill);
    }

    pub fn ring(&self, x: f32, y: f32, radius: f32, width: f32, ink: Color32) {
        let stroke = Stroke::new(width * self.scale, ink);
        self.painter
            .circle_stroke(self.at(x, y), radius * self.scale, stroke);
    }

    /// Words centred at `x`, `y`; `size` in units of the sheet.
    pub fn text(&self, x: f32, y: f32, size: f32, text: &str, ink: Color32) {
        self.write(x, y, Align2::CENTER_CENTER, size, text, ink, SEMIBOLD_FACE);
    }

    /// Code and numbers, starting at `x` and centred on `y`.
    pub fn code(&self, x: f32, y: f32, size: f32, text: &str, ink: Color32) {
        self.write(x, y, Align2::LEFT_CENTER, size, text, ink, MONO_FACE);
    }

    #[allow(clippy::too_many_arguments)]
    fn write(&self, x: f32, y: f32, at: Align2, size: f32, text: &str, ink: Color32, mono: bool) {
        let named = FontFamily::Name(SEMIBOLD.into());
        // An app that has not installed the suite's faces still draws its words.
        let family = if mono {
            FontFamily::Monospace
        } else if self.painter.fonts(|f| f.families().contains(&named)) {
            named
        } else {
            FontFamily::Proportional
        };
        let font = FontId::new(size * self.scale, family);
        self.painter.text(self.at(x, y), at, text, font, ink);
    }
}

const SEMIBOLD_FACE: bool = false;
const MONO_FACE: bool = true;

/// A small app window in the colours of `p`, clipped to the abscissas `from..to`.
fn window(s: &Sheet, p: &Palette, from: f32, to: f32) {
    let half = Sheet {
        painter: s.painter.with_clip_rect(
            Rect::from_min_max(s.at(from, 0.0), s.at(to, SHEET.y)).intersect(s.painter.clip_rect()),
        ),
        rect: s.rect,
        scale: s.scale,
        look: s.look,
    };
    let s = &half;
    s.rect(14.0, 7.0, 92.0, 50.0, 5.0, color(p.border_default));
    s.rect(14.8, 7.8, 90.4, 48.4, 4.4, color(p.surface_window));
    s.rect(18.0, 17.0, 24.0, 36.0, 3.0, color(p.surface_panel));
    s.rect(45.0, 17.0, 57.0, 36.0, 3.0, color(p.surface_panel));
    s.rect(18.0, 11.0, 18.0, 2.6, 1.3, color(p.text_secondary));
    s.rect(21.0, 21.0, 18.0, 5.0, 1.8, color(p.accent_default));
    for y in [30.0, 36.0, 42.0] {
        s.rect(21.0, y, 14.0, 2.4, 1.2, color(p.text_tertiary));
    }
    s.rect(50.0, 22.0, 30.0, 3.2, 1.6, color(p.text_primary));
    s.rect(50.0, 30.0, 46.0, 2.4, 1.2, color(p.text_tertiary));
    s.rect(50.0, 36.0, 38.0, 2.4, 1.2, color(p.text_tertiary));
    s.rect(84.0, 44.0, 13.0, 5.0, 2.0, color(p.accent_default));
}

/// The app in a theme.
pub fn theme(mode: Mode, accent: Accent) -> impl Fn(&Sheet) {
    move |s| window(s, &eng::palette(mode, accent), 0.0, SHEET.x)
}

/// The app following the system: half light, half dark.
pub fn theme_system(accent: Accent) -> impl Fn(&Sheet) {
    move |s| {
        window(s, &eng::palette(Mode::Light, accent), 0.0, 60.0);
        window(s, &eng::palette(Mode::Dark, accent), 60.0, SHEET.x);
    }
}

/// Text with the usual contrast or with more.
pub fn contrast(high: bool) -> impl Fn(&Sheet) {
    move |s| {
        let p = &s.look.palette;
        let (ink, line) = if high {
            (color(p.text_primary), color(p.text_primary))
        } else {
            (color(p.text_tertiary), s.soft())
        };
        s.rect(22.0, 12.0, 76.0, 40.0, 5.0, line);
        let edge = if high { 2.0 } else { 1.0 };
        let (w, h) = (76.0 - 2.0 * edge, 40.0 - 2.0 * edge);
        s.rect(22.0 + edge, 12.0 + edge, w, h, 4.0, color(p.surface_raised));
        s.text(44.0, 32.0, 20.0, "Aa", ink);
        for (y, w) in [(24.0, 28.0), (31.0, 22.0), (38.0, 26.0)] {
            s.rect(62.0, y, w, 2.8, 1.4, ink);
        }
    }
}

/// A panel sliding in, or already in place.
pub fn motion(moves: bool) -> impl Fn(&Sheet) {
    move |s| {
        s.rect(20.0, 12.0, 80.0, 40.0, 5.0, s.soft());
        if moves {
            for (x, a) in [(36.0, 0.18), (48.0, 0.35)] {
                s.rect(x, 18.0, 28.0, 28.0, 4.0, s.accent().gamma_multiply(a));
            }
            for y in [25.0, 32.0, 39.0] {
                s.line((25.0, y), (32.0, y), 1.6, s.ink());
            }
        }
        s.rect(62.0, 18.0, 32.0, 28.0, 4.0, s.accent());
    }
}

/// Letters and controls at an interface scale (1 is 100 %).
pub fn interface_size(scale: f32) -> impl Fn(&Sheet) {
    move |s| {
        let k = scale.clamp(0.6, 1.8);
        s.text(36.0, 32.0, 21.0 * k, "Aa", s.accent());
        for i in 0..3 {
            let y = 32.0 + (i as f32 - 1.0) * 11.0 * k;
            let w = [36.0, 28.0, 33.0][i] * k.min(1.2);
            s.rect(64.0, y - 1.7 * k, w, 3.4 * k, 1.7 * k, s.faint());
        }
    }
}

/// Nodalia's round window controls, or the plain ones of the desktop.
pub fn window_buttons(ndl: bool) -> impl Fn(&Sheet) {
    move |s| {
        let p = &s.look.palette;
        s.rect(12.0, 16.0, 96.0, 40.0, 5.0, s.soft());
        s.rect(12.0, 16.0, 96.0, 16.0, 5.0, color(p.border_default));
        s.rect(18.0, 22.5, 26.0, 3.0, 1.5, s.ink());
        for (i, x) in [74.0, 86.0, 98.0].into_iter().enumerate() {
            let fill = [p.status_warning_fg, p.status_info_fg, p.status_danger_fg][i];
            if ndl {
                s.dot(x, 24.0, 4.4, color(fill));
            } else {
                let ink = s.ink();
                match i {
                    0 => s.line((x - 3.0, 26.0), (x + 3.0, 26.0), 1.2, ink),
                    1 => s.frame(x - 2.8, 21.2, 5.6, 5.6, 0.0, 1.2, ink),
                    _ => {
                        s.line((x - 3.0, 21.0), (x + 3.0, 27.0), 1.2, ink);
                        s.line((x - 3.0, 27.0), (x + 3.0, 21.0), 1.2, ink);
                    }
                }
            }
        }
    }
}

/// Where a panel sits in the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
    Bottom,
    /// A strip along the lower edge: a status bar.
    Status,
    /// The ribbon.
    Top,
}

/// The window with one of its parts in the accent.
pub fn panel(side: Side) -> impl Fn(&Sheet) {
    move |s| {
        let part = |x, y, w, h, of: Side| {
            let fill = if of == side { s.accent() } else { s.soft() };
            s.rect(x, y, w, h, 2.5, fill);
        };
        part(16.0, 8.0, 88.0, 8.0, Side::Top);
        part(16.0, 19.0, 19.0, 34.0, Side::Left);
        part(85.0, 19.0, 19.0, 34.0, Side::Right);
        s.rect(38.0, 19.0, 44.0, 22.0, 2.5, s.faint());
        part(38.0, 44.0, 44.0, 9.0, Side::Bottom);
        part(16.0, 56.0, 88.0, 4.0, Side::Status);
    }
}

/// Lines of text at a size (1 is the normal one): code, notes, a document.
pub fn text_size(scale: f32) -> impl Fn(&Sheet) {
    move |s| {
        let step = 9.0 * scale.clamp(0.6, 2.0);
        let mut y = 12.0 + step * 0.3;
        for i in 0..8 {
            if y > 56.0 {
                break;
            }
            let w = [70.0, 54.0, 78.0, 40.0][i % 4];
            let ink = if i == 0 { s.accent() } else { s.faint() };
            s.rect(20.0, y - step * 0.2, w, step * 0.4, step * 0.2, ink);
            y += step;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    #[test]
    fn a_sheet_keeps_its_shape_in_any_card() {
        let ctx = egui::Context::default();
        let look = Look::new(eng::palette(Mode::Dark, Accent::Abaco));
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let wide = Rect::from_min_size(pos2(10.0, 10.0), vec2(400.0, 64.0));
            let s = Sheet::new(ui.painter(), wide, &look);
            assert!((s.scale() - 1.0).abs() < 1e-6);
            assert_eq!(s.at(60.0, 32.0), wide.center());
            // A card with no room draws nothing and does not divide by zero.
            let none = Rect::from_min_size(pos2(0.0, 0.0), vec2(0.0, 0.0));
            assert!(Sheet::new(ui.painter(), none, &look).scale() > 0.0);
        });
        out.textures_delta.clear();
    }

    #[test]
    #[allow(clippy::type_complexity)]
    fn every_shared_picture_draws_something() {
        let accent = Accent::Forja;
        let ctx = egui::Context::default();
        eng::install_fonts(&ctx);
        let look = Look::new(eng::palette(Mode::Light, accent));
        let pictures: [Box<dyn Fn(&Sheet)>; 11] = [
            Box::new(theme(Mode::Light, accent)),
            Box::new(theme_system(accent)),
            Box::new(contrast(true)),
            Box::new(contrast(false)),
            Box::new(motion(true)),
            Box::new(motion(false)),
            Box::new(interface_size(1.5)),
            Box::new(window_buttons(true)),
            Box::new(window_buttons(false)),
            Box::new(panel(Side::Left)),
            Box::new(text_size(1.0)),
        ];
        for picture in &pictures {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                let rect = Rect::from_min_size(pos2(0.0, 0.0), SHEET);
                picture(&Sheet::new(ui.painter(), rect, &look));
            });
            assert!(!out.shapes.is_empty());
            out.textures_delta.clear();
        }
    }
}
