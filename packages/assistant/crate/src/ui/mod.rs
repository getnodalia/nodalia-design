//! The assistant's interface, the same in every Nodalia app: a button with the provider's mark,
//! a chat panel (an island on the right) and a section for Preferences.
//!
//! The app owns the layout. It puts [`button`] in its title bar, [`panel`] in a right-hand
//! container [`PANEL_WIDTH`] wide while [`Assistant::open`] is true, and [`preferences`] in its
//! Preferences page, and it calls [`Assistant::poll`] once per frame.
//!
//! ## Provider marks
//!
//! Each provider is shown with its own mark (see [`marks`]), in one flat colour that follows the
//! theme, on a neutral badge. A provider with no mark of its own, such as a company gateway,
//! shows an initial. An app can still replace any mark with [`set_mark`], and it takes effect
//! everywhere.

mod chat;
pub mod markdown;
pub mod marks;
mod prefs;

use std::sync::RwLock;

use egui::{pos2, vec2, Align2, Color32, FontId, Painter, Rect, Response, Sense, Ui};
use nodalia_theme::for_egui::color;
use nodalia_theme::office::Look;

use crate::agent::Assistant;
use crate::provider::Provider;

pub use chat::{panel, Outcome};
pub use prefs::{preferences, preferences_for, preferences_page};

/// The width of the chat panel's content.
pub const PANEL_WIDTH: f32 = 400.0;
/// The size of the title-bar button.
pub const BUTTON_SIZE: f32 = 34.0;

/// Draws an official mark inside `rect` in `ink`.
pub type Mark = fn(&Painter, Rect, Color32);

static MARKS: RwLock<Vec<(Provider, Mark)>> = RwLock::new(Vec::new());

/// Replaces `provider`'s own mark (or its initial) with `mark`.
pub fn set_mark(provider: Provider, mark: Mark) {
    if let Ok(mut marks) = MARKS.write() {
        marks.retain(|(p, _)| *p != provider);
        marks.push((provider, mark));
    }
}

fn mark_of(provider: Provider) -> Option<Mark> {
    MARKS
        .read()
        .ok()
        .and_then(|m| m.iter().find(|(p, _)| *p == provider).map(|(_, f)| *f))
}

/// The letter a provider's badge shows when it has no mark of its own.
pub fn monogram(provider: Provider) -> &'static str {
    match provider {
        Provider::Claude => "C",
        Provider::OpenAi => "O",
        Provider::Gemini => "G",
        Provider::Mistral => "M",
        Provider::OpenRouter => "R",
        Provider::Ollama => "L",
        Provider::Custom => "+",
    }
}

/// Draws `provider`'s badge in `rect`. `active` tints it with the app's accent.
pub fn badge(painter: &Painter, look: &Look, rect: Rect, provider: Provider, active: bool) {
    let p = &look.palette;
    let (fill, ink) = if active {
        (color(p.accent_subtle), color(p.accent_text))
    } else {
        (color(p.control_bg), color(p.text_primary))
    };
    painter.rect_filled(rect, rect.height() * 0.3, fill);
    mark_in(painter, look, rect, 0.22, provider, ink);
}

/// The provider's mark alone, in `ink`, with no tile behind it.
/// `inset` is the share of `rect`'s height left empty on each side.
fn mark_in(
    painter: &Painter,
    look: &Look,
    rect: Rect,
    inset: f32,
    provider: Provider,
    ink: Color32,
) {
    let inner = rect.shrink(rect.height() * inset);
    if let Some(mark) = mark_of(provider) {
        mark(painter, inner, ink);
    } else if !marks::draw(painter, inner, provider, ink) {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            monogram(provider),
            FontId::new(rect.height() * 0.5, look.bold.clone()),
            ink,
        );
    }
}

/// The button for the app's title bar: the selected provider's badge. Click it to open or close
/// the panel. A dot says the assistant is working, or waiting for you.
pub fn button(ui: &mut Ui, look: &Look, assistant: &mut Assistant) -> Response {
    button_sized(ui, look, assistant, BUTTON_SIZE)
}

