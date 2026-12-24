//! Draws the suite icons with egui: every piece is one mesh with a soft edge of a device pixel, and
//! straight edges are fitted to the device's pixels, so an icon is sharp at any size and scale.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, OnceLock, PoisonError},
};

use egui::{epaint::Mesh, pos2, vec2, Color32, Painter, Pos2, Rect, Vec2};

use super::{data, Finish, Role, Shape, SuiteIcon, Tint, BOX};
use crate::icons::paint::{
    flatten, pixels_per_point, regions, straight_edges, triangulate, unfaded, Hint, Outline, Pt,
};
use crate::icons::{Icon, Style};

/// The shortest straight run, on the grid, that counts as an edge worth fitting to the pixels.
const MIN_RUN: f32 = 1.5;

/// The smallest side, in points, at which a tool is drawn in several pieces.
pub(crate) const SMALLEST: f32 = 12.0;

/// The colours of the pieces for one app and theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colors {
    /// [`Role::Body`] in [`Finish::Node`].
    pub ink: Color32,
    /// [`Role::Second`] in [`Finish::Node`].
    pub second: Color32,
    /// [`Role::Node`] in [`Finish::Node`], and [`Tint::Accent`].
    pub accent: Color32,
    /// Every [`Tint`], in the order of [`Tint::index`].
    pub tints: [Color32; Tint::ALL.len()],
    /// The colour of [`Role::Body`] in [`Finish::Color`], in place of its tint.
    pub body: Option<Color32>,
    /// The colour of [`Role::Node`] in [`Finish::Color`], in place of its tint.
    pub node: Option<Color32>,
}

impl Colors {
    /// Nodalia's colours in a light or `dark` interface, with the app's `accent`.
    pub fn new(dark: bool, accent: Color32) -> Self {
        let of = |pair: [[u8; 3]; 2]| {
            let [light, in_dark] = pair;
            let [r, g, b] = if dark { in_dark } else { light };
            Color32::from_rgb(r, g, b)
        };
        let mut tints = data::TINTS.map(of);
        if let Some(own) = tints.get_mut(Tint::Accent.index()) {
            *own = accent;
        }
        Colors {
            ink: of(data::INK),
            second: of(data::SECOND),
            accent,
            tints,
            body: None,
            node: None,
        }
    }

    /// The whole icon in one colour: a disabled tool, or one on a filled button.
    pub fn mono(ink: Color32) -> Self {
        Colors {
            ink,
            second: ink,
            accent: ink,
            tints: [ink; Tint::ALL.len()],
            body: None,
            node: None,
        }
    }

    /// The colour of a piece. `None` leaves it out.
    fn of(&self, shape: &Shape, finish: Finish) -> Option<Color32> {
        match (finish, shape.role) {
            (Finish::Color, Role::Body) if self.body.is_some() => self.body,
            (Finish::Color, Role::Node) if self.node.is_some() => self.node,
            (Finish::Color, _) => self.tints.get(shape.tint.index()).copied(),
            (Finish::Node, Role::Body) => Some(self.ink),
            (Finish::Node, Role::Second) => Some(self.second),
            (Finish::Node, Role::Node) => Some(self.accent),
            (Finish::Node, Role::Inlay) => None,
        }
    }

    fn map(self, f: impl Fn(Color32) -> Color32) -> Self {
        Colors {
            ink: f(self.ink),
            body: self.body.map(&f),
            node: self.node.map(&f),
            second: f(self.second),
            accent: f(self.accent),
            tints: self.tints.map(f),
        }
    }
}

/// A piece ready to draw: its rings one after another, and the triangles that fill them.
struct Piece {
    outlines: Vec<Outline>,
    triangles: Vec<[u32; 3]>,
}

