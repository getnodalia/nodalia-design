//! The NDL slider: a wide capsule with a soft fill and no outline, holding an accent bar that runs
//! up to a round white thumb. egui's own `Slider` outlines its thumb with the text colour (the same
//! stroke buttons use for their ink), so it cannot be made borderless by styling alone.
//!
//! [`Slider`] has the builder methods of [`egui::Slider`], so an app moves to it by changing the
//! type. egui keeps doing the dragging, the arrow keys, the number beside the rail and what screen
//! readers hear; only the two shapes it paints, the rail and the handle, are swapped for these.
//! Nothing is stroked: the thumb is set off by a faint disc beneath it (a fill, not a shadow or
//! glow), and it grows a little while the pointer is over it, drags it or the keyboard is on it.
//!
//! A slider an app draws and drags itself takes the same look from [`Capsule`]. The bar is painted
//! in the selection stroke's colour, which `for_egui` sets to the accent; an app whose selection
//! stroke is an ink (white on a filled selection) names its accent with [`set_accent`].

use egui::emath::Numeric;
use egui::layers::ShapeIdx;
use egui::style::HandleShape;
use egui::{
    pos2, vec2, Color32, Context, CornerRadius, Id, IntoAtoms, Mesh, Painter, Pos2, Rect, Response,
    Shape, SliderClamping, Ui, Widget, WidgetText,
};
use std::ops::RangeInclusive;

/// Height of the capsule, in points, unless the caller asks for another.
const CAPSULE: f32 = 26.0;
/// Gap between the capsule's edge and the bar and thumb inside it, and the gap in short capsules.
const INSET: f32 = 3.0;
const SHORT_INSET: f32 = 2.0;
/// Capsules under this height use the short gap, so the thumb stays easy to see.
const SHORT: f32 = 20.0;
/// The shortest capsule that still holds a thumb.
const MIN_CAPSULE: f32 = 14.0;

fn accent_id() -> Id {
    Id::unique("ndl-slider-accent")
}

/// The colour every slider's bar fills with, for apps whose `selection.stroke` is not their accent.
/// Call it where the app applies its theme.
pub fn set_accent(ctx: &Context, accent: Color32) {
    ctx.data_mut(|d| d.insert_temp(accent_id(), accent));
}

fn accent(ui: &Ui) -> Color32 {
    ui.data(|d| d.get_temp(accent_id()))
        .unwrap_or(ui.visuals().selection.stroke.color)
}

/// `Slider::new(&mut zoom, 10.0..=400.0).logarithmic(true).show_value(false).width(110.0)`, added
/// with `ui.add`.
#[must_use = "add it with `ui.add`"]
pub struct Slider<'a> {
    inner: egui::Slider<'a>,
    width: Option<f32>,
    height: f32,
}

/// An `egui::Slider` already set up, painted as this one.
impl<'a> From<egui::Slider<'a>> for Slider<'a> {
    fn from(inner: egui::Slider<'a>) -> Self {
        Self {
            inner,
            width: None,
            height: CAPSULE,
        }
    }
}

impl<'a> Slider<'a> {
    pub fn new<Num: Numeric>(value: &'a mut Num, range: RangeInclusive<Num>) -> Self {
        egui::Slider::new(value, range).into()
    }

    pub fn from_get_set(
        range: RangeInclusive<f64>,
        get_set_value: impl 'a + FnMut(Option<f64>) -> f64,
    ) -> Self {
        egui::Slider::from_get_set(range, get_set_value).into()
    }

