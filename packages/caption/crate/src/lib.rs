//! Windows caption buttons inside the app's own header.
//!
//! The buttons look and behave like Windows' own: 46 pt wide, the full height of the bar, a red
//! Close, and Snap Layouts when the pointer rests on Maximize. The app owns the window: it asks
//! for no decorations ([`WANTED`]), drags it by the header and resizes it from its edges.

use egui::{
    pos2, vec2, Color32, Id, Rect, Role, Sense, Stroke, StrokeKind, Ui, UiBuilder, ViewportCommand,
};

#[cfg(any(windows, test))]
mod taskbar;
#[cfg(windows)]
mod win;

/// Whether this system's windows want these buttons.
pub const WANTED: bool = cfg!(windows);

/// One button's width.
pub const BUTTON_WIDTH: f32 = 46.0;

/// The room the three buttons take at the right end of the bar.
pub const WIDTH: f32 = 3.0 * BUTTON_WIDTH;

/// Close's hover fill, the one Windows uses.
const CLOSE: Color32 = Color32::from_rgb(0xC4, 0x2B, 0x1C);

/// The buttons' names for screen readers, in the app's language.
#[derive(Clone, Copy)]
pub struct Labels<'a> {
    pub minimize: &'a str,
    pub maximize: &'a str,
    pub restore: &'a str,
    pub close: &'a str,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Button {
    Minimize,
    Maximize,
    Close,
}

/// Where the three buttons go at the right end of `bar`, left to right.
fn rects(bar: Rect) -> [Rect; 3] {
    [3.0, 2.0, 1.0].map(|from_right| {
        Rect::from_min_size(
            pos2(bar.right() - from_right * BUTTON_WIDTH, bar.top()),
            vec2(BUTTON_WIDTH, bar.height()),
        )
    })
}

/// The bar the buttons belong to for a header row that may be padded inside it: it reaches the
/// window's top and right edges, with the row's padding above repeated below.
fn bar(row: Rect, window: Rect) -> Rect {
    let above = (row.top() - window.top()).max(0.0);
    Rect::from_min_max(
        pos2(row.left(), row.top() - above),
        pos2(row.right().max(window.right()), row.bottom() + above),
    )
}

/// Draws the buttons for the header `row` and returns what to send to the window. They sit in the
/// window's top right corner, as Windows' own do, whatever padding the row has. Close asks the
/// window to close, so an app's unsaved-work guard sees it as the system's close.
pub fn show(ui: &Ui, row: Rect, labels: Labels<'_>) -> Option<ViewportCommand> {
    let ctx = ui.ctx();
    let bar = bar(row, ctx.content_rect());
    // The row's own clip may stop at its padding: the buttons reach past it.
    let mut corner = Ui::new(
        ctx.clone(),
        Id::unique(("nodalia-caption-bar", ctx.viewport_id())),
        UiBuilder::new().layer_id(ui.layer_id()).max_rect(bar),
    );
    corner.set_clip_rect(bar);
    *corner.visuals_mut() = ui.visuals().clone();
    let ui = &corner;
    let (maximized, focused) = ctx.input(|i| {
        let viewport = i.viewport();
        (
            viewport.maximized.unwrap_or(false),
            viewport.focused.unwrap_or(true),
        )
    });
    let rects = rects(bar);
    // Windows keeps the pointer over Maximize for itself (Snap Layouts), so egui never sees it.
    #[cfg(windows)]
    let system = {
        let ppp = ctx.pixels_per_point();
        let right = ctx.content_rect().right();
        win::sync([
            (right - rects[1].left()) * ppp,
            (right - rects[1].right()) * ppp,
            rects[1].top() * ppp,
            rects[1].bottom() * ppp,
        ])
    };
    #[cfg(not(windows))]
    let system = (false, false);

    let mut command = None;
    for (button, rect) in [Button::Minimize, Button::Maximize, Button::Close]
        .into_iter()
        .zip(rects)
    {
        let label = match button {
            Button::Minimize => labels.minimize,
            Button::Maximize if maximized => labels.restore,
            Button::Maximize => labels.maximize,
            Button::Close => labels.close,
        };
        let id = Id::unique(("nodalia-caption", button as u8, ctx.viewport_id()));
        let response = ui.interact(rect, id, Sense::CLICK);
        response.widget_info(|| egui::WidgetInfo::labeled(Role::Button, true, label));
        let on_system = button == Button::Maximize;
        let hovered = response.hovered() || (on_system && system.0);
        let pressed = response.is_pointer_button_down_on() || (on_system && system.1);
        paint(ui, rect, button, maximized, focused, hovered, pressed);
        if response.clicked() {
            command = Some(match button {
                Button::Minimize => ViewportCommand::Minimized(true),
                Button::Maximize => ViewportCommand::Maximized(!maximized),
                Button::Close => ViewportCommand::Close,
            });
        }
    }
    command
}

