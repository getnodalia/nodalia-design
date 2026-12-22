//! Draws volumetric icons with egui: each part's path flattened once (cached per icon), filled
//! even-odd and stroked with round caps and joins, coloured through [`Roles`].

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, OnceLock, PoisonError},
};

use egui::{pos2, Color32, Painter, Rect, Stroke};

use super::{Role, Volumetric, BOX};
use crate::icons::{
    paint::Pt,
    shapes::{fill, stroke, Shapes},
};

/// The colours of the roles for one surface. Start from [`Roles::light`] or [`Roles::dark`]
/// and change what the app's palette owns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Roles(pub [Color32; 10]);

impl Roles {
    /// NDL's display colours for a light interface.
    pub fn light() -> Self {
        let c = Color32::from_rgb;
        Roles([
            c(0x26, 0x30, 0x3d),
            c(0x28, 0x32, 0x3f),
            c(0xec, 0xee, 0xf2),
            c(0xc3, 0xc7, 0xd1),
            c(0x94, 0x99, 0xa8),
            c(0xf3, 0xe4, 0xac),
            c(0xd1, 0xb4, 0x53),
            c(0x8f, 0x75, 0x18),
            c(0x7a, 0x81, 0x93),
            c(0xff, 0xff, 0xff),
        ])
    }

    /// NDL's display colours for a dark interface: outlines stay dark, only line art on the
    /// background turns light.
    pub fn dark() -> Self {
        let c = Color32::from_rgb;
        Roles([
            c(0x12, 0x14, 0x1a),
            c(0xdf, 0xe2, 0xea),
            c(0xb0, 0xb5, 0xc3),
            c(0x86, 0x8c, 0x9f),
            c(0x61, 0x67, 0x7a),
            c(0xe8, 0xcf, 0x7c),
            c(0xc8, 0xa6, 0x3d),
            c(0x9b, 0x7e, 0x1d),
            c(0x95, 0x9c, 0xad),
            c(0x2b, 0x2e, 0x38),
        ])
    }

    /// The same colours with the accent ramp replaced (light fill, mid, dark line).
    pub fn with_accent(mut self, light: Color32, mid: Color32, dark: Color32) -> Self {
        self.0[Role::Accent1.index()] = light;
        self.0[Role::Accent2.index()] = mid;
        self.0[Role::Accent3.index()] = dark;
        self
    }

    /// The same colours with the line art on the background (`Role::Line`) in `color`.
    pub fn with_line(mut self, color: Color32) -> Self {
        self.0[Role::Line.index()] = color;
        self
    }

    /// The colour of `role`.
    pub fn get(&self, role: Role) -> Color32 {
        self.0
            .get(role.index())
            .copied()
            .unwrap_or(Color32::MAGENTA)
    }
}

type Cache = Mutex<HashMap<&'static str, Option<Arc<Vec<Shapes>>>>>;

/// The flattened parts of `icon`, computed once. `None` when a path is outside what the reader
/// understands.
fn shapes(icon: &'static Volumetric) -> Option<Arc<Vec<Shapes>>> {
    static CACHE: OnceLock<Cache> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    let mut map = cache.lock().unwrap_or_else(PoisonError::into_inner);
    map.entry(icon.name)
        .or_insert_with(|| flatten(icon).map(Arc::new))
        .clone()
}

fn flatten(icon: &Volumetric) -> Option<Vec<Shapes>> {
    icon.parts
        .iter()
        .map(|part| Shapes::new(part.d, part.fill.is_some()))
        .collect()
}

/// Paint `icon` into the square `rect`, coloured by `roles`. False (nothing painted) when a
/// path is outside the subset the reader understands.
pub fn paint(p: &Painter, rect: Rect, icon: &'static Volumetric, roles: &Roles) -> bool {
    let Some(shapes) = shapes(icon) else {
        return false;
    };
    let s = rect.width() / BOX;
    let at = |(x, y): Pt| pos2(rect.min.x + x * s, rect.min.y + y * s);
    for (part, shape) in icon.parts.iter().zip(shapes.iter()) {
        if let Some(role) = part.fill {
            // Without a stroke over it, a triangulated fill's edge needs a hairline to be smooth.
            let edge = part.stroke.is_none().then(|| 0.5 * s.max(1.0));
            fill(p, shape, &at, edge, roles.get(role));
        }
        if let Some(role) = part.stroke {
            let line = Stroke::new((part.width * s).max(0.5), roles.get(role));
            let dash = part.dash.map(|(dash, gap)| (dash * s, gap * s));
            stroke(p, shape, &at, line, dash);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_flattens() {
        for icon in super::super::all() {
            assert!(shapes(icon).is_some(), "{}", icon.name);
        }
    }

    #[test]
    fn no_flattened_point_leaves_the_icon_box() {
        for icon in super::super::all() {
            for shape in shapes(icon).expect("flattens").iter() {
                for outline in &shape.outlines {
                    for &(x, y) in &outline.pts {
                        assert!(
                            (-8.0..=BOX + 8.0).contains(&x) && (-8.0..=BOX + 8.0).contains(&y),
                            "{} has a point at {x},{y}",
                            icon.name
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn tessellated_icons_stay_inside_their_square() {
        let ctx = egui::Context::default();
        let rect = Rect::from_min_size(pos2(100.0, 100.0), egui::vec2(30.0, 30.0));
        let mut bad = Vec::new();
        ctx.run_ui(egui::RawInput::default(), |_| {})
            .textures_delta
            .clear();
        for icon in super::super::all() {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                let painter = ui.painter().clone();
                assert!(paint(&painter, rect, icon, &Roles::dark()));
            });
            out.textures_delta.clear();
            let prims = ctx.tessellate(out.shapes, 1.0);
            let wide = rect.expand(6.0);
            for prim in prims {
                if let egui::epaint::Primitive::Mesh(mesh) = prim.primitive {
                    if mesh.vertices.iter().any(|v| !wide.contains(v.pos)) {
                        bad.push(icon.name);
                        break;
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }

    #[test]
    fn the_roles_match_the_generator() {
        let light = Roles::light();
        assert_eq!(light.get(Role::Face1), Color32::from_rgb(0xec, 0xee, 0xf2));
        assert_eq!(
            Roles::dark().get(Role::Line),
            Color32::from_rgb(0xdf, 0xe2, 0xea)
        );
        let accented = light.with_accent(Color32::RED, Color32::GREEN, Color32::BLUE);
        assert_eq!(accented.get(Role::Accent2), Color32::GREEN);
    }

    #[test]
    fn painting_adds_shapes() {
        let ctx = egui::Context::default();
        let layer = egui::LayerId::background();
        let painter = Painter::new(
            ctx,
            layer,
            Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(64.0, 64.0)),
        );
        let trim = super::super::get("trim").expect("trim");
        assert!(paint(&painter, painter.clip_rect(), trim, &Roles::light()));
    }
}
