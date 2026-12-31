// SPDX-License-Identifier: MIT
//! The scientific chart every Nodalia engineering app draws with: Vortia's residuals, Circuito's
//! waveforms and Bode plots, Ábaco's figures and Nexo's metrics all read the same way.
//!
//! One panel of traces over a shared axis, engineering units on the ticks (`1.59 kHz`,
//! `100 µs`), a logarithmic axis when asked, zoom and pan, and a crosshair that reads the value
//! of every trace under the pointer. Trace colours are slots into one fixed colour-blind-safe
//! sequence (Okabe–Ito), so a signal keeps its colour whatever else is shown. No gradients, no glow.
//!
//! The numbers (ticks, prefixes, decimation) are plain functions and are tested without a window.
//! Drawing only needs a [`Look`].

use egui::{
    pos2, vec2, Align2, Color32, FontFamily, FontId, Id, Pos2, Rect, Sense, Shape, Stroke,
    StrokeKind, Ui,
};

use super::{body, panel_title, Look};
use crate::for_egui::color;

// --- Numbers ----------------------------------------------------------------------------------

fn prefix(exp3: i32) -> &'static str {
    match exp3 {
        -15 => "f",
        -12 => "p",
        -9 => "n",
        -6 => "µ",
        -3 => "m",
        3 => "k",
        6 => "M",
        9 => "G",
        12 => "T",
        _ => "",
    }
}

/// `value` as a mantissa of at most three significant digits and its SI prefix.
fn split(value: f64) -> Option<(String, &'static str)> {
    if !value.is_finite() {
        return None;
    }
    if value == 0.0 {
        return Some(("0".into(), ""));
    }
    let mut exp3 = ((value.abs().log10() / 3.0).floor() as i32 * 3).clamp(-15, 12);
    loop {
        let m = value / 10f64.powi(exp3);
        let decimals = if m.abs() >= 99.95 {
            0
        } else if m.abs() >= 9.995 {
            1
        } else {
            2
        };
        let text = format!("{m:.decimals$}");
        // 999.7 rounds to 1000: use the next prefix rather than print four digits.
        if text.trim_start_matches('-').len() >= 4 && !text.contains('.') && exp3 < 12 {
            exp3 += 3;
            continue;
        }
        let text = if text.contains('.') {
            text.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            text
        };
        let text = if text == "-0" { "0".to_string() } else { text };
        let p = if text == "0" { "" } else { prefix(exp3) };
        return Some((text, p));
    }
}

/// `value` with an SI prefix and `unit`: `1.59 kHz`, `100 µs`, `-6.88 V`. Not finite: `—`.
pub fn eng(value: f64, unit: &str) -> String {
    match split(value) {
        Some((m, p)) => format!("{m} {p}{unit}").trim_end().to_string(),
        None => "—".to_string(),
    }
}

/// An axis label: the number and its prefix without a unit (`1k`, `100µ`, `0`).
pub fn axis_label(value: f64) -> String {
    match split(value) {
        Some((m, p)) => format!("{m}{p}"),
        None => "—".to_string(),
    }
}

/// A label of the vertical axis. A decade of a number without a unit is written as a power of ten
/// (`1e-3`): "1 m" there would read as a metre.
fn y_label(value: f64, log: bool, unit: &str) -> String {
    if !unit.is_empty() {
        return eng(value, unit);
    }
    if log && value.is_finite() && value > 0.0 && !(1e-2..1e4).contains(&value) {
        return format!("{value:.0e}");
    }
    if log && value < 1.0 {
        return format!("{value}");
    }
    axis_label(value)
}

/// Nicely spaced tick values inside `[lo, hi]`, about `target` of them (steps of 1, 2 or 5 times
/// a power of ten).
pub fn linear_ticks(lo: f64, hi: f64, target: usize) -> Vec<f64> {
    if !(lo.is_finite() && hi.is_finite()) || hi <= lo {
        return if lo.is_finite() { vec![lo] } else { Vec::new() };
    }
    let target = target.clamp(2, 40) as f64;
    let raw = (hi - lo) / target;
    let mag = 10f64.powf(raw.log10().floor());
    let norm = raw / mag;
    let step = mag
        * if norm <= 1.0 {
            1.0
        } else if norm <= 2.0 {
            2.0
        } else if norm <= 5.0 {
            5.0
        } else {
            10.0
        };
    let mut ticks = Vec::new();
    let mut k = (lo / step).ceil();
    while ticks.len() < 64 {
        let v = k * step;
        if v > hi + step * 1e-9 {
            break;
        }
        ticks.push(if v.abs() < step * 1e-9 { 0.0 } else { v });
        k += 1.0;
    }
    ticks
}

