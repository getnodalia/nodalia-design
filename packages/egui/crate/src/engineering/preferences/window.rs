// SPDX-License-Identifier: MIT
//! The Preferences window, the same in every app of the suite.

use egui::{pos2, vec2, Align2, Id, Margin, Rect, Sense, Stroke, Ui, UiBuilder};

use super::{column, scroll, search, settle, sidebar, Cx, Labels, Page, State};
use crate::engineering::{about_look, caption, field, island, label, panel_title, Look};
use crate::{creator, for_egui::color};

const HEADER: f32 = 48.0;
const FOOT: f32 = 48.0;
/// The sidebar with its padding.
const SIDE: f32 = 230.0;
const SEARCH: f32 = 250.0;
/// Between the edge of the window and what is along it.
const EDGE: f32 = 14.0;
const CLOSE: f32 = 26.0;

/// The words of the window and its size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window<'a> {
    pub title: &'a str,
    /// The line at the foot, such as "Changes apply at once"; empty for none.
    pub note: &'a str,
    /// The button at the foot that puts the page back as it came; empty for none.
    pub reset: &'a str,
    /// The id of the close button, for the app's automation.
    pub close_id: Id,
    /// The whole window. It is the same on every page.
    pub size: egui::Vec2,
}

/// What was clicked besides the settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Answer {
    pub closed: bool,
    pub reset: bool,
}

/// The surface of the window: an island with nothing between its edge and what it holds.
pub fn frame(look: &Look) -> egui::Frame {
    island(look)
        .inner_margin(Margin::ZERO)
        .stroke(Stroke::new(1.0, color(look.palette.border_subtle)))
}

/// Draws the window's inside in `ui`; the app opens the window with [`frame`]. `page` is called
/// with the id of each page to draw.
pub fn window(
    ui: &mut Ui,
    look: &Look,
    words: &Window,
    pages: &[Page],
    state: &mut State,
    labels: &Labels,
    page: impl FnMut(&mut Ui, &Cx, &str),
) -> Answer {
    settle(pages, state);
    let p = &look.palette;
    let (whole, _) = ui.allocate_exact_size(words.size, Sense::hover());
    let line = Stroke::new(1.0, color(p.border_subtle));
    let head = Rect::from_min_size(whole.min, vec2(whole.width(), HEADER));
    let has_foot = !words.note.is_empty() || !words.reset.is_empty();
    let floor = whole.bottom() - if has_foot { FOOT } else { 0.0 };
    let side = Rect::from_min_max(
        pos2(whole.left(), head.bottom()),
        pos2(whole.left() + SIDE, floor),
    );
    let main = Rect::from_min_max(side.right_top(), pos2(whole.right(), floor));
    ui.painter().hline(whole.x_range(), head.bottom(), line);
    ui.painter().vline(side.right(), side.y_range(), line);

    let mut answer = Answer::default();
    ui.painter().text(
        pos2(head.left() + EDGE + 2.0, head.center().y),
        Align2::LEFT_CENTER,
        words.title,
        egui::FontId::new(15.0, panel_title().family),
        color(p.text_primary),
    );
    let close = Rect::from_center_size(
        pos2(head.right() - EDGE - CLOSE / 2.0, head.center().y),
        vec2(CLOSE, CLOSE),
    );
    answer.closed = creator::close_button(ui, &about_look(look), close, words.close_id);
    let width = SEARCH.min(whole.width() / 3.0);
    let at = Rect::from_min_max(
        pos2(close.left() - 10.0 - width, head.top()),
        pos2(close.left() - 10.0, head.bottom()),
    );
    let mut row = ui.new_child(
        UiBuilder::new()
            .max_rect(at)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    );
    search(&mut row, look, state, labels, width);

    ui.scope_builder(UiBuilder::new().max_rect(side.shrink(8.0)), |ui| {
        egui::ScrollArea::vertical()
            .id_salt("ndl_eng_preferences_pages")
            .auto_shrink([false, false])
            .show(ui, |ui| sidebar(ui, look, pages, state));
    });
    // The scroll bar is at the window's edge and the settings keep clear of it.
    ui.scope_builder(
        UiBuilder::new().max_rect(main.shrink2(vec2(1.0, 1.0))),
        |ui| {
            scroll(state).show(ui, |ui| {
                let inside = Margin {
                    left: 22,
                    right: 22,
                    top: 14,
                    bottom: 20,
                };
                egui::Frame::NONE.inner_margin(inside).show(ui, |ui| {
                    // A fraction of a point from rounding must not bring up a scroll bar.
                    ui.set_max_width(ui.available_width().floor() - 1.0);
                    column(ui, look, pages, state, labels, false, page);
                });
            });
        },
    );

    if has_foot {
        let foot = Rect::from_min_max(pos2(whole.left(), floor), whole.max);
        ui.painter().hline(whole.x_range(), foot.top(), line);
        ui.painter().text(
            pos2(foot.right() - EDGE - 2.0, foot.center().y),
            Align2::RIGHT_CENTER,
            words.note,
            caption(),
            color(p.text_secondary),
        );
        if !words.reset.is_empty() {
            answer.reset = reset(ui, look, foot, words.reset);
        }
    }
    answer
}

