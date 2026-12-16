//! The pair of colours a creator app works with, at the foot of its toolbar: Lienzo's foreground
//! and background, Pluma's fill and stroke. Every app draws them as the same round chips, the
//! upper one over the other with a toolbar-coloured gap between them, with the same Switch curve
//! and the same Default dots.
//!
//! The module only places and paints. The app allocates the block ([`size`]), asks for its
//! [`Layout`], paints the lower chip, [`lift`]s the upper one and paints it, then senses clicks
//! on the rectangles and runs its own commands.
//!
//! A chip is a disc, or a ring when `hole` (the radius of its opening) is above zero: Pluma's
//! stroke. Nothing here paints outside the chip's own shape, so what lies under an upper chip's
//! corners, or shows through a ring, stays as it was drawn.

use std::f32::consts::{PI, TAU};

use egui::{epaint::Mesh, pos2, vec2, Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};

use super::Look;
use crate::for_egui::color;

/// A chip's diameter.
pub const CHIP: f32 = 30.0;
/// How far the lower chip sits from the upper one, along the axis they are arranged on.
pub const STEP: f32 = 19.0;
/// The side of the Default colours button.
pub const ICON: f32 = 13.0;
/// Room over stacked chips so the Default button, at their top right, clears them.
const TOP: f32 = 6.0;
/// Room under the chips for the Switch curve.
const ROW: f32 = 15.0;
/// The ring of toolbar colour between the upper chip and the lower one.
const GAP: f32 = 2.0;

/// How the two chips lie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrangement {
    /// The upper chip over the lower one: a toolbar with one column of tools.
    Stacked,
    /// Side by side, which saves height: a toolbar with two columns.
    Side,
}

/// The colours the pair is drawn with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inks {
    /// What the chips sit on (the toolbar).
    pub ground: Color32,
    /// The line just inside a chip's edge.
    pub rim_light: Color32,
    /// The line just outside it. Together they make any colour read against the toolbar.
    pub rim_dark: Color32,
    /// The Switch curve and the Default dots at rest.
    pub ink: Color32,
    /// The same under the pointer.
    pub ink_hot: Color32,
    /// The disc behind the Default dots under the pointer.
    pub hover: Color32,
}

impl Inks {
    /// The inks of `look`'s palette, on its panel colour.
    pub fn of(look: &Look) -> Self {
        let p = &look.palette;
        Inks {
            ground: color(p.surface_panel),
            rim_light: color(p.text_primary).gamma_multiply(0.9),
            rim_dark: color(p.border_default),
            ink: color(p.text_secondary),
            ink_hot: color(p.text_primary),
            hover: color(p.control_bg_hover),
        }
    }
}

/// Where each part of the pair is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    /// The upper chip.
    pub front: Rect,
    /// The lower chip.
    pub back: Rect,
    /// The Switch curve's button.
    pub swap: Rect,
    /// The Default colours button.
    pub default: Rect,
}

/// The least room the pair takes. A wider block centres the chips.
pub fn size(arrangement: Arrangement) -> Vec2 {
    match arrangement {
        Arrangement::Stacked => vec2(CHIP, TOP + CHIP + STEP + ROW),
        Arrangement::Side => vec2(CHIP + STEP, CHIP + ROW),
    }
}

/// Place the pair in `rect`, a block [`size`] high and at least as wide.
pub fn layout(rect: Rect, arrangement: Arrangement) -> Layout {
    let group = size(arrangement).x;
    let left = (rect.left() + (rect.width().max(group) - group) / 2.0).round();
    let chip = vec2(CHIP, CHIP);
    let (front, back) = match arrangement {
        Arrangement::Side => {
            let front = Rect::from_min_size(pos2(left, rect.top()), chip);
            (front, front.translate(vec2(STEP, 0.0)))
        }
        Arrangement::Stacked => {
            let front = Rect::from_min_size(pos2(left, rect.top() + TOP), chip);
            (front, front.translate(vec2(0.0, STEP)))
        }
    };
    // The curve hangs right under the chips, centred on them so its heads touch them.
    let row = front.bottom().max(back.bottom()) + 3.5;
    let centre = (front.center().x + back.center().x) / 2.0;
    let swap = Rect::from_center_size(pos2(centre, row), vec2(20.0, 14.0));
    let icon = vec2(ICON, ICON);
    let default = match arrangement {
        // At the left edge, beside the curve.
        Arrangement::Side => Rect::from_center_size(pos2(rect.left() + ICON / 2.0, row), icon),
        // At the block's top right, just high enough that its corner clears the upper chip.
        Arrangement::Stacked => {
            let x = rect.right() - ICON;
            let (dx, r) = ((x - front.center().x).max(0.0), CHIP / 2.0 + 1.0);
            let clear = if dx < r {
                (r * r - dx * dx).sqrt()
            } else {
                0.0
            };
            Rect::from_min_size(pos2(x, front.center().y - clear - ICON), icon)
        }
    };
    Layout {
        front,
        back,
        swap,
        default,
    }
}

