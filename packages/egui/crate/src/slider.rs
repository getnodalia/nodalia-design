//! The NDL slider: a wide capsule with a soft fill and no outline, holding an accent bar that runs
//! up to a round white thumb. egui's own `Slider` outlines its thumb with the text colour (the same
//! stroke buttons use for their ink), so it cannot be made borderless by styling alone.
//!
//! [`Slider`] has the builder methods of [`egui::Slider`], so an app moves to it by changing the
//! type. egui keeps doing the dragging, the arrow keys, the number beside the rail and what screen
//! readers hear; only the two shapes it paints, the rail and the handle, are swapped for these.
//! Nothing is stroked: the thumb is set off by a faint disc beneath it (a fill, not a shadow or
//! glow), and it grows a little while the pointer is over it, drags it or the keyboard is on it.

use egui::emath::Numeric;
use egui::layers::ShapeIdx;
use egui::style::HandleShape;
use egui::{
    pos2, vec2, Color32, CornerRadius, IntoAtoms, Rect, Response, Shape, SliderClamping, Ui,
    Widget, WidgetText,
};
use std::ops::RangeInclusive;

/// Height of the capsule, in points, unless the caller asks for another.
const CAPSULE: f32 = 26.0;
/// Gap between the capsule's edge and the bar and thumb inside it.
const INSET: f32 = 3.0;
/// The shortest capsule that still holds a thumb.
const MIN_CAPSULE: f32 = 14.0;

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
    let enabled = ui.is_enabled();
    let grow = ui.ctx().animate_value_with_time(
        response.id.with("ndl-slider-thumb"),
        if held {
            2.0
        } else if enabled && (hovered || response.has_focus()) {
            1.0
        } else {
            0.0
        },
        0.12,
    );

    let opacity = ui.painter().opacity();
    let paint = |c: Color32| c.gamma_multiply(opacity);
    let well = ui.visuals().text_color().gamma_multiply(0.13);
    let accent = if enabled {
        ui.visuals().selection.stroke.color
    } else {
        ui.visuals().text_color().gamma_multiply(0.3)
    };
    let thumb_fill = if enabled {
        Color32::WHITE
    } else {
        Color32::from_gray(200)
    };
    let round = CornerRadius::same(255);
    let rest = height / 2.0 - INSET;
    let bar = Rect::from_min_max(
        pos2(capsule.left() + INSET, thumb.y - rest),
        pos2(thumb.x + rest, thumb.y + rest),
    );
    let ink = Shape::Vec(vec![
        Shape::rect_filled(bar, round, paint(accent)),
        Shape::circle_filled(
            thumb + vec2(0.0, 0.5),
            rest + grow + 1.0,
            paint(Color32::from_black_alpha(46)),
        ),
        Shape::circle_filled(thumb, rest + grow, paint(thumb_fill)),
    ]);
    ui.ctx().graphics_mut(|g| {
        let list = g.entry(layer);
        list.mutate_shape(first, |s| {
            s.shape = Shape::rect_filled(capsule, round, paint(well));
        });
        list.mutate_shape(handle_idx, |s| s.shape = ink);
    });
}
