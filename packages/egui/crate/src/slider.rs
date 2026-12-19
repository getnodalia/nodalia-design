//! The NDL slider: a slim round rail filled with the accent up to a round thumb, with no outline
//! anywhere. egui's own `Slider` outlines its thumb with the text colour (the same stroke buttons
//! use for their ink), so it cannot be made borderless by styling alone; this widget paints the
//! thumb itself. The thumb is a solid accent disc that grows a little under the pointer and while
//! dragged, with a soft translucent ring (a fill, not a stroke) to show it is held.

use egui::{pos2, vec2, Color32, CornerRadius, Rect, Response, Sense, Ui, Widget};
use std::ops::RangeInclusive;

/// Thumb diameter at rest, in points.
const THUMB: f32 = 14.0;
const RAIL: f32 = 4.0;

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
            .max(THUMB * 2.0);
        let height = ui.spacing().interact_size.y.max(THUMB + 6.0);
        let (rect, mut response) =
            ui.allocate_exact_size(vec2(width, height), Sense::click_and_drag());

        let travel = Rect::from_min_max(
            pos2(rect.left() + THUMB / 2.0, rect.top()),
            pos2(rect.right() - THUMB / 2.0, rect.bottom()),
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
            let accent = ui.visuals().selection.stroke.color;
            // The unfilled rail is the ink colour at low strength: visible on light and dark panels alike.
            let rail = ui.visuals().text_color().gamma_multiply(0.2);
            let rail_rect = Rect::from_min_max(
                pos2(travel.left(), cy - RAIL / 2.0),
                pos2(travel.right(), cy + RAIL / 2.0),
            );
            let round = CornerRadius::same((RAIL / 2.0) as u8 + 1);
            let painter = ui.painter();
            painter.rect_filled(rail_rect, round, rail);
            let fill = Rect::from_min_max(rail_rect.min, pos2(x, rail_rect.max.y));
            painter.rect_filled(fill, round, accent);

            let held = response.dragged();
            let radius = THUMB / 2.0
                + ui.ctx().animate_value_with_time(
                    response.id,
                    if held {
                        2.0
                    } else if response.hovered() {
                        1.0
                    } else {
                        0.0
                    },
                    0.12,
                );
            if held {
                // The "held" ring is a faint fill behind the thumb, not an outline.
                let halo = accent.gamma_multiply(0.22);
                painter.circle_filled(pos2(x, cy), radius + 4.0, halo);
            }
            let thumb = if enabled { accent } else { Color32::GRAY };
            painter.circle_filled(pos2(x, cy), radius, thumb);
        }
        response
    }
}
