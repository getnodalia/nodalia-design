// SPDX-License-Identifier: MIT
//! The Arco n from Nodalia's wordmark. Only the detached node changes.
//! Both clients use the same coordinates (font units, y up).
use egui::{epaint::Mesh, vec2, Color32, Pos2, Sense, Shape, Ui};

type Point = (f32, f32);

fn curve(start: Point, control: Point, end: Point, t: f32) -> Point {
    let a = 1.0 - t;
    let q = |x: f32, y: f32, z: f32| a * a * x + 2.0 * a * t * y + t * t * z;
    (q(start.0, control.0, end.0), q(start.1, control.1, end.1))
}

pub(super) fn mark(ui: &mut Ui, size: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(size, size), Sense::HOVER);
    let at = |(x, y): Point| r.min + vec2(x - 45., 566. - y) * (size / 590.);
    let p = ui.painter();
    let ink = if ui.visuals().dark_mode {
        Color32::from_rgb(244, 245, 249)
    } else {
        Color32::from_rgb(22, 28, 47)
    };

    // Draw the arch as a strip. Split the inner right quadratic in two at t = 0.5.
    let mut outer = (217., 490.);
    let mut inner = (217., 383.);
    let mut mesh = Mesh::default();
    mesh.colored_vertex(at(outer), ink);
    mesh.colored_vertex(at(inner), ink);
    for (a, b, c, d) in [
        ((232., 503.), (248., 516.), (224., 390.), (243.5, 396.)),
        ((264., 529.), (286., 537.5), (263., 402.), (289., 405.5)),
        ((308., 546.), (343., 546.), (315., 409.), (343., 409.)),
        ((408., 546.), (458.5, 513.5), (355.5, 409.), (365.875, 400.75)),
        ((509., 481.), (538., 423.5), (376.25, 392.5), (384.5, 376.)),
        ((567., 366.), (567., 292.), (401., 343.), (401., 292.)),
        ((567., 250.5), (567., 209.), (401., 250.5), (401., 209.)),
    ] {
        for i in 1..=6 {
            let t = i as f32 / 6.;
            let n = mesh.vertices.len() as u32;
            mesh.colored_vertex(at(curve(outer, a, b, t)), ink);
            mesh.colored_vertex(at(curve(inner, c, d, t)), ink);
            mesh.add_triangle(n - 2, n - 1, n);
            mesh.add_triangle(n, n - 1, n + 1);
        }
        outer = b;
        inner = d;
    }
    p.add(Shape::mesh(mesh));
    p.rect_filled(egui::Rect::from_min_max(at((51., 535.)), at((217., 0.))), 0, ink);

    // One silhouette and an uninterrupted gradient, even at toolbar size.
    let mut cloud = Mesh::default();
    let tint = |point: Pos2| {
        let x = (((point.x - r.left()) / size * 590.) - 274.) / 302.;
        let y = (((r.bottom() - point.y) / size * 590.) - 24.) / 167.;
        let t = ((x + 0.35 * y) / 1.1225).clamp(0., 1.);
        Color32::from_rgb(70, 199, 221).lerp_to_gamma(Color32::from_rgb(130, 105, 250), t)
    };
    let center = at((469., 59.));
    cloud.colored_vertex(center, tint(center));
    let mut prev = (388., 0.);
    let first = at(prev);
    cloud.colored_vertex(first, tint(first));
    for (ctrl, to) in [
        ((319., 0.), (319., 59.)), ((319., 119.), (389., 119.)),
        ((413., 167.), (467., 167.)), ((534., 167.), (551., 103.)),
        ((621., 104.), (621., 52.)), ((621., 0.), (554., 0.)),
    ] {
        for i in 1..=10 {
            let point = at(curve(prev, ctrl, to, i as f32 / 10.));
            let n = cloud.vertices.len() as u32;
            cloud.colored_vertex(point, tint(point));
            cloud.add_triangle(0, n - 1, n);
        }
        prev = to;
    }
    cloud.add_triangle(0, cloud.vertices.len() as u32 - 1, 1);
    p.add(Shape::mesh(cloud));
}