    fn map(mut self, f: impl FnOnce(egui::Slider<'a>) -> egui::Slider<'a>) -> Self {
        self.inner = f(self.inner);
        self
    }

    /// The capsule's length; the style's `slider_width` when unset.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// The capsule's height, for rows too short for the usual 26 points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Whether the value stands beside the capsule as an editable number (it does by default).
    pub fn show_value(self, on: bool) -> Self {
        self.map(|s| s.show_value(on))
    }

    /// A label after the slider, which also names it to screen readers.
    pub fn text(self, text: impl Into<WidgetText>) -> Self {
        self.map(|s| s.text(text))
    }

    pub fn prefix(self, prefix: impl IntoAtoms<'a>) -> Self {
        self.map(|s| s.prefix(prefix))
    }

    pub fn suffix(self, suffix: impl IntoAtoms<'a>) -> Self {
        self.map(|s| s.suffix(suffix))
    }

    /// Spreads the values by their logarithm; good for zoom.
    pub fn logarithmic(self, on: bool) -> Self {
        self.map(|s| s.logarithmic(on))
    }

    /// Where a logarithmic slider that starts at zero stops telling small values apart.
    pub fn smallest_positive(self, smallest: f64) -> Self {
        self.map(|s| s.smallest_positive(smallest))
    }

    pub fn clamping(self, clamping: SliderClamping) -> Self {
        self.map(|s| s.clamping(clamping))
    }

    pub fn step_by(self, step: f64) -> Self {
        self.map(|s| s.step_by(step))
    }

    pub fn integer(self) -> Self {
        self.map(egui::Slider::integer)
    }

    pub fn min_decimals(self, n: usize) -> Self {
        self.map(|s| s.min_decimals(n))
    }

    pub fn max_decimals(self, n: usize) -> Self {
        self.map(|s| s.max_decimals(n))
    }

    pub fn fixed_decimals(self, n: usize) -> Self {
        self.map(|s| s.fixed_decimals(n))
    }

    pub fn custom_formatter(
        self,
        formatter: impl 'a + Fn(f64, RangeInclusive<usize>) -> String,
    ) -> Self {
        self.map(|s| s.custom_formatter(formatter))
    }

    pub fn custom_parser(self, parser: impl 'a + Fn(&str) -> Option<f64>) -> Self {
        self.map(|s| s.custom_parser(parser))
    }
}

impl Widget for Slider<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.scope(|ui| {
            let capsule_height = self.height.max(MIN_CAPSULE);
            let spacing = ui.spacing_mut();
            spacing.slider_width = self
                .width
                .unwrap_or(spacing.slider_width)
                .max(capsule_height * 2.0);
            spacing.interact_size.y = capsule_height;
            // egui keeps its handle `height / 2.5 * aspect_ratio` from each end of the rail; this
            // ratio puts the thumb concentric with the capsule's round ends.
            let row = ui
                .text_style_height(&egui::TextStyle::Body)
                .max(capsule_height);
            let aspect_ratio = (capsule_height / 2.0) / (row / 2.5);

            let layer = ui.layer_id();
            let first = ui.ctx().graphics(|g| {
                g.get(layer)
                    .map_or(ShapeIdx(0), egui::layers::PaintList::next_idx)
            });
            let response = ui.add(
                self.inner
                    .trailing_fill(false)
                    .handle_shape(HandleShape::Rect { aspect_ratio }),
            );
            repaint(ui, &response, first, capsule_height);
            response
        })
        .inner
    }
}

/// Swaps the rail and the handle egui has just painted, the first two shapes since `first`, for the
/// capsule, its bar and the thumb. Anything else found there is left alone.
fn repaint(ui: &Ui, response: &Response, first: ShapeIdx, height: f32) {
    let handle_idx = ShapeIdx(first.0 + 1);
    let layer = ui.layer_id();
    let mut rail = None;
    let mut handle = None;
    ui.ctx().graphics_mut(|g| {
        let list = g.entry(layer);
        if list.next_idx().0 <= handle_idx.0 {
            return;
        }
        list.mutate_shape(first, |s| {
            if let Shape::Rect(r) = &s.shape {
                rail = Some(r.rect);
            }
        });
        list.mutate_shape(handle_idx, |s| {
            if let Shape::Rect(r) = &s.shape {
                handle = Some(r.rect.center());
            }
        });
    });
    let (Some(rail), Some(thumb)) = (rail, handle) else {
        return;
    };

    let capsule = Rect::from_center_size(rail.center(), vec2(rail.width(), height));
    // `response` also covers the number beside the capsule, which must not wake the thumb.
    let held = response.is_pointer_button_down_on()
        && ui
            .input(|i| i.pointer.press_origin())
            .is_some_and(|p| capsule.contains(p));
    let hovered = response
        .hover_pos()
        .is_some_and(|p| capsule.contains(p) && response.hovered());
    let look = Look {
        capsule,
        thumb: Some(thumb.x),
        from: None,
        gradient: &[],
        enabled: ui.is_enabled(),
        grow: grow(ui, response, ui.is_enabled(), hovered, held),
    };
    let [well, ink] = look.shapes(ui, ui.painter().opacity());
    ui.ctx().graphics_mut(|g| {
        let list = g.entry(layer);
        list.mutate_shape(first, |s| s.shape = well);
        list.mutate_shape(handle_idx, |s| s.shape = ink);
    });
}

