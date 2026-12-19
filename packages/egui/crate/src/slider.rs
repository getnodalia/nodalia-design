//! The NDL slider: a wide capsule with a soft fill and no outline, holding an accent bar that runs
//! up to a round white thumb. egui's own `Slider` outlines its thumb with the text colour (the same
//! stroke buttons use for their ink), so it cannot be made borderless by styling alone; this widget
//! paints everything itself. Nothing is stroked: the thumb is set off from the capsule by a faint
//! disc beneath it (a fill, not a shadow or glow), which grows a little while the pointer is over
//! it or drags it.

use egui::{pos2, vec2, Color32, CornerRadius, Rect, Response, Sense, Ui, Widget};
use std::ops::RangeInclusive;

/// Height of the capsule, in points.
const CAPSULE: f32 = 26.0;
/// Gap between the capsule's edge and the bar and thumb inside it.
const INSET: f32 = 3.0;
/// Thumb diameter at rest.
const THUMB: f32 = CAPSULE - 2.0 * INSET;

/// `Slider::new(&mut value, 10.0..=400.0).logarithmic(true).width(110.0)`, added with `ui.add`.
pub struct Slider<'a> {
    value: &'a mut f64,
    range: RangeInclusive<f64>,
    logarithmic: bool,
    width: Option<f32>,
}

impl<'a> Slider<'a> {
    pub fn new(value: &'a mut f64, range: RangeInclusive<f64>) -> Self {
        Self {
            value,
            range,
            logarithmic: false,
            width: None,
        }
    }

    /// Spreads the values by their logarithm (the range must be positive); good for zoom.
    #[must_use]
    pub fn logarithmic(mut self, on: bool) -> Self {
        self.logarithmic = on;
        self
    }

    /// The rail's length; the style's `slider_width` when unset.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

fn to_unit(v: f64, lo: f64, hi: f64, log: bool) -> f32 {
    let t = if log {
        (v.max(lo).ln() - lo.ln()) / (hi.ln() - lo.ln())
    } else {
        (v - lo) / (hi - lo)
    };
    if t.is_finite() {
        t.clamp(0.0, 1.0) as f32
    } else {
        0.0
    }
}

fn from_unit(t: f32, lo: f64, hi: f64, log: bool) -> f64 {
    let t = f64::from(t.clamp(0.0, 1.0));
    if log {
        (lo.ln() + t * (hi.ln() - lo.ln())).exp()
    } else {
        lo + t * (hi - lo)
    }
}

impl Widget for Slider<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let (mut lo, mut hi) = (*self.range.start(), *self.range.end());
        if lo > hi {
            std::mem::swap(&mut lo, &mut hi);
        }
        // A logarithmic slider needs a positive, non-degenerate range; fall back to linear.
        let log = self.logarithmic && lo > 0.0 && hi > lo;
        let width = self
            .width
            .unwrap_or(ui.spacing().slider_width)
            .max(CAPSULE * 2.0);
        let height = ui.spacing().interact_size.y.max(CAPSULE);
        let (rect, mut response) =
            ui.allocate_exact_size(vec2(width, height), Sense::click_and_drag());
        let capsule = Rect::from_center_size(rect.center(), vec2(width, CAPSULE));

        // The thumb's centre travels between the two end positions.
        let travel = Rect::from_min_max(
            pos2(capsule.left() + INSET + THUMB / 2.0, rect.top()),
            pos2(capsule.right() - INSET - THUMB / 2.0, rect.bottom()),
        );
        if response.is_pointer_button_down_on() || response.clicked() {
            if let Some(p) = response.interact_pointer_pos() {
                let t = (p.x - travel.left()) / travel.width().max(1.0);
                let new = if hi > lo {
                    from_unit(t, lo, hi, log)
                } else {
                    lo
                };
                if (new - *self.value).abs() > f64::EPSILON {
                    *self.value = new;
                    response.mark_changed();
                }
            }
        }

        let enabled = ui.is_enabled();
        let current = *self.value;
        response.widget_info(|| egui::WidgetInfo::slider(enabled, current, ""));

        if ui.is_rect_visible(rect) {
            let t = if hi > lo {
                to_unit(*self.value, lo, hi, log)
            } else {
                0.0
            };
            let x = travel.left() + t * travel.width();
            let cy = rect.center().y;
            let visuals = ui.visuals();
            let ink = visuals.text_color();
            let accent = if enabled {
                visuals.selection.stroke.color
            } else {
                ink.gamma_multiply(0.3)
            };
            // The thumb is white in both themes; the accent bar behind it carries the colour.
            let thumb_fill = if enabled {
                Color32::WHITE
            } else {
                Color32::from_gray(200)
            };
            let well = ink.gamma_multiply(0.13);
            let underlay = Color32::from_black_alpha(46);

            let held = response.dragged();
            let grow = ui.ctx().animate_value_with_time(
                response.id,
                if held {
                    2.0
                } else if response.hovered() && enabled {
                    1.0
                } else {
                    0.0
                },
                0.12,
            );
            let radius = THUMB / 2.0 + grow;

            let painter = ui.painter();
            painter.rect_filled(capsule, CornerRadius::same(255), well);
            let bar = Rect::from_min_max(
                pos2(capsule.left() + INSET, cy - THUMB / 2.0),
                pos2(x + THUMB / 2.0, cy + THUMB / 2.0),
            );
            painter.rect_filled(bar, CornerRadius::same(255), accent);
            painter.circle_filled(pos2(x, cy + 0.5), radius + 1.0, underlay);
            painter.circle_filled(pos2(x, cy), radius, thumb_fill);
        }
        response
    }
}