/// One tick of a logarithmic axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LogTick {
    pub value: f64,
    /// A power of ten (labelled); the others are the 2..9 multiples (grid only).
    pub major: bool,
}

/// The ticks of a logarithmic axis over `[lo, hi]` (both positive).
pub fn log_ticks(lo: f64, hi: f64) -> Vec<LogTick> {
    if !(lo.is_finite() && hi.is_finite()) || lo <= 0.0 || hi <= lo {
        return Vec::new();
    }
    let (d0, d1) = (lo.log10().floor() as i32, hi.log10().ceil() as i32);
    let minor = d1 - d0 <= 6;
    let mut out = Vec::new();
    for d in d0..=d1 {
        let base = 10f64.powi(d);
        for m in 1..=9 {
            let v = base * f64::from(m);
            if v < lo * (1.0 - 1e-9) || v > hi * (1.0 + 1e-9) {
                continue;
            }
            if m == 1 || minor {
                out.push(LogTick {
                    value: v,
                    major: m == 1,
                });
            }
        }
        if out.len() > 200 {
            break;
        }
    }
    out
}

/// At most about `max` points of `points` that keep the shape: per bucket the minimum and the
/// maximum, in order, so a spike survives thinning.
pub fn decimate(points: &[(f64, f64)], max: usize) -> Vec<(f64, f64)> {
    let max = max.max(4);
    if points.len() <= max {
        return points.to_vec();
    }
    let buckets = (max - 2) / 2;
    let per = points.len().div_ceil(buckets).max(1);
    let mut out = Vec::with_capacity(max);
    for chunk in points.chunks(per) {
        let Some(&first) = chunk.first() else {
            continue;
        };
        let (mut lo, mut hi) = (first, first);
        let (mut lo_i, mut hi_i) = (0, 0);
        for (i, p) in chunk.iter().enumerate() {
            if p.1 < lo.1 {
                lo = *p;
                lo_i = i;
            }
            if p.1 > hi.1 {
                hi = *p;
                hi_i = i;
            }
        }
        if lo_i <= hi_i {
            out.push(lo);
            if lo_i != hi_i {
                out.push(hi);
            }
        } else {
            out.push(hi);
            out.push(lo);
        }
    }
    out
}

/// The point of `points` whose x is closest to `x`.
pub fn nearest(points: &[(f64, f64)], x: f64) -> Option<(f64, f64)> {
    points
        .iter()
        .copied()
        .filter(|p| p.0.is_finite() && p.1.is_finite())
        .min_by(|a, b| (a.0 - x).abs().total_cmp(&(b.0 - x).abs()))
}

/// The range of the finite values of `values`, padded by `pad` of its span (a flat series gets a
/// unit-wide band so it still draws). `None` when there is nothing finite.
pub fn padded_range(values: impl Iterator<Item = f64>, pad: f64) -> Option<(f64, f64)> {
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for v in values.filter(|v| v.is_finite()) {
        lo = lo.min(v);
        hi = hi.max(v);
    }
    if lo > hi {
        return None;
    }
    if hi - lo < f64::EPSILON * lo.abs().max(1.0) {
        let half = lo.abs().max(1.0) * 0.5;
        return Some((lo - half, hi + half));
    }
    let span = hi - lo;
    Some((lo - span * pad, hi + span * pad))
}

// --- Description ------------------------------------------------------------------------------

/// One trace.
#[derive(Clone, Debug, PartialEq)]
pub struct Series {
    pub name: String,
    /// Which colour it keeps whatever else is shown: its place among all the signals.
    pub slot: usize,
    pub points: Vec<(f64, f64)>,
}