impl Piece {
    fn new(shape: &Shape) -> Self {
        let grid = |v: i16| f32::from(v) / 100.0;
        let outlines: Vec<Outline> = shape
            .rings
            .iter()
            .map(|ring| Outline {
                pts: ring.iter().map(|&(x, y)| (grid(x), grid(y))).collect(),
                corners: Vec::new(),
                closed: true,
            })
            .collect();
        // The triangulation bridges holes into their outline, so it has points of its own: find
        // each one's place in the rings.
        let place: HashMap<(u32, u32), u32> = outlines
            .iter()
            .flat_map(|o| &o.pts)
            .zip(0u32..)
            .map(|(&(x, y), i)| ((x.to_bits(), y.to_bits()), i))
            .collect();
        let triangles = regions(&outlines)
            .iter()
            .flat_map(|(poly, _, _)| {
                let at = |i: u32| {
                    let &(x, y) = poly.get(usize::try_from(i).ok()?)?;
                    place.get(&(x.to_bits(), y.to_bits())).copied()
                };
                triangulate(poly)
                    .into_iter()
                    .filter_map(|[a, b, c]| Some([at(a)?, at(b)?, at(c)?]))
                    .collect::<Vec<_>>()
            })
            .collect();
        Piece {
            outlines,
            triangles,
        }
    }

    /// The piece at `at`, its edge fading over `soft` points on each side.
    fn mesh(&self, at: &impl Fn(Pt) -> Pos2, soft: f32, color: Color32) -> Mesh {
        let mut mesh = Mesh::default();
        let count: usize = self.outlines.iter().map(|o| o.pts.len()).sum();
        mesh.reserve_vertices(count * 2);
        mesh.reserve_triangles(self.triangles.len() + count * 2);
        let rings: Vec<Vec<Pos2>> = self
            .outlines
            .iter()
            .map(|o| o.pts.iter().copied().map(at).collect())
            .collect();
        let edges: Vec<Vec<Vec2>> = rings.iter().map(|ring| outwards(ring)).collect();
        let points = || rings.iter().flatten().zip(edges.iter().flatten());
        for (&p, &out) in points() {
            mesh.colored_vertex(p - out * soft, color);
        }
        for (&p, &out) in points() {
            mesh.colored_vertex(p + out * soft, Color32::TRANSPARENT);
        }
        for &[a, b, c] in &self.triangles {
            mesh.add_triangle(a, b, c);
        }
        let Ok(count) = u32::try_from(count) else {
            return Mesh::default();
        };
        let mut first = 0;
        for ring in &rings {
            let n = u32::try_from(ring.len()).unwrap_or(0);
            for i in 0..n {
                let (a, b) = (first + i, first + (i + 1) % n);
                mesh.add_triangle(a, b, a + count);
                mesh.add_triangle(b, b + count, a + count);
            }
            first += n;
        }
        mesh
    }
}

/// How far each point of a ring moves when its edges move out by one: along the bisector, and no
/// more than twice as far at a sharp corner.
fn outwards(ring: &[Pos2]) -> Vec<Vec2> {
    let n = ring.len();
    let normal = |i: usize| match (ring.get(i % n), ring.get((i + 1) % n)) {
        (Some(&a), Some(&b)) => {
            let along = (b - a).normalized();
            vec2(along.y, -along.x)
        }
        _ => Vec2::ZERO,
    };
    (0..n)
        .map(|i| {
            let middle = (normal(i + n - 1) + normal(i)) / 2.0;
            middle / middle.length_sq().max(0.25)
        })
        .collect()
}

type Cache = Mutex<HashMap<&'static str, Arc<Vec<Piece>>>>;

/// The icon's pieces, worked out once.
fn pieces(icon: &'static SuiteIcon) -> Arc<Vec<Piece>> {
    static CACHE: OnceLock<Cache> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    let mut map = cache.lock().unwrap_or_else(PoisonError::into_inner);
    map.entry(icon.name)
        .or_insert_with(|| Arc::new(icon.shapes.iter().map(Piece::new).collect()))
        .clone()
}

/// Paint `icon` into the square `rect`.
pub fn paint(p: &Painter, rect: Rect, icon: &'static SuiteIcon, finish: Finish, colors: &Colors) {
    if let Some((flat, bg, opacity)) = unfaded(p) {
        let colors = colors.map(|c| flatten(c, bg, opacity));
        return paint(&flat, rect, icon, finish, &colors);
    }
    let pieces = pieces(icon);
    let s = rect.width() / BOX;
    let ppp = pixels_per_point(p);
    let axis = |vertical: bool, origin: f32| {
        let edges = pieces
            .iter()
            .flat_map(|piece| &piece.outlines)
            .flat_map(|o| straight_edges(o, vertical, MIN_RUN))
            .map(|g| (g, false));
        Hint::fit(edges.collect(), origin, s, ppp)
    };
    let (x, y) = (axis(false, rect.min.x), axis(true, rect.min.y));
    let at = |(px, py): Pt| pos2(x.at(px), y.at(py));
    for (piece, shape) in pieces.iter().zip(icon.shapes) {
        if let Some(color) = colors.of(shape, finish) {
            p.add(egui::Shape::mesh(piece.mesh(&at, 0.5 / ppp, color)));
        }
    }
}