/// How much wider than at rest the thumb is, animated.
fn grow(ui: &Ui, response: &Response, enabled: bool, hovered: bool, held: bool) -> f32 {
    let target = if !enabled {
        0.0
    } else if held {
        2.0
    } else if hovered || response.has_focus() {
        1.0
    } else {
        0.0
    };
    ui.ctx()
        .animate_value_with_time(response.id.with("ndl-slider-thumb"), target, 0.12)
}

/// The capsule alone, for a slider an app drags itself: [`Slider`] does not fit a row that resets
/// on double click, starts its bar in the middle or shows a colour ramp.
///
/// `travel` is the line the thumb's centre moves along, so the app's own mapping between pointer
/// and value stays as it is; the capsule reaches [`Capsule::overhang`] past each end of it.
///
/// ```ignore
/// Capsule::new(track, fraction).height(16.0).from(0.5).paint(ui, &response);
/// ```
#[must_use = "call `paint`"]
pub struct Capsule<'a> {
    travel: Rect,
    fraction: Option<f32>,
    height: f32,
    from: Option<f32>,
    gradient: &'a [Color32],
    enabled: bool,
}

impl<'a> Capsule<'a> {
    /// `fraction` is where the value stands along `travel`, from 0 to 1.
    pub fn new(travel: Rect, fraction: f32) -> Self {
        Self {
            travel,
            fraction: Some(fraction),
            height: CAPSULE,
            from: None,
            gradient: &[],
            enabled: true,
        }
    }

    /// A capsule with no bar and no thumb, for a selection whose values differ.
    pub fn mixed(travel: Rect) -> Self {
        Self {
            fraction: None,
            ..Self::new(travel, 0.0)
        }
    }

    /// How far a capsule this high reaches past each end of the thumb's travel.
    pub fn overhang(height: f32) -> f32 {
        height.max(MIN_CAPSULE) / 2.0
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Where the bar starts, from 0 to 1, when that is not the capsule's beginning: 0.5 for a value
    /// that goes both ways from zero.
    pub fn from(mut self, fraction: f32) -> Self {
        self.from = Some(fraction);
        self
    }

    /// Fills the capsule with a ramp of evenly spaced colours in place of the well and the bar.
    /// Fewer than two colours change nothing.
    pub fn gradient(mut self, colors: &'a [Color32]) -> Self {
        self.gradient = colors;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Paints it; `response` is the app's own, and moves the thumb's size.
    pub fn paint(self, ui: &Ui, response: &Response) {
        self.paint_with(ui, ui.painter(), response);
    }

    /// [`Capsule::paint`] through another painter, for its clip or layer.
    pub fn paint_with(self, ui: &Ui, painter: &Painter, response: &Response) {
        let enabled = self.enabled && ui.is_enabled();
        let height = self.height.max(MIN_CAPSULE);
        // A NaN from an empty range stands at the start.
        let x = |f: f32| {
            let f = if f.is_finite() {
                f.clamp(0.0, 1.0)
            } else {
                0.0
            };
            self.travel.left() + self.travel.width() * f
        };
        let look = Look {
            capsule: Rect::from_center_size(
                self.travel.center(),
                vec2(self.travel.width() + 2.0 * Self::overhang(height), height),
            ),
            thumb: self.fraction.map(x),
            from: self.from.map(x),
            gradient: self.gradient,
            enabled,
            grow: grow(
                ui,
                response,
                enabled,
                response.hovered(),
                response.is_pointer_button_down_on(),
            ),
        };
        // The painter applies its own opacity to what it is handed.
        painter.extend(look.shapes(ui, 1.0));
    }
}

/// Where everything goes, in points.
struct Look<'a> {
    capsule: Rect,
    thumb: Option<f32>,
    from: Option<f32>,
    gradient: &'a [Color32],
    enabled: bool,
    grow: f32,
}

impl Look<'_> {
    /// The well, then the bar and the thumb.
    fn shapes(&self, ui: &Ui, opacity: f32) -> [Shape; 2] {
        let paint = |c: Color32| c.gamma_multiply(opacity);
        let text = ui.visuals().text_color();
        let round = CornerRadius::same(255);
        let ramp = self.gradient.len() >= 2;
        let well = if ramp {
            let dim = if self.enabled { opacity } else { opacity * 0.4 };
            ramp_shape(self.capsule, self.gradient, dim, ui.pixels_per_point())
        } else {
            Shape::rect_filled(self.capsule, round, paint(text.gamma_multiply(0.13)))
        };
        let Some(x) = self.thumb else {
            return [well, Shape::Noop];
        };

        let height = self.capsule.height();
        let rest = height / 2.0 - if height < SHORT { SHORT_INSET } else { INSET };
        let thumb = pos2(x, self.capsule.center().y);
        let mut ink = Vec::with_capacity(3);
        if !ramp {
            let accent = if self.enabled {
                accent(ui)
            } else {
                text.gamma_multiply(0.3)
            };
            let start = self
                .from
                .unwrap_or(self.capsule.left() + height / 2.0 - rest);
            let bar = Rect::from_min_max(
                pos2(start.min(thumb.x - rest), thumb.y - rest),
                pos2(start.max(thumb.x + rest), thumb.y + rest),
            );
            ink.push(Shape::rect_filled(bar, round, paint(accent)));
        }
        ink.push(Shape::circle_filled(
            thumb + vec2(0.0, 0.5),
            rest + self.grow + 1.0,
            paint(Color32::from_black_alpha(46)),
        ));
        let fill = if self.enabled {
            Color32::WHITE
        } else {
            Color32::from_gray(200)
        };
        ink.push(Shape::circle_filled(thumb, rest + self.grow, paint(fill)));
        [well, Shape::Vec(ink)]
    }
}

