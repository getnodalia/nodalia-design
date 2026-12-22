//! Draws drafting icons with egui, coloured through [`Roles`]: straight edges and stroke widths
//! are fitted to the device's pixels, so an icon is sharp at any size and scale.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, OnceLock, PoisonError},
};

use egui::{pos2, Color32, Painter, Rect, Stroke};

use super::{Drafting, Part, Role, BOX, SMALL_UNDER};
use crate::icons::{
    paint::{flatten, pixels_per_point, straight_edges, unfaded, Hint, Pt},
    shapes::{fill, stroke, Shapes},
};

/// The colours of the roles for one app and theme, see [`Roles::new`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Roles(pub [Color32; 12]);

impl Roles {
    /// The colours for an app: `accent` marks what a tool makes, `accent_soft` is the pale (or, in
    /// a `dark` interface, deep) accent of the faces it makes, and `ground` is the surface the icon
    /// sits on. What the person picks is blue, unless the accent is blue itself: then it is
    /// orange, so the two never read as one.
    pub fn new(dark: bool, accent: Color32, accent_soft: Color32, ground: Color32) -> Self {
        let c = |light: [u8; 3], in_dark: [u8; 3]| {
            let [r, g, b] = if dark { in_dark } else { light };
            Color32::from_rgb(r, g, b)
        };
        let (pick, pick_fill) = if is_blue(accent) {
            (
                c([0xc7, 0x65, 0x1c], [0xf5, 0xa8, 0x62]),
                c([0xfb, 0xe0, 0xc6], [0x73, 0x4a, 0x27]),
            )
        } else {
            (
                c([0x27, 0x68, 0xc9], [0x7d, 0xb0, 0xff]),
                c([0xcf, 0xe0, 0xfa], [0x2f, 0x4d, 0x7d]),
            )
        };
        Roles([
            c([0x23, 0x28, 0x33], [0xee, 0xf0, 0xf5]),
            c([0x4b, 0x55, 0x67], [0xc2, 0xc9, 0xd6]),
            c([0xdd, 0xe3, 0xec], [0x4c, 0x53, 0x64]),
            accent,
            accent_soft.lerp_to_gamma(accent, 0.2),
            pick,
            pick_fill,
            c([0xcf, 0x3d, 0x3d], [0xff, 0x80, 0x78]),
            c([0x2c, 0x8f, 0x5c], [0x6b, 0xd3, 0x9b]),
            c([0x8d, 0x95, 0xa6], [0x8a, 0x92, 0xa4]),
            c([0xe0, 0xa1, 0x1b], [0xf4, 0xc2, 0x51]),
            ground,
        ])
    }

    /// The colour of `role`.
    pub fn get(&self, role: Role) -> Color32 {
        self.0
            .get(role.index())
            .copied()
            .unwrap_or(Color32::MAGENTA)
    }
}

/// Whether a colour reads as blue: its blue channel leads and the red one trails.
fn is_blue(c: Color32) -> bool {
    let (r, g, b) = (i32::from(c.r()), i32::from(c.g()), i32::from(c.b()));
    b > g && g >= r && b - r > 48 && (b - g) * 3 > b - r
}

