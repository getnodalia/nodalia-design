#![cfg(feature = "egui")]

use egui::{pos2, vec2, RawInput, Rect};

fn frame(ctx: &egui::Context, mut f: impl FnMut(&mut egui::Ui)) {
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 800.0))),
        ..RawInput::default()
    };
    let mut out = ctx.run_ui(input, |ui| f(ui));
    out.textures_delta.clear();
}

/// Draws a dialog body with `rows` rows of `width` and returns the rect of the shared button after it.
fn dialog(ctx: &egui::Context, rows: usize, width: f32) -> egui::Rect {
    let mut button = Rect::NOTHING;
    frame(ctx, |ui| {
        egui::Window::new("Preferences")
            .resizable(false)
            .show(ui.ctx(), |ui| {
                nodalia_theme::dialog::tab_body(ui, "prefs", |ui| {
                    ui.allocate_space(vec2(width, 20.0 * rows as f32));
                });
                button = ui.button("OK").rect;
            });
    });
    button
}

fn settle(ctx: &egui::Context, rows: usize, width: f32) -> egui::Rect {
    let mut last = Rect::NOTHING;
    for _ in 0..4 {
        last = dialog(ctx, rows, width);
    }
    last
}

#[test]
fn a_smaller_tab_keeps_the_dialog_and_its_buttons_in_place() {
    let ctx = egui::Context::default();
    let big = settle(&ctx, 12, 400.0);
    let small = settle(&ctx, 3, 200.0);
    assert_eq!(
        big, small,
        "the shared button moved when the tab got smaller"
    );
}

#[test]
fn a_taller_tab_than_the_window_scrolls_instead_of_growing() {
    let ctx = egui::Context::default();
    let huge = settle(&ctx, 400, 400.0);
    assert!(
        huge.bottom() < 800.0,
        "the button left the window: {huge:?}"
    );
}

#[test]
fn closing_the_dialog_forgets_the_size() {
    let ctx = egui::Context::default();
    let first_small = settle(&ctx, 3, 200.0);
    settle(&ctx, 12, 400.0);
    for _ in 0..5 {
        frame(&ctx, |_| {});
    }
    let again = settle(&ctx, 3, 200.0);
    assert_eq!(first_small.size(), again.size());
}

fn floor_dialog(ctx: &egui::Context, rows: usize, width: f32) -> egui::Rect {
    let mut button = Rect::NOTHING;
    frame(ctx, |ui| {
        egui::Window::new("Options")
            .resizable(false)
            .show(ui.ctx(), |ui| {
                let floor = nodalia_theme::dialog::TabFloor::begin(ui, "opts");
                ui.allocate_space(vec2(width, 20.0 * rows as f32));
                floor.end(ui);
                button = ui.button("OK").rect;
            });
    });
    button
}

#[test]
fn tab_floor_keeps_the_shared_button_in_place() {
    let ctx = egui::Context::default();
    let mut big = Rect::NOTHING;
    for _ in 0..4 {
        big = floor_dialog(&ctx, 12, 400.0);
    }
    let mut small = Rect::NOTHING;
    for _ in 0..4 {
        small = floor_dialog(&ctx, 3, 200.0);
    }
    assert_eq!(
        big, small,
        "the shared button moved when the tab got smaller"
    );
}
