//! The NDL scroll bar: a pill with no track and no outline that rests thin and grows under the
//! pointer, in the ink of the text so it reads on every surface in light and dark.
//!
//! [`style`] is what [`crate::for_egui::style`] puts into every egui `ScrollArea`. Apps that draw a
//! bar of their own (a canvas, a spreadsheet grid) paint it with [`paint_handle`], so those bars
//! look and react exactly like the ones egui draws.

use egui::{style::ScrollStyle, Color32, CornerRadius, Margin, Painter, Rect};

/// Width of the handle at rest.
pub const REST_WIDTH: f32 = 4.0;
/// Width of the handle once the pointer is over the bar or it is being dragged.
pub const GROWN_WIDTH: f32 = 9.0;
/// Space between the handle and the edge of the area it scrolls.
pub const EDGE_GAP: f32 = 3.0;
/// Room a bar takes beside the content, so the handle never covers it.
pub const ALLOCATED: f32 = GROWN_WIDTH + 2.0 * EDGE_GAP - 3.0;
/// Shortest handle, so a long page still leaves something to grab.
pub const HANDLE_MIN: f32 = 28.0;

/// How opaque the handle's ink is: resting, with the pointer over the scrolled area, over the bar
/// and while dragging.
const REST: f32 = 0.28;
const AREA: f32 = 0.42;
const OVER: f32 = 0.62;
const DRAG: f32 = 0.80;

/// The scroll style of every NDL `ScrollArea`.
pub fn style() -> ScrollStyle {
    ScrollStyle {
        floating: true,
        content_margin: Margin::ZERO,
        bar_width: GROWN_WIDTH,
        handle_min_length: HANDLE_MIN,
        bar_inner_margin: 0.0,
        bar_outer_margin: EDGE_GAP,
        floating_width: REST_WIDTH,
        floating_allocated_width: ALLOCATED,
        // The handle takes the widgets' ink, drawn at the opacities below.
        foreground_color: true,
        // No track, ever: only the handle shows.
        dormant_background_opacity: 0.0,
        active_background_opacity: 0.0,
        interact_background_opacity: 0.0,
        dormant_handle_opacity: REST,
        active_handle_opacity: AREA,
        interact_handle_opacity: OVER,
        ..ScrollStyle::solid()
    }
}

/// What the pointer is doing to a hand-drawn bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Touch {
    #[default]
    Rest,
    /// The pointer is over the scrolled area, not the bar.
    Area,
    /// The pointer is over the bar.
    Over,
    /// The handle is being dragged.
    Drag,
}

/// Draws a bar's handle the way egui draws its own: a pill with no track or outline, `ink` the
/// text colour of the surface behind it, thin at rest and grown when the pointer is over it.
/// `track` is where the bar lives (the strip along the area's edge); `handle` is the part of it the
/// scroll position selects. Returns the rect drawn.
pub fn paint_handle(
    painter: &Painter,
    track: Rect,
    handle: Rect,
    vertical: bool,
    touch: Touch,
    ink: Color32,
) -> Rect {
    let (opacity, width) = match touch {
        Touch::Rest => (REST, REST_WIDTH),
        Touch::Area => (AREA, REST_WIDTH),
        Touch::Over => (OVER, GROWN_WIDTH),
        Touch::Drag => (DRAG, GROWN_WIDTH),
    };
    let room = if vertical {
        track.width()
    } else {
        track.height()
    };
    let width = width.min((room - EDGE_GAP).max(1.0));
    let mut shown = handle;
    if vertical {
        shown.min.x = track.max.x - EDGE_GAP - width;
        shown.max.x = track.max.x - EDGE_GAP;
    } else {
        shown.min.y = track.max.y - EDGE_GAP - width;
        shown.max.y = track.max.y - EDGE_GAP;
    }
    let radius = CornerRadius::same(((width / 2.0).ceil()).min(255.0) as u8);
    painter.rect_filled(shown, radius, ink.gamma_multiply(opacity));
    shown
}