/// The pair in a panel, where it has a square to itself: two chips `chip` across at opposite
/// corners of `rect`, the upper one at the top left, with the Switch and Default buttons in the
/// two free corners (an app that has none there ignores them). The Switch button is a square
/// here, for the app's own glyph: the curve needs the room under the chips.
pub fn diagonal(rect: Rect, chip: f32) -> Layout {
    let size = vec2(chip, chip);
    let side = (rect.width() - chip).max(0.0).min(rect.width() * 0.3);
    let button = vec2(side, side);
    Layout {
        front: Rect::from_min_size(rect.min, size),
        back: Rect::from_min_size(rect.max - size, size),
        swap: Rect::from_min_size(pos2(rect.right() - side, rect.top()), button),
        default: Rect::from_min_size(pos2(rect.left(), rect.bottom() - side), button),
    }
}

/// The opening of a ring chip `width` thick drawn in `rect`: its radius, for the `hole` of the
/// painters here.
pub fn hole(rect: Rect, width: f32) -> f32 {
    (rect.width() / 2.0 - width).max(0.0)
}

fn radius(rect: Rect) -> f32 {
    rect.width() / 2.0
}

/// A chip of one colour, with its rims.
pub fn solid(painter: &Painter, inks: &Inks, rect: Rect, hole: f32, fill: Color32) {
    let r = radius(rect);
    if hole > 0.0 {
        let width = r - hole;
        painter.circle_stroke(rect.center(), hole + width / 2.0, Stroke::new(width, fill));
    } else {
        painter.circle_filled(rect.center(), r, fill);
    }
    rims(painter, inks, rect, hole);
}

/// A chip whose colour varies (a gradient): `sample` gives the colour at a point of the unit
/// square the chip is inscribed in, (0, 0) at its top left. Follow it with [`rims`], which cover
/// its edge.
pub fn sampled(painter: &Painter, rect: Rect, hole: f32, sample: impl Fn(Vec2) -> Color32) {
    const RINGS: u32 = 8;
    const SPOKES: u32 = 48;
    let (c, r) = (rect.center(), radius(rect));
    if r <= 0.0 {
        return;
    }
    let mut mesh = Mesh::default();
    for i in 0..=RINGS {
        let rad = hole + (r - hole) * i as f32 / RINGS as f32;
        for j in 0..SPOKES {
            let a = TAU * j as f32 / SPOKES as f32;
            let d = vec2(a.cos(), a.sin()) * rad;
            let unit = vec2(0.5, 0.5) + d / (2.0 * r);
            mesh.colored_vertex(c + d, sample(unit));
        }
    }
    for i in 0..RINGS {
        for j in 0..SPOKES {
            let (a, b) = (i * SPOKES + j, i * SPOKES + (j + 1) % SPOKES);
            mesh.add_triangle(a, b, a + SPOKES);
            mesh.add_triangle(b, b + SPOKES, a + SPOKES);
        }
    }
    painter.add(Shape::mesh(mesh));
}

/// What shows through a paint that is not opaque: the chip in white and light grey quarters.
/// Paint it under a [`sampled`] chip.
pub fn checker(painter: &Painter, rect: Rect, hole: f32) {
    const STEPS: u32 = 12;
    let (c, r) = (rect.center(), radius(rect));
    let mut mesh = Mesh::default();
    for q in 0..4 {
        let fill = if q % 2 == 0 {
            Color32::WHITE
        } else {
            Color32::from_gray(204)
        };
        let base = mesh.vertices.len() as u32;
        for k in 0..=STEPS {
            let a = (q as f32 + k as f32 / STEPS as f32) * PI / 2.0;
            let d = vec2(a.cos(), a.sin());
            mesh.colored_vertex(c + d * hole, fill);
            mesh.colored_vertex(c + d * r, fill);
        }
        for k in 0..STEPS {
            let v = base + 2 * k;
            mesh.add_triangle(v, v + 1, v + 2);
            mesh.add_triangle(v + 1, v + 3, v + 2);
        }
    }
    painter.add(Shape::mesh(mesh));
}

/// The red stroke across a chip with no paint, from its lower left to its upper right. Paint it
/// over a white [`solid`] chip.
pub fn slash(painter: &Painter, rect: Rect) {
    let d = vec2(1.0, -1.0) * (radius(rect) - 1.0) * std::f32::consts::FRAC_1_SQRT_2;
    painter.line_segment(
        [rect.center() - d, rect.center() + d],
        Stroke::new(1.6, Color32::from_rgb(0xe0, 0x20, 0x20)),
    );
}