/// The button at the left of the foot.
fn reset(ui: &mut Ui, look: &Look, foot: Rect, text: &str) -> bool {
    let p = &look.palette;
    let ink = color(p.text_primary);
    let words = ui.painter().layout_no_wrap(text.to_owned(), label(), ink);
    let at = Rect::from_min_size(
        pos2(foot.left() + EDGE, foot.center().y - 15.0),
        vec2(words.size().x + 26.0, 30.0),
    );
    let response = ui.interact(
        at,
        ui.scope_id().with("ndl_eng_preferences_reset"),
        Sense::click(),
    );
    let enabled = ui.is_enabled();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, text));
    let rest = field(look).fill;
    let fill = if response.hovered() {
        rest.lerp_to_gamma(ink, 0.07)
    } else {
        rest
    };
    ui.painter().rect_filled(at, 7.0, fill);
    if response.has_focus() {
        let ring = Stroke::new(2.0, color(p.border_focus));
        ui.painter()
            .rect_stroke(at.expand(2.0), 9.0, ring, egui::StrokeKind::Outside);
    }
    ui.painter()
        .galley(at.center() - words.size() / 2.0, words, ink);
    response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Accent, Mode};

    /// Whatever the page holds, the window is as big as it was asked to be, and a click on the
    /// foot's button is told apart from closing.
    #[test]
    fn the_window_keeps_its_size_and_says_what_was_clicked() {
        let look = Look::new(Mode::Dark.palette_with(Accent::Forja));
        let pages = [
            Page::new("small", "Small", "A"),
            Page::new("big", "Big", "B"),
        ];
        let words = Window {
            title: "Preferences",
            note: "Changes apply at once",
            reset: "Reset this page",
            close_id: Id::unique("close"),
            size: vec2(900.0, 500.0),
        };
        for id in ["small", "big"] {
            let ctx = egui::Context::default();
            let mut state = State {
                page: id.into(),
                query: String::new(),
            };
            let mut clicked = Answer::default();
            for frame in 0..5 {
                let mut input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1200.0, 800.0))),
                    ..Default::default()
                };
                let at = pos2(40.0, 476.0);
                if frame == 2 {
                    input.events.push(egui::Event::PointerMoved(at));
                }
                if frame == 3 {
                    for pressed in [true, false] {
                        input.events.push(egui::Event::PointerButton {
                            pos: at,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        });
                    }
                }
                let mut out = ctx.run_ui(input, |ui| {
                    let taken = ui
                        .scope(|ui| {
                            let answer = window(
                                ui,
                                &look,
                                &words,
                                &pages,
                                &mut state,
                                &Labels::default(),
                                |ui, cx, id| {
                                    let size = if id == "big" { 2000.0 } else { 20.0 };
                                    cx.section(ui, "Part", |ui| {
                                        cx.row(ui, "Setting", "", |ui| {
                                            ui.allocate_exact_size(vec2(size, size), Sense::hover())
                                        });
                                    });
                                },
                            );
                            clicked.reset |= answer.reset;
                            clicked.closed |= answer.closed;
                        })
                        .response
                        .rect;
                    assert_eq!(taken.size(), words.size, "{id}");
                });
                out.textures_delta.clear();
            }
            assert_eq!(
                clicked,
                Answer {
                    closed: false,
                    reset: true
                },
                "{id}"
            );
        }
    }
}