fn paint(
    ui: &Ui,
    rect: Rect,
    button: Button,
    maximized: bool,
    focused: bool,
    hovered: bool,
    pressed: bool,
) {
    let visuals = ui.visuals();
    let base = if visuals.dark_mode {
        Color32::WHITE
    } else {
        Color32::BLACK
    };
    let close = button == Button::Close && (hovered || pressed);
    let fill = if close {
        if pressed {
            CLOSE.gamma_multiply(0.85)
        } else {
            CLOSE
        }
    } else if pressed {
        base.gamma_multiply(0.05)
    } else if hovered {
        base.gamma_multiply(0.09)
    } else {
        Color32::TRANSPARENT
    };
    let ink = if close {
        Color32::WHITE
    } else if focused {
        base.gamma_multiply(0.9)
    } else {
        base.gamma_multiply(0.45)
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, fill);
    // The glyphs are 10 pt, snapped to the pixel grid so the hairlines stay sharp.
    let pixel = 1.0 / ui.ctx().pixels_per_point();
    let stroke = Stroke::new(pixel.max(1.0), ink);
    let c = rect.center();
    let c = pos2(
        (c.x / pixel).floor() * pixel + pixel / 2.0,
        (c.y / pixel).floor() * pixel + pixel / 2.0,
    );
    let square = |min: egui::Pos2, side: f32| Rect::from_min_size(min, vec2(side, side));
    match button {
        Button::Minimize => {
            painter.line_segment([c + vec2(-5.0, 0.0), c + vec2(5.0, 0.0)], stroke);
        }
        Button::Maximize if maximized => {
            // Two overlapping squares: the back one shows its top and right edges.
            let front = square(c + vec2(-5.0, -3.0), 8.0);
            painter.rect_stroke(front, 1.0, stroke, StrokeKind::Middle);
            for segment in [
                [c + vec2(-3.0, -5.0), c + vec2(5.0, -5.0)],
                [c + vec2(5.0, -5.0), c + vec2(5.0, 3.0)],
            ] {
                painter.line_segment(segment, stroke);
            }
        }
        Button::Maximize => {
            painter.rect_stroke(
                square(c - vec2(5.0, 5.0), 10.0),
                1.0,
                stroke,
                StrokeKind::Middle,
            );
        }
        Button::Close => {
            painter.line_segment([c + vec2(-5.0, -5.0), c + vec2(5.0, 5.0)], stroke);
            painter.line_segment([c + vec2(-5.0, 5.0), c + vec2(5.0, -5.0)], stroke);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, PointerButton, RawInput};

    const LABELS: Labels<'static> = Labels {
        minimize: "Minimize",
        maximize: "Maximize",
        restore: "Restore",
        close: "Close",
    };

    fn header() -> Rect {
        Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 44.0))
    }

    /// Clicks at `at`, with the buttons drawn for `row`, and returns what `show` asked for.
    fn click(row: Rect, at: egui::Pos2) -> Option<ViewportCommand> {
        let ctx = egui::Context::default();
        let button = |pressed| Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let mut command = None;
        for events in [
            vec![],
            vec![Event::PointerMoved(at)],
            vec![button(true)],
            vec![button(false)],
        ] {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0))),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                command = show(ui, row, LABELS).or(command.take());
            });
            output.textures_delta.clear();
        }
        command
    }

    #[test]
    fn the_buttons_end_at_the_right_edge_and_fill_the_bar() {
        let [minimize, maximize, close] = rects(header());
        assert_eq!(close.right(), 800.0);
        assert_eq!(minimize.left(), 800.0 - WIDTH);
        assert_eq!(maximize.left(), minimize.right());
        assert!([minimize, maximize, close]
            .iter()
            .all(|r| r.height() == 44.0 && r.width() == BUTTON_WIDTH));
    }

    #[test]
    fn each_button_asks_the_window_for_its_own_action() {
        let [minimize, maximize, close] = rects(header()).map(|r| r.center());
        assert_eq!(
            click(header(), minimize),
            Some(ViewportCommand::Minimized(true))
        );
        assert_eq!(
            click(header(), maximize),
            Some(ViewportCommand::Maximized(true))
        );
        assert_eq!(click(header(), close), Some(ViewportCommand::Close));
        assert_eq!(click(header(), pos2(100.0, 20.0)), None);
    }

    #[test]
    fn a_padded_row_still_gets_its_buttons_in_the_corner_of_the_window() {
        let window = Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0));
        let row = Rect::from_min_max(pos2(8.0, 6.0), pos2(792.0, 42.0));
        let full = bar(row, window);
        assert_eq!(
            (full.top(), full.right(), full.bottom()),
            (0.0, 800.0, 48.0)
        );
        assert_eq!(click(row, pos2(799.0, 1.0)), Some(ViewportCommand::Close));
    }
}