/// Paints the tool `icon` into the square `rect` the way Creator, Enterprise and the system draw
/// theirs: its suite drawing in `ink`, with the node in the app's `accent`. It is all `ink` when
/// `ink` is translucent (a disabled tool), has a colour of its own (a warning, a chosen tool) or is
/// that of a filled button (light in the light theme or dark in the dark one), where the accent
/// would not show. A disabled tool in an opaque colour passes it as `accent` too. An icon with no
/// suite drawing, or under 12 points, is the bold glyph. The theme is read from the painter's context.
/// False when the icon cannot be drawn.
pub fn paint_tool(p: &Painter, rect: Rect, icon: &Icon, ink: Color32, accent: Color32) -> bool {
    let Some(drawing) = drawing_at(rect, icon) else {
        return crate::icons::paint(p, rect, icon, Style::bold(ink));
    };
    paint_drawing(p, rect, drawing, ink, accent);
    true
}

/// [`paint_tool`] for a drawing that has no glyph to fall back to, found with [`super::get`]: the
/// tools only one app has. It keeps its pieces at any size.
pub fn paint_drawing(
    p: &Painter,
    rect: Rect,
    drawing: &'static SuiteIcon,
    ink: Color32,
    accent: Color32,
) {
    let dark = p.ctx().global_style().visuals.dark_mode;
    let colors = if one_ink(ink, accent, dark) {
        Colors::mono(ink)
    } else {
        Colors {
            ink,
            ..Colors::new(dark, accent)
        }
    };
    paint(p, rect, drawing, Finish::Node, &colors);
}

/// Paints the tool `icon` the way Engineering draws its own: like [`paint_tool`], but with every
/// piece in the colour of what it is. An icon with no suite drawing keeps its glyph, with the parts
/// it creates in `accent`.
pub fn paint_color_tool(
    p: &Painter,
    rect: Rect,
    icon: &Icon,
    ink: Color32,
    accent: Color32,
) -> bool {
    let Some(drawing) = drawing_at(rect, icon) else {
        let dark = p.ctx().global_style().visuals.dark_mode;
        let style = Style {
            accent: (!one_ink(ink, accent, dark)).then_some(accent),
            ..Style::bold(ink)
        };
        return crate::icons::paint(p, rect, icon, style);
    };
    paint_color_drawing(p, rect, drawing, ink, accent);
    true
}

/// [`paint_color_tool`] for a drawing that has no glyph to fall back to, as [`paint_drawing`] is to
/// [`paint_tool`].
pub fn paint_color_drawing(
    p: &Painter,
    rect: Rect,
    drawing: &'static SuiteIcon,
    ink: Color32,
    accent: Color32,
) {
    let dark = p.ctx().global_style().visuals.dark_mode;
    let colors = if one_ink(ink, accent, dark) {
        Colors::mono(ink)
    } else {
        Colors::new(dark, accent)
    };
    paint(p, rect, drawing, Finish::Color, &colors);
}

/// The suite drawing of `icon` when `rect` is large enough for its pieces.
fn drawing_at(rect: Rect, icon: &Icon) -> Option<&'static SuiteIcon> {
    super::get(icon.name).filter(|_| rect.width().min(rect.height()) >= SMALLEST)
}

/// Whether an icon in `ink` is drawn in that colour alone.
fn one_ink(ink: Color32, accent: Color32, dark: bool) -> bool {
    ink == accent || ink.a() < 255 || is_colored(ink) || on_fill(ink, dark)
}

/// Whether `ink` is a colour rather than one of the theme's greys, which lean a little to blue.
fn is_colored(ink: Color32) -> bool {
    let [r, g, b, _] = ink.to_array();
    r.max(g).max(b) - r.min(g).min(b) > 64
}