/// A chip's rims: a light line inside a dark one, so any colour reads against the toolbar. A ring
/// has them round its opening too.
pub fn rims(painter: &Painter, inks: &Inks, rect: Rect, hole: f32) {
    let (c, r) = (rect.center(), radius(rect));
    painter.circle_stroke(c, r - 0.5, Stroke::new(1.0, inks.rim_light));
    painter.circle_stroke(c, r + 0.5, Stroke::new(1.0, inks.rim_dark));
    if hole > 1.0 {
        painter.circle_stroke(c, hole + 0.5, Stroke::new(1.0, inks.rim_light));
        painter.circle_stroke(c, hole - 0.5, Stroke::new(1.0, inks.rim_dark));
    }
}

/// The gap of toolbar colour that sets the upper chip off the lower one. Paint it after the
/// lower chip and before the upper one.
pub fn lift(painter: &Painter, inks: &Inks, rect: Rect, hole: f32) {
    let (c, r) = (rect.center(), radius(rect));
    if hole > GAP + 1.0 {
        let stroke = Stroke::new(GAP + 1.0, inks.ground);
        painter.circle_stroke(c, r + (GAP - 1.0) / 2.0 + 0.5, stroke);
        painter.circle_stroke(c, hole - (GAP - 1.0) / 2.0 - 0.5, stroke);
    } else {
        painter.circle_filled(c, r + GAP, inks.ground);
    }
}

/// Marks the chip a panel is editing: a line round it, clear of its rims.
pub fn focus(painter: &Painter, inks: &Inks, rect: Rect) {
    painter.circle_stroke(
        rect.center(),
        radius(rect) + 2.5,
        Stroke::new(1.0, inks.ink),
    );
}

/// The Switch curve in `rect` ([`Layout::swap`]): a shallow arc hugging the lower chip with a
/// filled head at each end. Under the pointer it gains a soft halo instead of a button box.
pub fn swap_curve(painter: &Painter, inks: &Inks, rect: Rect, hovered: bool) {
    let ink = if hovered { inks.ink_hot } else { inks.ink };
    let (c, rad) = (pos2(rect.center().x, rect.center().y - 5.0), 9.0);
    let (from, to) = (0.45, PI - 0.45);
    let arc: Vec<Pos2> = (0..=12)
        .map(|i| {
            let a = from + (to - from) * i as f32 / 12.0;
            c + vec2(rad * a.cos(), rad * a.sin())
        })
        .collect();
    if hovered {
        painter.add(Shape::line(
            arc.clone(),
            Stroke::new(5.0, inks.ink_hot.gamma_multiply(0.18)),
        ));
    }
    let ends = [(arc[0], from, -1.0_f32), (arc[arc.len() - 1], to, 1.0)];
    painter.add(Shape::line(arc, Stroke::new(1.5, ink)));
    // Each head points along the curve, away from its middle.
    for (end, a, sign) in ends {
        let dir = vec2(-a.sin(), a.cos()) * sign;
        let side = vec2(-dir.y, dir.x);
        let tip = end + dir * 2.5;
        let base = tip - dir * 5.0;
        painter.add(Shape::convex_polygon(
            vec![tip, base + side * 3.0, base - side * 3.0],
            ink,
            Stroke::NONE,
        ));
    }
}

/// The Default colours button in `rect` ([`Layout::default`], drawn to its size): a small dot
/// over another, on a disc under the pointer. `front` and `back` are the colours the app's default
/// puts on the upper and the lower chip (Lienzo: black over white).
pub fn default_dots(
    painter: &Painter,
    inks: &Inks,
    rect: Rect,
    hovered: bool,
    front: Color32,
    back: Color32,
) {
    let k = rect.width() / ICON;
    let dot = 7.0 * k;
    let ink = if hovered { inks.ink_hot } else { inks.ink };
    if hovered {
        painter.circle_filled(rect.center(), rect.width() / 2.0 + 3.0, inks.hover);
    }
    let upper = rect.min + vec2(k + dot / 2.0, k + dot / 2.0);
    let lower = rect.min + vec2(5.0 * k + dot / 2.0, 5.0 * k + dot / 2.0);
    painter.circle_filled(lower, dot / 2.0, back);
    painter.circle_stroke(lower, dot / 2.0 - 0.5, Stroke::new(1.0, ink));
    painter.circle_filled(upper, dot / 2.0 + 1.0, inks.ground);
    painter.circle_filled(upper, dot / 2.0, front);
    painter.circle_stroke(upper, dot / 2.0 - 0.5, Stroke::new(1.0, ink));
}