impl Series {
    pub fn new(name: impl Into<String>, slot: usize, points: Vec<(f64, f64)>) -> Self {
        Series {
            name: name.into(),
            slot,
            points,
        }
    }
}

/// What to draw. Ranges left `None` fit the data.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Chart {
    pub title: String,
    pub x_unit: String,
    pub y_unit: String,
    pub x_log: bool,
    pub y_log: bool,
    pub series: Vec<Series>,
    /// Shown when there is no series (for example "Run the analysis to see the result").
    pub empty: String,
    /// The range that fits, when the app knows better than the data (padded ranges, a fixed
    /// 0 to 1 scale). Zoom and pan still work from it.
    pub x_range: Option<(f64, f64)>,
    pub y_range: Option<(f64, f64)>,
    /// Leave the x tick labels off (charts stacked over one shared axis label only the last).
    pub hide_x_labels: bool,
    /// Width of the traces in points; 0 is the usual one ([`TRACE`]).
    pub trace: f32,
    /// Draw no grid behind the traces.
    pub hide_grid: bool,
}

/// The usual width of a trace, in points.
pub const TRACE: f32 = 1.8;

impl Chart {
    fn data_x(&self) -> Option<(f64, f64)> {
        self.x_range.or_else(|| {
            padded_range(
                self.series
                    .iter()
                    .flat_map(|s| s.points.iter().map(|p| p.0)),
                0.0,
            )
        })
    }

    fn data_y(&self) -> Option<(f64, f64)> {
        self.y_range.or_else(|| {
            padded_range(
                self.series
                    .iter()
                    .flat_map(|s| s.points.iter().map(|p| p.1)),
                0.06,
            )
        })
    }
}

/// The Okabe–Ito palette (Okabe and Ito, 2008), designed to stay distinguishable for the common
/// kinds of colour blindness. Index 3 is the yellow, which is too pale on a light panel.
const SERIES: [(u8, u8, u8); 8] = [
    (0, 114, 178),
    (230, 159, 0),
    (0, 158, 115),
    (240, 228, 66),
    (213, 94, 0),
    (86, 180, 233),
    (204, 121, 167),
    (153, 153, 153),
];

/// The colour of the trace in `slot`. The sequence is fixed (Okabe–Ito), so a signal keeps its
/// colour whatever else is shown; on a light panel the yellow is darkened to keep contrast.
pub fn series_color(look: &Look, slot: usize) -> Color32 {
    let (r, g, b) = SERIES
        .get(slot % SERIES.len())
        .copied()
        .unwrap_or((153, 153, 153));
    let c = Color32::from_rgb(r, g, b);
    let panel = color(look.palette.surface_panel);
    let light = u16::from(panel.r()) + u16::from(panel.g()) + u16::from(panel.b()) > 384;
    if light && slot % SERIES.len() == 3 {
        Color32::from_rgb(176, 150, 0)
    } else {
        c
    }
}

/// Zoom and pan state: the app keeps one per chart. `None` fits the data.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChartView {
    pub x: Option<(f64, f64)>,
    pub y: Option<(f64, f64)>,
}

impl ChartView {
    pub fn reset(&mut self) {
        *self = ChartView::default();
    }

    pub fn is_fit(&self) -> bool {
        self.x.is_none() && self.y.is_none()
    }
}

/// What the chart reports back.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChartOutput {
    /// The x under the pointer, when it is over the plot area.
    pub hover_x: Option<f64>,
}

const LEFT: f32 = 66.0;
const RIGHT: f32 = 16.0;
const TOP: f32 = 24.0;
const BOTTOM: f32 = 28.0;

fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

struct Axes {
    area: Rect,
    x: (f64, f64),
    y: (f64, f64),
    xlog: bool,
    ylog: bool,
}

fn to_unit(v: f64, (lo, hi): (f64, f64), log: bool) -> f64 {
    let (lo, hi, v) = if log {
        (lo.ln(), hi.ln(), v.max(f64::MIN_POSITIVE).ln())
    } else {
        (lo, hi, v)
    };
    if hi > lo {
        (v - lo) / (hi - lo)
    } else {
        0.5
    }
}