type Cache = Mutex<HashMap<(&'static str, bool), Option<Arc<Vec<Shapes>>>>>;

/// The flattened parts of one of the icon's two drawings, computed once. `None` when a path is
/// outside what the reader understands.
fn shapes(icon: &'static Drafting, small: bool) -> Option<Arc<Vec<Shapes>>> {
    static CACHE: OnceLock<Cache> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    let mut map = cache.lock().unwrap_or_else(PoisonError::into_inner);
    map.entry((icon.name, small))
        .or_insert_with(|| {
            drawing(icon, small)
                .iter()
                .map(|part| Shapes::new(part.d, part.fill.is_some()))
                .collect::<Option<Vec<_>>>()
                .map(Arc::new)
        })
        .clone()
}

fn drawing(icon: &'static Drafting, small: bool) -> &'static [Part] {
    if small {
        icon.small
    } else {
        icon.parts
    }
}

/// Paint `icon` into the square `rect`, coloured by `roles`. False (nothing painted) when a path
/// is outside the subset the reader understands.
pub fn paint(p: &Painter, rect: Rect, icon: &'static Drafting, roles: &Roles) -> bool {
    if let Some((flat, bg, opacity)) = unfaded(p) {
        let roles = Roles(roles.0.map(|c| flatten(c, bg, opacity)));
        return paint(&flat, rect, icon, &roles);
    }
    let small = rect.width() < SMALL_UNDER;
    let Some(shapes) = shapes(icon, small) else {
        return false;
    };
    let parts = drawing(icon, small);
    let s = rect.width() / BOX;
    let ppp = pixels_per_point(p);
    // Every stroke is a whole number of device pixels, so a straight one can sit exactly on them.
    let device_width = |part: &Part| (part.width * s * ppp).round().max(1.0);
    let axis = |vertical: bool, origin: f32| {
        let edges = parts.iter().zip(shapes.iter()).flat_map(|(part, shape)| {
            let odd = part.stroke.is_some() && device_width(part) as i64 % 2 == 1;
            shape
                .outlines
                .iter()
                .flat_map(move |o| straight_edges(o, vertical, 2.0))
                .map(move |g| (g, odd))
        });
        Hint::fit(edges.collect(), origin, s, ppp)
    };
    let (x, y) = (axis(false, rect.min.x), axis(true, rect.min.y));
    let at = |(px, py): Pt| pos2(x.at(px), y.at(py));
    for (part, shape) in parts.iter().zip(shapes.iter()) {
        if let Some(role) = part.fill {
            let edge = part.stroke.is_none().then_some(0.5 * s);
            fill(p, shape, &at, edge, roles.get(role));
        }
        if let Some(role) = part.stroke {
            let line = Stroke::new(device_width(part) / ppp, roles.get(role));
            let dash = part.dash.map(|(dash, gap)| (dash * s, gap * s));
            stroke(p, shape, &at, line, dash);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{vec2, Shape};

    fn roles(accent: Color32) -> Roles {
        Roles::new(false, accent, Color32::WHITE, Color32::WHITE)
    }

    /// What painting adds, on a canvas of `ppp` device pixels per point.
    fn painted(ppp: f32, add: impl Fn(&Painter)) -> Vec<egui::epaint::ClippedShape> {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(ppp);
        ctx.run_ui(egui::RawInput::default(), |_| {})
            .textures_delta
            .clear();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| add(ui.painter()));
        out.textures_delta.clear();
        out.shapes
    }

    fn square(side: f32) -> Rect {
        Rect::from_min_size(pos2(40.0, 40.0), vec2(side, side))
    }

    #[test]
    fn both_drawings_of_every_icon_flatten_inside_the_box() {
        for icon in super::super::all() {
            for small in [false, true] {
                let shapes = shapes(icon, small).unwrap_or_else(|| panic!("{}", icon.name));
                for &(x, y) in shapes.iter().flat_map(|s| &s.outlines).flat_map(|o| &o.pts) {
                    let inside = -0.5..=BOX + 0.5;
                    assert!(
                        inside.contains(&x) && inside.contains(&y),
                        "{} has a point at {x},{y}",
                        icon.name
                    );
                }
            }
        }
    }

    #[test]
    fn no_icon_draws_outside_its_square() {
        for side in [20.0, 32.0] {
            for icon in super::super::all() {
                let shapes = painted(1.0, |p| {
                    assert!(paint(p, square(side), icon, &roles(Color32::RED)));
                });
                let ctx = egui::Context::default();
                ctx.run_ui(egui::RawInput::default(), |_| {})
                    .textures_delta
                    .clear();
                for prim in ctx.tessellate(shapes, 1.0) {
                    if let egui::epaint::Primitive::Mesh(mesh) = prim.primitive {
                        for v in &mesh.vertices {
                            assert!(
                                square(side).expand(3.0).contains(v.pos),
                                "{} at {side}: {:?}",
                                icon.name,
                                v.pos
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn what_a_tool_makes_is_in_the_apps_accent() {
        let icon = super::super::get("line").expect("line");
        let uses = |shapes: &[egui::epaint::ClippedShape], c: Color32| {
            shapes.iter().any(|s| match &s.shape {
                Shape::Path(path) => path.stroke.color == egui::epaint::ColorMode::Solid(c),
                Shape::LineSegment { stroke, .. } => stroke.color == c,
                _ => false,
            })
        };
        let accent = Color32::from_rgb(1, 200, 3);
        let shapes = painted(1.0, |p| {
            paint(p, square(32.0), icon, &roles(accent));
        });
        assert!(uses(&shapes, accent));
        assert!(!uses(&shapes, Color32::from_rgb(3, 200, 1)));
    }

    #[test]
    fn what_the_person_picks_never_looks_like_what_the_tool_makes() {
        // Forja's copper keeps the blue pick; Vortia's blue, light and dark, turns it orange.
        for (accent, blue_pick) in [
            (Color32::from_rgb(178, 96, 39), true),
            (Color32::from_rgb(243, 160, 108), true),
            (Color32::from_rgb(35, 108, 249), false),
            (Color32::from_rgb(143, 180, 248), false),
        ] {
            for dark in [false, true] {
                let soft = Color32::GRAY;
                let pick = Roles::new(dark, accent, soft, soft).get(Role::Pick);
                assert_eq!(is_blue(pick), blue_pick, "{accent:?}");
            }
        }
    }

    #[test]
    fn every_stroke_is_a_whole_number_of_device_pixels() {
        for (side, ppp) in [(20.0, 1.0), (30.0, 1.0), (30.0, 1.5), (20.0, 2.0)] {
            for icon in super::super::all() {
                for shape in painted(ppp, |p| {
                    paint(p, square(side), icon, &roles(Color32::RED));
                }) {
                    let width = match &shape.shape {
                        Shape::Path(path) => path.stroke.width,
                        Shape::LineSegment { stroke, .. } => stroke.width,
                        _ => continue,
                    };
                    let px = width * ppp;
                    assert!((px - px.round()).abs() < 1e-3, "{}: {px}", icon.name);
                }
            }
        }
    }

    #[test]
    fn a_disabled_icon_is_drawn_opaque_in_blended_colours() {
        let icon = super::super::get("line").expect("line");
        let shapes = painted(1.0, |p| {
            let mut faded = p.clone();
            faded.set_opacity(0.4);
            paint(&faded, square(32.0), icon, &roles(Color32::RED));
        });
        let mut strokes = 0;
        for shape in &shapes {
            if let Shape::Path(path) = &shape.shape {
                if let egui::epaint::ColorMode::Solid(c) = path.stroke.color {
                    if path.stroke.width > 0.0 {
                        strokes += 1;
                        assert_eq!(c.a(), 255);
                        assert_ne!(c, Color32::RED);
                    }
                }
            }
        }
        assert!(strokes > 0);
    }
}