/// Whether `ink` is for an icon on a filled button rather than on the interface's own surface.
pub(crate) fn on_fill(ink: Color32, dark: bool) -> bool {
    let [r, g, b, _] = ink.to_array().map(u32::from);
    let light = (r * 299 + g * 587 + b * 114) / 1000;
    if dark {
        light < 64
    } else {
        light > 191
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icons::suite::{all, get};

    fn square(side: f32) -> Rect {
        Rect::from_min_size(pos2(40.0, 40.0), vec2(side, side))
    }

    /// The meshes painting adds, on a canvas of `ppp` device pixels per point.
    fn painted(ppp: f32, add: impl Fn(&Painter)) -> Vec<Arc<Mesh>> {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(ppp);
        ctx.run_ui(egui::RawInput::default(), |_| {})
            .textures_delta
            .clear();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| add(ui.painter()));
        out.textures_delta.clear();
        out.shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                egui::Shape::Mesh(mesh) => Some(mesh),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_tool_has_its_node_in_the_accent_and_one_ink_when_disabled_or_on_a_fill() {
        let ink = Color32::from_rgb(30, 34, 45);
        let accent = Color32::from_rgb(110, 75, 216);
        let used = |name: &str, side: f32, dark: bool, ink: Color32| {
            let icon = crate::icons::get(name).expect("an NDL icon");
            let mut used: Vec<Color32> = painted(1.0, |p| {
                p.ctx().set_visuals(if dark {
                    egui::Visuals::dark()
                } else {
                    egui::Visuals::light()
                });
                assert!(paint_tool(p, square(side), icon, ink, accent));
            })
            .iter()
            .filter_map(|m| m.vertices.first().map(|v| v.color))
            .collect();
            used.sort_by_key(|c| c.to_array());
            used.dedup();
            used
        };
        assert_eq!(used("pen", 20.0, false, ink), [ink, accent]);
        assert_eq!(
            used("pen", 20.0, false, Color32::WHITE),
            [Color32::WHITE],
            "on a fill"
        );
        let faint = ink.gamma_multiply(0.4);
        assert_eq!(used("pen", 20.0, false, faint), [faint], "disabled");
        let red = Color32::from_rgb(200, 40, 40);
        assert_eq!(used("pen", 20.0, false, red), [red], "a warning");
        let gray = Color32::from_gray(150);
        let disabled = painted(1.0, |p| {
            let icon = crate::icons::get("pen").expect("an NDL icon");
            assert!(paint_color_tool(p, square(20.0), icon, gray, gray));
        });
        let grays = |m: &Arc<Mesh>| {
            m.vertices
                .iter()
                .all(|v| v.color == gray || v.color.a() < 255)
        };
        assert!(disabled.iter().all(grays), "an opaque disabled ink");
        assert!(!used("pen", 10.0, false, ink).contains(&accent), "tiny");
    }

    fn twice_area(pts: &[Pos2]) -> f32 {
        let next = pts.iter().cycle().skip(1);
        pts.iter()
            .zip(next)
            .map(|(a, b)| a.x * b.y - b.x * a.y)
            .sum()
    }

    #[test]
    fn the_triangles_of_a_piece_cover_it_exactly() {
        let point = |(x, y): Pt| pos2(x, y);
        for icon in all() {
            for piece in pieces(icon).iter() {
                let rings: f32 = piece
                    .outlines
                    .iter()
                    .map(|o| twice_area(&o.pts.iter().copied().map(point).collect::<Vec<_>>()))
                    .sum();
                let points: Vec<Pt> = piece.outlines.iter().flat_map(|o| o.pts.clone()).collect();
                let filled: f32 = piece
                    .triangles
                    .iter()
                    .map(|t| twice_area(&t.map(|i| point(points[i as usize]))).abs())
                    .sum();
                assert!(rings > 0.0, "{}", icon.name);
                assert!(
                    (rings - filled).abs() < 0.01 * rings + 0.02,
                    "{}: {filled} of {rings}",
                    icon.name
                );
            }
        }
    }

    #[test]
    fn no_icon_draws_outside_its_square() {
        let colors = Colors::new(false, Color32::RED);
        for (side, ppp) in [(16.0, 1.0), (20.0, 1.0), (20.0, 1.5), (32.0, 2.0)] {
            for icon in all() {
                for mesh in painted(ppp, |p| {
                    paint(p, square(side), icon, Finish::Color, &colors);
                }) {
                    for v in &mesh.vertices {
                        assert!(
                            square(side).expand(1.5).contains(v.pos),
                            "{} at {side}: {:?}",
                            icon.name,
                            v.pos
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_drawing_with_no_glyph_is_painted_like_a_tool() {
        let (ink, accent) = (
            Color32::from_rgb(30, 34, 45),
            Color32::from_rgb(110, 75, 216),
        );
        let drawing = super::super::get("sharpen").expect("a suite drawing");
        assert!(crate::icons::get("sharpen").is_none(), "no glyph");
        let used = |accent: Color32| -> Vec<Color32> {
            painted(1.0, |p| {
                p.ctx().set_visuals(egui::Visuals::light());
                paint_drawing(p, square(18.0), drawing, ink, accent);
            })
            .iter()
            .filter_map(|m| m.vertices.first().map(|v| v.color))
            .collect()
        };
        assert_eq!(used(accent), [ink, accent]);
        assert_eq!(used(ink), [ink, ink], "disabled");
    }

    #[test]
    fn the_node_is_in_the_apps_accent_and_the_rest_in_ink() {
        let accent = Color32::from_rgb(1, 200, 3);
        let colors = Colors::new(false, accent);
        let table = get("table").expect("table");
        let used = |finish| {
            painted(1.0, |p| paint(p, square(24.0), table, finish, &colors))
                .iter()
                .filter_map(|m| m.vertices.first().map(|v| v.color))
                .collect::<Vec<_>>()
        };
        let node = used(Finish::Node);
        assert!(node.contains(&accent) && node.contains(&colors.ink));
        let color = used(Finish::Color);
        assert!(!color.contains(&accent) && !color.contains(&colors.ink));
    }

    #[test]
    fn a_hole_is_open_in_ink_and_filled_in_color() {
        let palette = get("palette").expect("palette");
        let count = |finish| {
            painted(1.0, |p| {
                paint(
                    p,
                    square(24.0),
                    palette,
                    finish,
                    &Colors::new(false, Color32::RED),
                );
            })
            .len()
        };
        let inlays = palette
            .shapes
            .iter()
            .filter(|s| s.role == Role::Inlay)
            .count();
        assert!(inlays > 0);
        assert_eq!(count(Finish::Node) + inlays, count(Finish::Color));
    }

    #[test]
    fn straight_edges_sit_on_device_pixels() {
        // The bars of the chart, at a size where none of them would land on a pixel by itself.
        let chart = get("chart").expect("chart");
        for (side, ppp) in [(20.0, 1.0), (22.0, 1.0), (20.0, 1.5), (18.0, 2.0)] {
            let pieces = pieces(chart);
            let edges = pieces
                .iter()
                .flat_map(|p| &p.outlines)
                .flat_map(|o| straight_edges(o, false, MIN_RUN))
                .map(|g| (g, false))
                .collect();
            let hint = Hint::fit(edges, 40.0, side / BOX, ppp);
            for g in pieces
                .iter()
                .flat_map(|p| &p.outlines)
                .flat_map(|o| straight_edges(o, false, MIN_RUN))
            {
                let px = hint.at(g) * ppp;
                assert!((px - px.round()).abs() < 1e-2, "{side} at {ppp}: {px}");
            }
        }
    }

    #[test]
    fn a_disabled_icon_is_drawn_opaque_in_blended_colours() {
        let icon = get("table").expect("table");
        let meshes = painted(1.0, |p| {
            let mut faded = p.clone();
            faded.set_opacity(0.4);
            paint(
                &faded,
                square(24.0),
                icon,
                Finish::Node,
                &Colors::new(false, Color32::RED),
            );
        });
        assert_eq!(meshes.len(), icon.shapes.len());
        for mesh in meshes {
            let color = mesh.vertices[0].color;
            assert_eq!(color.a(), 255);
            assert_ne!(color, Color32::RED);
        }
    }
}
