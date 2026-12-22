//! What the icon sets made of parts (volumetric and drafting) share: a part's path flattened once,
//! filled even-odd and stroked with round caps and joins, safe from the spikes egui's
//! anti-aliasing grows on slivers and sharp turns.

use egui::{epaint::Mesh, Color32, Painter, Pos2, Shape, Stroke};

use super::paint::{convex, parse_path, regions, triangulate, Outline, Pt};

/// One filled region: a convex polygon, or a triangulated one.
struct Region {
    poly: Vec<Pt>,
    triangles: Option<Vec<[u32; 3]>>,
    outer: Vec<Pt>,
}

/// A part, flattened.
pub(super) struct Shapes {
    regions: Vec<Region>,
    pub(super) outlines: Vec<Outline>,
}

impl Shapes {
    /// The path `d`, flattened; its regions too when it is `filled`. `None` when the path is
    /// outside what the reader understands.
    pub(super) fn new(d: &str, filled: bool) -> Option<Self> {
        let outlines = parse_path(d)?;
        let regions = if filled {
            regions(&outlines)
                .into_iter()
                .map(|(poly, holes, outer)| {
                    let triangles = (holes || !convex(&poly)).then(|| triangulate(&poly));
                    Region {
                        poly,
                        triangles,
                        outer: outer.to_vec(),
                    }
                })
                .collect()
        } else {
            Vec::new()
        };
        Some(Shapes { regions, outlines })
    }
}

/// Fills `shape`. `edge` is the width of the hairline that smooths a triangulated fill no stroke
/// covers.
pub(super) fn fill(
    p: &Painter,
    shape: &Shapes,
    at: &impl Fn(Pt) -> Pos2,
    edge: Option<f32>,
    color: Color32,
) {
    for region in &shape.regions {
        let screen: Vec<Pos2> = region.poly.iter().copied().map(at).collect();
        let Some(triangles) = &region.triangles else {
            p.add(fan(&dedupe(&screen), color));
            continue;
        };
        let mut mesh = Mesh::default();
        for &v in &screen {
            mesh.colored_vertex(v, color);
        }
        for &[a, b, c] in triangles {
            mesh.add_triangle(a, b, c);
        }
        p.add(Shape::mesh(mesh));
        if let Some(width) = edge {
            let edge: Vec<Pos2> = region.outer.iter().copied().map(at).collect();
            polyline(p, &dedupe(&edge), true, Stroke::new(width, color));
        }
    }
}

/// The points without repeats: a zero-length edge has no direction, and egui's anti-aliasing
/// stretches it into a spike across the screen.
fn dedupe(pts: &[Pos2]) -> Vec<Pos2> {
    let mut out: Vec<Pos2> = Vec::with_capacity(pts.len());
    for &q in pts {
        if out.last().is_none_or(|l| l.distance(q) > 0.02) {
            out.push(q);
        }
    }
    while out.len() > 1
        && out
            .first()
            .zip(out.last())
            .is_some_and(|(a, b)| a.distance(*b) <= 0.02)
    {
        out.pop();
    }
    out
}

/// A convex polygon as a triangle fan. Not `Shape::convex_polygon`: its anti-aliasing extrudes
/// every corner along the bisector, so the thin acute slivers these icons are made of grow spikes.
fn fan(pts: &[Pos2], color: Color32) -> Shape {
    let mut mesh = Mesh::default();
    for &v in pts {
        mesh.colored_vertex(v, color);
    }
    for i in 1..pts.len().saturating_sub(1) {
        if let (Ok(b), Ok(c)) = (u32::try_from(i), u32::try_from(i + 1)) {
            mesh.add_triangle(0, b, c);
        }
    }
    Shape::mesh(mesh)
}

/// A stroked polyline, cut at sharp turns and joined with discs.
fn polyline(p: &Painter, pts: &[Pos2], closed: bool, stroke: Stroke) {
    let mut line = pts.to_vec();
    if closed {
        line.extend(line.first().copied());
    }
    for (k, piece) in split_at_sharp_turns(&line).into_iter().enumerate() {
        if let Some(&joint) = piece.first().filter(|_| k > 0 || closed) {
            p.circle_filled(joint, stroke.width / 2.0, stroke.color);
        }
        p.add(Shape::line(piece, stroke));
    }
}

/// The polyline cut into pieces at every sharp turn: egui extrudes a stroke's corner along the
/// bisector without a limit, so a near-reversal (the cusp where a cylinder's silhouette meets its
/// rim) shoots a spike across the screen. The cut corners are covered by the round joins.
fn split_at_sharp_turns(pts: &[Pos2]) -> Vec<Vec<Pos2>> {
    let mut pieces = Vec::new();
    let mut piece: Vec<Pos2> = Vec::new();
    for (i, &q) in pts.iter().enumerate() {
        piece.push(q);
        let sharp = match (i.checked_sub(1).and_then(|k| pts.get(k)), pts.get(i + 1)) {
            (Some(&a), Some(&c)) => {
                let (u, v) = (q - a, c - q);
                u.dot(v) < -0.25 * u.length() * v.length()
            }
            _ => false,
        };
        if sharp && piece.len() >= 2 {
            pieces.push(std::mem::replace(&mut piece, vec![q]));
        }
    }
    if piece.len() >= 2 {
        pieces.push(piece);
    }
    pieces
}

/// Strokes the outlines of `shape`; `dash` is a dash and a gap in points.
pub(super) fn stroke(
    p: &Painter,
    shape: &Shapes,
    at: &impl Fn(Pt) -> Pos2,
    stroke: Stroke,
    dash: Option<(f32, f32)>,
) {
    for o in &shape.outlines {
        let pts: Vec<Pos2> = o.pts.iter().copied().map(at).collect();
        let line_pts = dedupe(&pts);
        if let Some((dash, gap)) = dash {
            let mut line = line_pts.clone();
            if o.closed {
                line.extend(line_pts.first().copied());
            }
            p.extend(Shape::dashed_line(&line, stroke, dash, gap));
            continue;
        }
        polyline(p, &line_pts, o.closed, stroke);
        // Round caps and joins: a disc of the stroke's width on every corner.
        for &i in &o.corners {
            if let Some(&c) = pts.get(i) {
                p.circle_filled(c, stroke.width / 2.0, stroke.color);
            }
        }
    }
}