fn from_unit(t: f64, (lo, hi): (f64, f64), log: bool) -> f64 {
    if log {
        (lo.ln() + t * (hi.ln() - lo.ln())).exp()
    } else {
        lo + t * (hi - lo)
    }
}

impl Axes {
    fn fx(&self, x: f64) -> f32 {
        self.area.left() + to_unit(x, self.x, self.xlog) as f32 * self.area.width()
    }
    fn fy(&self, y: f64) -> f32 {
        self.area.bottom() - to_unit(y, self.y, self.ylog) as f32 * self.area.height()
    }
    fn x_of(&self, px: f32) -> f64 {
        let t = f64::from((px - self.area.left()) / self.area.width().max(1.0));
        from_unit(t, self.x, self.xlog)
    }
    fn y_of(&self, py: f32) -> f64 {
        let t = f64::from((self.area.bottom() - py) / self.area.height().max(1.0));
        from_unit(t, self.y, self.ylog)
    }
}

/// A usable range on a logarithmic axis (positive and ordered), else a decade around 1.
fn log_range(r: (f64, f64)) -> (f64, f64) {
    if r.0 > 0.0 && r.1 > r.0 {
        r
    } else {
        (1.0, 10.0)
    }
}

/// Draw `chart` in the room `ui` has. Scroll zooms around the pointer, dragging pans, a double
/// click fits the data. `id` keeps the interaction apart from the other charts on screen.
pub fn show(ui: &mut Ui, look: &Look, chart: &Chart, view: &mut ChartView, id: Id) -> ChartOutput {
    let p = &look.palette;
    let bounds = ui.available_rect_before_wrap();
    let resp = ui.interact(bounds, id, Sense::click_and_drag());
    let mut out = ChartOutput::default();

    let area = Rect::from_min_max(
        pos2(bounds.left() + LEFT, bounds.top() + TOP),
        pos2(
            bounds.right() - RIGHT,
            bounds.bottom() - if chart.hide_x_labels { 6.0 } else { BOTTOM },
        ),
    );
    let painter = ui.painter().clone();
    if chart.series.is_empty() || area.width() < 40.0 || area.height() < 24.0 {
        if !chart.empty.is_empty() {
            painter.text(
                bounds.center(),
                Align2::CENTER_CENTER,
                &chart.empty,
                body(),
                color(p.text_secondary),
            );
        }
        return out;
    }

    let fit_x = chart.data_x().unwrap_or((0.0, 1.0));
    let fit_y = chart.data_y().unwrap_or((0.0, 1.0));
    let mut x = view.x.unwrap_or(fit_x);
    let mut y = view.y.unwrap_or(fit_y);
    if chart.x_log {
        x = log_range(x);
    }
    if chart.y_log {
        y = log_range(y);
    }
    let mut axes = Axes {
        area,
        x,
        y,
        xlog: chart.x_log,
        ylog: chart.y_log,
    };

    // Interaction. Zoom keeps the point under the pointer fixed; a drag pans.
    if resp.double_clicked() {
        view.reset();
    } else {
        if let Some(at) = resp.hover_pos().filter(|at| area.contains(*at)) {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll != 0.0 {
                let k = f64::from((scroll * 0.0025).clamp(-0.5, 0.5));
                let t = f64::from((at.x - area.left()) / area.width());
                let u = f64::from((area.bottom() - at.y) / area.height());
                let zoom = |r: (f64, f64), at: f64, log: bool| {
                    let (a, b) = if log { (r.0.ln(), r.1.ln()) } else { r };
                    let c = a + at * (b - a);
                    let (na, nb) = (c - (c - a) * (1.0 - k), c + (b - c) * (1.0 - k));
                    if log {
                        (na.exp(), nb.exp())
                    } else {
                        (na, nb)
                    }
                };
                let nx = zoom(axes.x, t, axes.xlog);
                let ny = zoom(axes.y, u, axes.ylog);
                if nx.1 > nx.0 && nx.0.is_finite() && nx.1.is_finite() {
                    view.x = Some(nx);
                }
                if ny.1 > ny.0 && ny.0.is_finite() && ny.1.is_finite() {
                    view.y = Some(ny);
                }
            }
        }
        if resp.dragged() {
            let d = resp.drag_delta();
            let shift = |r: (f64, f64), by: f32, len: f32, log: bool, sign: f64| {
                let (a, b) = if log { (r.0.ln(), r.1.ln()) } else { r };
                let dv = sign * f64::from(by / len.max(1.0)) * (b - a);
                let (na, nb) = (a - dv, b - dv);
                if log {
                    (na.exp(), nb.exp())
                } else {
                    (na, nb)
                }
            };
            view.x = Some(shift(axes.x, d.x, area.width(), axes.xlog, 1.0));
            view.y = Some(shift(axes.y, d.y, area.height(), axes.ylog, -1.0));
        }
        axes.x = view.x.unwrap_or(fit_x);
        axes.y = view.y.unwrap_or(fit_y);
        if chart.x_log {
            axes.x = log_range(axes.x);
        }
        if chart.y_log {
            axes.y = log_range(axes.y);
        }
    }

    // Title and legend.
    if !chart.title.is_empty() {
        let unit = if chart.y_unit.is_empty() {
            chart.title.clone()
        } else {
            format!("{} ({})", chart.title, chart.y_unit)
        };
        let title = painter.text(
            pos2(bounds.left() + 6.0, bounds.top() + 4.0),
            Align2::LEFT_TOP,
            unit,
            panel_title(),
            color(p.text_primary),
        );
        let room = title.right() + 16.0;
        let mut legend_x = bounds.right() - RIGHT;
        // A series with no name is the one the title speaks of.
        let named = chart.series.iter().filter(|s| !s.name.is_empty());
        for s in named.rev().take(10) {
            let galley =
                painter.layout_no_wrap(s.name.clone(), mono(11.0), color(p.text_secondary));
            if legend_x - galley.size().x - 30.0 < room {
                break;
            }
            legend_x -= galley.size().x;
            painter.galley(
                pos2(legend_x, bounds.top() + 6.0),
                galley,
                color(p.text_secondary),
            );
            legend_x -= 6.0;
            painter.line_segment(
                [
                    pos2(legend_x - 14.0, bounds.top() + 13.0),
                    pos2(legend_x, bounds.top() + 13.0),
                ],
                Stroke::new(2.4, series_color(look, s.slot)),
            );
            legend_x -= 24.0;
        }
    }

    // Plot area and grid.
    painter.rect_filled(area, 6.0, color(p.surface_panel));
    let grid = Stroke::new(1.0, color(p.border_subtle));
    let minor = Stroke::new(1.0, color(p.border_subtle).gamma_multiply(0.45));
    let label = color(p.text_tertiary);
    let y_ticks: Vec<(f64, bool)> = if axes.ylog {
        log_ticks(axes.y.0, axes.y.1)
            .into_iter()
            .map(|t| (t.value, t.major))
            .collect()
    } else {
        linear_ticks(axes.y.0, axes.y.1, 4)
            .into_iter()
            .map(|v| (v, true))
            .collect()
    };
    for (v, major) in y_ticks {
        let yy = axes.fy(v);
        if yy < area.top() - 0.5 || yy > area.bottom() + 0.5 {
            continue;
        }
        if !chart.hide_grid {
            painter.line_segment(
                [pos2(area.left(), yy), pos2(area.right(), yy)],
                if major { grid } else { minor },
            );
        }
        if major {
            painter.text(
                pos2(area.left() - 6.0, yy),
                Align2::RIGHT_CENTER,
                y_label(v, axes.ylog, &chart.y_unit),
                mono(10.5),
                label,
            );
        }
    }
    let x_ticks: Vec<(f64, bool)> = if axes.xlog {
        log_ticks(axes.x.0, axes.x.1)
            .into_iter()
            .map(|t| (t.value, t.major))
            .collect()
    } else {
        linear_ticks(axes.x.0, axes.x.1, 6)
            .into_iter()
            .map(|v| (v, true))
            .collect()
    };
    for (v, major) in x_ticks {
        let xx = axes.fx(v);
        if xx < area.left() - 0.5 || xx > area.right() + 0.5 {
            continue;
        }
        if !chart.hide_grid {
            painter.line_segment(
                [pos2(xx, area.top()), pos2(xx, area.bottom())],
                if major { grid } else { minor },
            );
        }
        if major && !chart.hide_x_labels {
            let text = if chart.x_unit.is_empty() {
                axis_label(v)
            } else {
                eng(v, &chart.x_unit)
            };
            painter.text(
                pos2(xx, area.bottom() + 4.0),
                Align2::CENTER_TOP,
                text,
                mono(10.5),
                label,
            );
        }
    }
    painter.rect_stroke(
        area,
        6.0,
        Stroke::new(1.0, color(p.border_default)),
        StrokeKind::Inside,
    );

    // Traces.
    let clip = painter.with_clip_rect(area);
    let budget = (area.width() * 2.0) as usize;
    let trace = if chart.trace > 0.0 {
        chart.trace
    } else {
        TRACE
    };
    for s in &chart.series {
        let pts = decimate(&s.points, budget);
        let line: Vec<Pos2> = pts
            .iter()
            .filter(|(a, b)| a.is_finite() && b.is_finite())
            .map(|(a, b)| pos2(axes.fx(*a), axes.fy(*b)))
            .collect();
        if line.len() >= 2 {
            clip.add(Shape::line(
                line,
                Stroke::new(trace, series_color(look, s.slot)),
            ));
        }
    }

    // Crosshair and readout.
    let Some(at) = resp.hover_pos().filter(|at| area.contains(*at)) else {
        return out;
    };
    let xv = axes.x_of(at.x);
    out.hover_x = Some(xv);
    painter.line_segment(
        [pos2(at.x, area.top()), pos2(at.x, area.bottom())],
        Stroke::new(1.0, color(p.border_strong)),
    );
    let mut rows: Vec<(Color32, String)> = Vec::new();
    let mut x_shown = xv;
    for s in &chart.series {
        if let Some((px, py)) = nearest(&s.points, xv) {
            x_shown = px;
            let c = series_color(look, s.slot);
            painter.circle_filled(pos2(axes.fx(px), axes.fy(py)), 3.5, c);
            rows.push((c, format!("{}: {}", s.name, eng(py, &chart.y_unit))));
        }
    }
    let head = if chart.x_unit.is_empty() {
        axis_label(x_shown)
    } else {
        eng(x_shown, &chart.x_unit)
    };
    let mut galleys = vec![(
        color(p.text_primary),
        painter.layout_no_wrap(head, mono(11.0), color(p.text_primary)),
    )];
    for (c, text) in rows.into_iter().take(8) {
        galleys.push((c, painter.layout_no_wrap(text, mono(11.0), c)));
    }
    let w = galleys
        .iter()
        .map(|(_, g)| g.size().x)
        .fold(0.0_f32, f32::max)
        + 16.0;
    let h: f32 = galleys.iter().map(|(_, g)| g.size().y + 2.0).sum::<f32>() + 10.0;
    let mut corner = pos2(at.x + 12.0, area.top() + 6.0);
    if corner.x + w > area.right() {
        corner.x = at.x - 12.0 - w;
    }
    let boxed = Rect::from_min_size(corner, vec2(w, h));
    painter.rect_filled(boxed, 6.0, color(p.surface_overlay));
    painter.rect_stroke(
        boxed,
        6.0,
        Stroke::new(1.0, color(p.border_default)),
        StrokeKind::Inside,
    );
    let mut yy = boxed.top() + 5.0;
    for (c, g) in galleys {
        let height = g.size().y + 2.0;
        painter.galley(pos2(boxed.left() + 8.0, yy), g, c);
        yy += height;
    }
    let _ = axes.y_of(at.y);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_decade_without_a_unit_is_a_power_of_ten() {
        assert_eq!(y_label(1e-3, true, ""), "1e-3");
        assert_eq!(y_label(0.1, true, ""), "0.1");
        assert_eq!(y_label(1.0, true, ""), "1");
        assert_eq!(y_label(1e-3, true, "V"), "1 mV");
        assert_eq!(y_label(2000.0, false, ""), "2k");
    }

    #[test]
    fn engineering_values_read_naturally() {
        for (v, unit, want) in [
            (1590.0, "Hz", "1.59 kHz"),
            (1e-4, "s", "100 µs"),
            (0.0, "V", "0 V"),
            (-6.875, "V", "-6.88 V"),
            (999.7, "Hz", "1 kHz"),
        ] {
            assert_eq!(eng(v, unit), want);
        }
        assert_eq!(eng(f64::NAN, "V"), "—");
        assert_eq!(axis_label(1000.0), "1k");
    }

    #[test]
    fn ticks_are_one_two_five() {
        assert_eq!(
            linear_ticks(0.0, 10.0, 5),
            vec![0.0, 2.0, 4.0, 6.0, 8.0, 10.0]
        );
        assert!(linear_ticks(f64::NAN, 1.0, 5).is_empty());
        let l = log_ticks(10.0, 1000.0);
        assert!(l
            .iter()
            .filter(|t| t.major)
            .map(|t| t.value)
            .eq([10.0, 100.0, 1000.0]));
        assert!(log_ticks(-1.0, 10.0).is_empty());
    }

    #[test]
    fn decimation_keeps_spikes() {
        let mut pts: Vec<(f64, f64)> = (0..10_000).map(|i| (f64::from(i), 0.0)).collect();
        pts[5000].1 = 7.0;
        let d = decimate(&pts, 200);
        assert!(d.len() <= 210);
        assert!(d.iter().any(|p| p.1 == 7.0));
        assert_eq!(decimate(&pts[..3], 200).len(), 3);
    }

    #[test]
    fn nearest_skips_non_finite() {
        let pts = [(0.0, 1.0), (f64::NAN, 5.0), (2.0, 3.0)];
        assert_eq!(nearest(&pts, 1.9), Some((2.0, 3.0)));
        assert_eq!(nearest(&[], 1.0), None);
    }

    #[test]
    fn flat_and_empty_ranges_are_safe() {
        let (lo, hi) = padded_range([2.0, 2.0].into_iter(), 0.05).unwrap();
        assert!(hi > lo);
        assert!(padded_range([f64::NAN].into_iter(), 0.05).is_none());
        let (lo, hi) = padded_range([0.0, 10.0].into_iter(), 0.1).unwrap();
        assert_eq!((lo, hi), (-1.0, 11.0));
    }

    #[test]
    fn axes_round_trip_linear_and_log() {
        for log in [false, true] {
            let r = (1.0, 1000.0);
            let t = to_unit(31.6, r, log);
            assert!((from_unit(t, r, log) - 31.6).abs() < 1e-9);
        }
        assert_eq!(log_range((-1.0, 5.0)), (1.0, 10.0));
    }

    #[test]
    fn draws_in_a_headless_frame() {
        let ctx = egui::Context::default();
        let look = Look::new(crate::Mode::Dark.palette_with(crate::Accent::Torno));
        let chart = Chart {
            title: "Voltage".into(),
            y_unit: "V".into(),
            x_unit: "s".into(),
            series: vec![Series::new(
                "out",
                0,
                (0..100)
                    .map(|i| (f64::from(i), f64::from(i).sin()))
                    .collect(),
            )],
            ..Chart::default()
        };
        let mut view = ChartView::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            show(ui, &look, &chart, &mut view, Id::unique("chart-test"));
        });
        out.textures_delta.clear();
        assert!(view.is_fit());
    }
}

#[cfg(test)]
mod colour_tests {
    use super::*;
    use crate::{Accent, Mode};

    #[test]
    fn slots_keep_their_colour_and_wrap() {
        let look = Look::new(Mode::Dark.palette_with(Accent::Torno));
        assert_eq!(series_color(&look, 1), series_color(&look, 9));
        let all: std::collections::HashSet<_> = (0..8).map(|i| series_color(&look, i)).collect();
        assert_eq!(all.len(), 8);
    }

    #[test]
    fn the_yellow_is_darker_on_a_light_panel() {
        let dark = Look::new(Mode::Dark.palette_with(Accent::Torno));
        let light = Look::new(Mode::Light.palette_with(Accent::Torno));
        assert_ne!(series_color(&dark, 3), series_color(&light, 3));
    }
}