/// [`button`] at `size` points square, for a title bar whose controls are shorter than
/// [`BUTTON_SIZE`]: the open state's fill must not stand taller than the bar's other controls.
pub fn button_sized(ui: &mut Ui, look: &Look, assistant: &mut Assistant, size: f32) -> Response {
    let size = size.clamp(20.0, BUTTON_SIZE);
    let p = &look.palette;
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    resp.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::Button,
            true,
            assistant.open,
            assistant.lang.t("Assistant"),
        )
    });
    let painter = ui.painter();
    if resp.is_pointer_button_down_on() {
        painter.rect_filled(rect, 10.0, color(p.control_bg_pressed));
    } else if resp.hovered() {
        painter.rect_filled(rect, 10.0, color(p.control_bg_hover));
    }
    // Flat like the title bar's other buttons: no tile, only the mark; the fill above shows
    // only on hover and press, so an idle button, open or not, leaves no outline.
    // The mark fills most of the button, as large as the comments icon beside it; only the
    // clickable area is `size`. The colour is unchanged.
    let ink = if resp.hovered() {
        p.text_primary
    } else {
        p.text_secondary
    };
    let side = (size - 4.0).clamp(14.0, 18.0);
    mark_in(
        painter,
        look,
        Rect::from_center_size(rect.center(), vec2(side, side)),
        0.04,
        assistant.settings.provider,
        color(ink),
    );
    if assistant.waiting_for_approval() || assistant.busy() {
        let dot = if assistant.waiting_for_approval() {
            p.status_warning_fg
        } else {
            p.accent_default
        };
        painter.circle_filled(
            rect.right_top() + vec2(-6.0, 6.0),
            4.0,
            color(p.surface_window),
        );
        painter.circle_filled(rect.right_top() + vec2(-6.0, 6.0), 3.0, color(dot));
    }
    if resp.clicked() {
        assistant.open = !assistant.open;
    }
    resp
}