/// A capsule filled with evenly spaced colours. egui has no gradient fill, so this is a mesh of
/// columns, with a one-pixel fading edge as egui gives its own shapes.
fn ramp_shape(capsule: Rect, colors: &[Color32], opacity: f32, pixels_per_point: f32) -> Shape {
    const CAP_STEPS: usize = 10;
    let radius = capsule.height() / 2.0;
    let feather = 0.5 / pixels_per_point.max(0.1);
    let (left, right) = (capsule.left() + radius, capsule.right() - radius);
    // Each column: the middle of its circle, and its angle there (cosine, sine).
    let mut columns: Vec<(f32, f32, f32)> = Vec::new();
    for i in 0..=CAP_STEPS {
        let a = std::f32::consts::FRAC_PI_2 * i as f32 / CAP_STEPS as f32;
        columns.push((left, -a.cos(), a.sin()));
    }
    let last = (colors.len() - 1) as f32;
    for i in 0..colors.len() {
        let x = capsule.left() + capsule.width() * i as f32 / last;
        if x > left && x < right {
            columns.push((x, 0.0, 1.0));
        }
    }
    for i in (0..=CAP_STEPS).rev() {
        let a = std::f32::consts::FRAC_PI_2 * i as f32 / CAP_STEPS as f32;
        columns.push((right, a.cos(), a.sin()));
    }

    let at = |x: f32| {
        let f = ((x - capsule.left()) / capsule.width().max(1.0)).clamp(0.0, 1.0) * last;
        let i = (f as usize).min(colors.len() - 2);
        colors[i]
            .lerp_to_gamma(colors[i + 1], f - i as f32)
            .gamma_multiply(opacity)
    };
    let mut mesh = Mesh::default();
    for (n, (middle, cos, sin)) in columns.into_iter().enumerate() {
        let point = |r: f32, side: f32| -> Pos2 {
            pos2(middle + cos * r, capsule.center().y + side * sin * r)
        };
        let color = at(middle + cos * radius);
        mesh.colored_vertex(point(radius + feather, -1.0), Color32::TRANSPARENT);
        mesh.colored_vertex(point(radius - feather, -1.0), color);
        mesh.colored_vertex(point(radius - feather, 1.0), color);
        mesh.colored_vertex(point(radius + feather, 1.0), Color32::TRANSPARENT);
        if n > 0 {
            let b = 4 * n as u32;
            let a = b - 4;
            for k in 0..3 {
                mesh.add_triangle(a + k, b + k, a + k + 1);
                mesh.add_triangle(b + k, b + k + 1, a + k + 1);
            }
        }
    }
    Shape::mesh(mesh)
}