/// A square icon button. Returns the response; `label` is for screen readers.
pub(crate) fn icon_button(ui: &mut Ui, look: &Look, icon: &str, label: &str) -> Response {
    let p = &look.palette;
    let (rect, resp) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let painter = ui.painter();
    if resp.hovered() {
        painter.rect_filled(rect, 8.0, color(p.control_bg_hover));
    }
    if let Some(icon) = nodalia_theme::icons::get(icon) {
        nodalia_theme::icons::paint(
            painter,
            Rect::from_center_size(rect.center(), vec2(18.0, 18.0)),
            icon,
            nodalia_theme::icons::Style::bold(color(p.text_secondary)),
        );
    }
    resp
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Weight {
    /// The accent.
    Primary,
    Secondary,
}

/// A text button, as tall as the NDL controls.
pub(crate) fn text_button(ui: &mut Ui, look: &Look, label: &str, weight: Weight) -> Response {
    let p = &look.palette;
    let font = FontId::new(13.0, look.bold.clone());
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, Color32::WHITE);
    let size = vec2(galley.size().x + 24.0, 30.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let (fill, ink) = match (weight, resp.hovered()) {
        (Weight::Primary, false) => (p.accent_default, p.text_on_accent),
        (Weight::Primary, true) => (p.accent_hover, p.text_on_accent),
        (Weight::Secondary, false) => (p.control_bg, p.text_primary),
        (Weight::Secondary, true) => (p.control_bg_hover, p.text_primary),
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 9.0, color(fill));
    painter.text(
        pos2(rect.center().x, rect.center().y),
        Align2::CENTER_CENTER,
        label,
        FontId::new(13.0, look.bold.clone()),
        color(ink),
    );
    resp
}

pub(crate) fn font(look: &Look, size: f32) -> FontId {
    FontId::new(size, look.regular.clone())
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use nodalia_theme::{Accent, Mode};
    use serde_json::{json, Value};

    use super::*;
    use crate::agent::{Item, Note, ToolItem, ToolState};
    use crate::host::{Host, ToolSpec};
    use crate::lang::Lang;
    use crate::settings::Settings;
    use crate::transport::Failure;

    struct Nothing;

    impl Host for Nothing {
        fn app_name(&self) -> &str {
            "Celdas"
        }
        fn guide(&self) -> String {
            String::new()
        }
        fn context(&mut self) -> Result<Value, String> {
            Ok(json!({}))
        }
        fn tools(&self) -> Vec<ToolSpec> {
            Vec::new()
        }
        fn call(&mut self, _: &str, _: &Value) -> Result<Value, String> {
            Ok(Value::Null)
        }
        fn suggestions(&self, _: Lang) -> Vec<String> {
            vec!["Sum column B".into()]
        }
        fn undo_depth(&mut self) -> usize {
            0
        }
        fn undo(&mut self, _: usize) -> Result<(), String> {
            Ok(())
        }
    }

    fn assistant(provider: Provider, lang: Lang) -> Assistant {
        let mut a = Assistant::with_settings(
            Settings {
                provider,
                ..Settings::default()
            },
            Arc::new(|| {}),
        );
        a.lang = lang;
        a.open = true;
        a
    }

    fn frames(a: &mut Assistant, mode: Mode) {
        let ctx = egui::Context::default();
        let look = Look::new(mode.palette_with(Accent::Celdas));
        for _ in 0..3 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 800.0))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                button(ui, &look, a);
                panel(ui, &look, a, &mut Nothing);
                preferences(ui, &look, a);
            });
            out.textures_delta.clear();
        }
    }

    #[test]
    fn every_state_of_the_panel_and_preferences_draws() {
        for lang in [Lang::English, Lang::Spanish] {
            for mode in [Mode::Light, Mode::Dark] {
                // Empty chat, with and without a model to ask.
                for provider in Provider::ALL {
                    frames(&mut assistant(provider, lang), mode);
                }
                let mut a = assistant(Provider::Ollama, lang);
                a.settings.set_model("llama3");
                frames(&mut a, mode);
                a.items = vec![
                    Item::User("Summarise **this**".into()),
                    Item::Assistant("# Title\n\n- one\n- two\n\n```\ncode\n```\n\n| a | b |\n|---|---|\n| 1 | 2 |".into()),
                    Item::Tool(ToolItem {
                        name: "write".into(),
                        summary: "write(cell=\"A1\")".into(),
                        detail: "{\"cell\":\"A1\"}".into(),
                        changes: true,
                        state: ToolState::Waiting,
                    }),
                    Item::Tool(ToolItem {
                        name: "read".into(),
                        summary: "read()".into(),
                        detail: "{}".into(),
                        changes: false,
                        state: ToolState::Failed("bad range".into()),
                    }),
                    Item::Tool(ToolItem {
                        name: "results".into(),
                        summary: "results()".into(),
                        detail: "{}".into(),
                        changes: false,
                        state: ToolState::Working,
                    }),
                    Item::Error(Failure::NoKey),
                    Item::Error(Failure::Network("down".into())),
                    Item::Note(Note::Stopped),
                    Item::Note(Note::Truncated),
                    Item::Note(Note::Applied {
                        steps: 3,
                        undone: false,
                    }),
                    Item::Note(Note::Applied {
                        steps: 1,
                        undone: true,
                    }),
                ];
                frames(&mut a, mode);
            }
        }
    }

    /// A long message of the user's wraps inside the panel: it used to be laid out on one line,
    /// which pushed the panel wider than its column and off the window.
    #[test]
    fn a_long_message_stays_inside_the_panel() {
        let mut a = assistant(Provider::Ollama, Lang::Spanish);
        a.settings.set_model("llama3");
        a.items = vec![Item::User(
            "Redacta un informe con portada, tablas y buen diseño sobre las ventas del último trimestre".into(),
        )];
        let long =
            "una frase larga que no cabe en una sola línea del panel del asistente ".repeat(3);
        a.items.extend([
            Item::Assistant(long.clone()),
            Item::Tool(ToolItem {
                name: "write".into(),
                summary: long.clone(),
                detail: long.clone(),
                changes: true,
                state: ToolState::Failed(long.clone()),
            }),
            Item::Error(Failure::Network(long)),
        ]);
        let ctx = egui::Context::default();
        let look = Look::new(Mode::Dark.palette_with(Accent::Celdas));
        let column = Rect::from_min_size(pos2(700.0, 0.0), vec2(300.0, 800.0));
        let mut used = Rect::NOTHING;
        for _ in 0..3 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 800.0))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(column));
                panel(&mut child, &look, &mut a, &mut Nothing);
                used = child.min_rect();
            });
            out.textures_delta.clear();
        }
        assert!(
            used.left() >= column.left() - 0.5 && used.right() <= column.right() + 0.5,
            "the panel used {used:?}, outside its column {column:?}"
        );
    }

    /// The box for the message used to be given a fixed height: with the roomier spacing of some
    /// apps, or a message of several lines, the panel ran off the bottom of the window.
    #[test]
    fn the_message_box_never_pushes_the_panel_off_the_window() {
        let look = Look::new(Mode::Dark.palette_with(Accent::Vortia));
        let column = Rect::from_min_size(pos2(0.0, 40.0), vec2(400.0, 700.0));
        for (spacing, lines) in [(3.0, 1), (14.0, 1), (8.0, 6), (8.0, 60)] {
            let mut a = assistant(Provider::Ollama, Lang::Spanish);
            a.settings.set_model("llama3");
            a.items = vec![Item::Assistant("hola\n\n".repeat(80))];
            a.draft = vec!["una línea"; lines].join("\n");
            let ctx = egui::Context::default();
            ctx.all_styles_mut(|s| s.spacing.item_spacing.y = spacing);
            let mut used = Rect::NOTHING;
            for _ in 0..4 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 800.0))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(column));
                    panel(&mut child, &look, &mut a, &mut Nothing);
                    used = child.min_rect();
                });
                out.textures_delta.clear();
            }
            assert!(
                (used.bottom() - column.bottom()).abs() < 1.5,
                "spacing {spacing}, {lines} lines: {used:?} in {column:?}"
            );
        }
    }

    #[test]
    fn a_registered_mark_replaces_the_built_in_one() {
        fn mark(_: &Painter, _: Rect, _: Color32) {}
        assert!(mark_of(Provider::Mistral).is_none());
        set_mark(Provider::Mistral, mark);
        assert!(mark_of(Provider::Mistral).is_some());
        assert!(mark_of(Provider::Gemini).is_none());
        // Every provider keeps a badge letter of its own, for when it has no mark.
        let mut letters: Vec<_> = Provider::ALL.iter().map(|p| monogram(*p)).collect();
        letters.sort_unstable();
        letters.dedup();
        assert_eq!(letters.len(), Provider::ALL.len());
    }

    struct Long;

    const LONG: &str = "Dale formato de informe con títulos y una tabla de contenido completa";

    impl Host for Long {
        fn app_name(&self) -> &str {
            "Letra"
        }
        fn guide(&self) -> String {
            String::new()
        }
        fn context(&mut self) -> Result<Value, String> {
            Ok(json!({}))
        }
        fn tools(&self) -> Vec<ToolSpec> {
            Vec::new()
        }
        fn call(&mut self, _: &str, _: &Value) -> Result<Value, String> {
            Ok(Value::Null)
        }
        fn suggestions(&self, _: Lang) -> Vec<String> {
            vec![LONG.into()]
        }
        fn undo_depth(&mut self) -> usize {
            0
        }
        fn undo(&mut self, _: usize) -> Result<(), String> {
            Ok(())
        }
    }

    /// A suggestion longer than the panel wraps inside its box instead of running past the edge.
    #[test]
    fn a_long_suggestion_wraps_inside_the_panel() {
        let ctx = egui::Context::default();
        let look = Look::new(Mode::Dark.palette_with(Accent::Celdas));
        let mut a = assistant(Provider::Ollama, Lang::Spanish);
        a.settings.set_model("llama3");
        let mut widest = 0.0_f32;
        let mut rows = 0;
        for _ in 0..3 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(330.0, 800.0))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                panel(ui, &look, &mut a, &mut Long);
            });
            out.textures_delta.clear();
            for clipped in &out.shapes {
                if let egui::epaint::Shape::Text(text) = &clipped.shape {
                    if text.galley.text() == LONG {
                        rows = text.galley.rows.len();
                        widest = text.galley.size().x;
                    }
                }
            }
        }
        assert!(rows > 1, "the suggestion should wrap, it has {rows} row(s)");
        assert!(widest <= 330.0 - 24.0, "the suggestion is {widest} wide");
    }
}
