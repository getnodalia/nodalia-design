//! The Preferences page the Nodalia office apps (Letra, Celdas, Lámina) share: a column of panes
//! on the left (General, Appearance, Editing…), the selected pane's settings on the right, and the
//! controls every pane is built from, so the three apps read as one bundle.
//!
//! The module only draws. An app lists its panes, draws the selected one with the helpers here,
//! and acts on what they return by running its own commands.
//!
//! ```no_run
//! # fn draw(ui: &mut egui::Ui) {
//! use nodalia_theme::office::{self, Look};
//! use nodalia_theme::office_prefs::{self, Pane};
//! use nodalia_theme::{Accent, Mode};
//!
//! let look = Look::new(Mode::Light.palette_with(Accent::Letra));
//! let panes = [Pane::new("general", "General", "settings"), Pane::new("editing", "Editing", "edit")];
//! let picked = office_prefs::preferences(ui, &look, &panes, "general", |ui| {
//!     office::settings(ui, "general", |ui| {
//!         office_prefs::theme_row(ui, &look, "Display theme", "light", ["System", "Light", "Dark"]);
//!     });
//! });
//! # let _ = picked;
//! # }
//! ```

use egui::{pos2, vec2, Rect, Response, Role, Sense, Ui, WidgetInfo};

use crate::{
    for_egui::{color, control_fills},
    office::{self, Look},
};

mod illustrated;
pub use illustrated::{pictures, theme_cards, Picture};

/// Width of the pane column.
pub const PANE_WIDTH: f32 = 172.0;
/// Height of a pane row.
pub const PANE_ROW: f32 = 38.0;
/// Space between the pane column and the settings.
const PANE_GAP: f32 = 20.0;

/// One entry of the pane column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pane<'a> {
    /// What [`preferences`] returns when the row is clicked.
    pub id: &'a str,
    pub label: &'a str,
    /// An NDL icon name; an unknown name draws no icon.
    pub icon: &'a str,
}

impl<'a> Pane<'a> {
    pub fn new(id: &'a str, label: &'a str, icon: &'a str) -> Self {
        Pane { id, label, icon }
    }
}

// Match words in any order, including unaccented keyboard input for translated settings.
fn folded(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter_map(|ch| match ch {
            'á' | 'à' | 'ä' | 'â' => Some('a'),
            'é' | 'è' | 'ë' | 'ê' => Some('e'),
            'í' | 'ì' | 'ï' | 'î' => Some('i'),
            'ñ' => Some('n'),
            'ó' | 'ò' | 'ö' | 'ô' => Some('o'),
            'ú' | 'ù' | 'ü' | 'û' => Some('u'),
            '\u{0300}'..='\u{0303}' | '\u{0308}' => None,
            _ => Some(ch),
        })
        .collect()
}

fn matches_setting(query: &str, pane: &str, setting: &str) -> bool {
    let line = folded(&format!("{pane} {setting}"));
    query.split_whitespace().all(|word| line.contains(word))
}

/// Search translated captions without drawing hidden controls or touching their values.
/// Only explicit selection (or Enter on a unique result) switches panes.
pub fn searchable<'a>(
    ui: &mut Ui,
    look: &Look,
    panes: &[Pane],
    selected: &str,
    labels: [&str; 2],
    terms: impl Fn(&str) -> Vec<&'a str>,
    body: impl FnOnce(&mut Ui),
) -> Option<String> {
    let key = ui.scope_id().with(("office-preference-search", ui.ctx().viewport_id()));
    let pass = ui.ctx().cumulative_pass_nr();
    let mut query = ui.ctx().data(|data| {
        data.get_temp::<(u64, String)>(key)
            .filter(|(last, _)| last.saturating_add(1) >= pass)
            .map(|(_, text)| text)
            .unwrap_or_default()
    });
    let width = ui.available_width().clamp(1.0, office::CONTENT_WIDTH);
    let enter = search_row(ui, look, labels, &mut query, width);
    ui.add_space(10.0);
    let needle = folded(query.trim());
    let picked = if needle.is_empty() {
        preferences(ui, look, panes, selected, body)
    } else {
        let mut results = Vec::new();
        for pane in panes {
            let caption = if matches_setting(&needle, pane.label, "") {
                Some(pane.label.to_owned())
            } else {
                terms(pane.id)
                    .into_iter()
                    .find(|name| matches_setting(&needle, pane.label, name))
                    .map(|name| format!("{}  ·  {name}", pane.label))
            };
            if let Some(caption) = caption {
                results.push((pane, caption));
            }
        }
        let mut next = None;
        ui.weak(format!("{}  ·  {}", labels[0], results.len()));
        for (pane, caption) in &results {
            let row = Pane::new(pane.id, caption, pane.icon);
            let hit = pane_row(ui, look, &row, selected == pane.id, width);
            if hit.clicked() || (enter && results.len() == 1) {
                next = Some(pane.id.to_owned());
            }
        }
        next
    };
    if picked.is_some() {
        query.clear();
    }
    ui.ctx().data_mut(|data| data.insert_temp(key, (pass, query)));
    picked
}

fn search_row(ui: &mut Ui, look: &Look, labels: [&str; 2], query: &mut String, width: f32) -> bool {
    let p = &look.palette;
    let ink = color(p.text_secondary);
    egui::Frame::NONE
        .fill(color(p.surface_sunken))
        .corner_radius(office::ROW_RADIUS)
        .inner_margin(egui::Margin::symmetric(10, 5))
        .show(ui, |ui| {
            ui.set_width((width - 20.0).max(1.0));
            ui.horizontal(|ui| {
                ui.set_min_height(24.0);
                ui.spacing_mut().item_spacing.x = 8.0;
                let (glass, _) = ui.allocate_exact_size(vec2(17.0, 17.0), Sense::hover());
                office::nav_icon(ui.painter(), look, glass, "search", ink, true);
                let edit = ui.add(
                    egui::TextEdit::singleline(query)
                        .hint_text(labels[0])
                        .frame(egui::Frame::NONE)
                        .char_limit(96)
                        .desired_width((ui.available_width() - 42.0).max(1.0)),
                ).accessible_name(labels[0].to_owned());
                if !query.is_empty() {
                    let (r, reset) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
                    reset.widget_info(|| WidgetInfo::labeled(Role::Button, true, labels[1]));
                    if reset.hovered() || reset.has_focus() {
                        ui.painter().rect_filled(r, 8.0, color(p.control_bg_hover));
                    }
                    office::nav_icon(ui.painter(), look, r.shrink(5.0), "close", ink, true);
                    if reset.on_hover_text(labels[1]).clicked() {
                        query.clear();
                        edit.request_focus();
                    }
                }
                edit.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter))
            }).inner
        }).inner
}

/// The pane column and `body` (the selected pane's settings) beside it, for the body of an
/// [`office::page`] titled Preferences. Returns the id of the pane clicked this frame, which the
/// app stores as the selection.
pub fn preferences(
    ui: &mut Ui,
    look: &Look,
    panes: &[Pane],
    selected: &str,
    body: impl FnOnce(&mut Ui),
) -> Option<String> {
    let mut picked = None;
    let width = ui.available_width().clamp(0.0, office::CONTENT_WIDTH);
    // Keep room for a settings label and a full selector. At compact widths, put
    // the same tabs above the settings, with as many per line as will fit.
    let compact = width < PANE_WIDTH + PANE_GAP + 440.0;
    let body = |ui: &mut Ui| {
        if let Some(pane) = panes.iter().find(|pane| pane.id == selected) {
            let heading = ui.label(
                egui::RichText::new(pane.label)
                    .font(look.bold_font(19.0))
                    .color(color(look.palette.text_primary)),
            );
            heading.widget_info(|| WidgetInfo::labeled(Role::Heading, true, pane.label));
            ui.add_space(6.0);
        }
        body(ui);
    };
    let mut tabs = |ui: &mut Ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
        for pane in panes {
            let w = if compact {
                let font = look.bold_font(13.5);
                let label = ui.painter().layout_no_wrap(
                    pane.label.to_owned(),
                    font,
                    color(look.palette.text_primary),
                );
                (label.size().x + 56.0).min(width)
            } else {
                PANE_WIDTH
            };
            if pane_row(ui, look, pane, pane.id == selected, w).clicked() {
                picked = Some(pane.id.to_owned());
            }
        }
    };
    if compact {
        ui.horizontal_wrapped(&mut tabs);
        ui.add_space(12.0);
        body(ui);
    } else {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = PANE_GAP;
            ui.vertical(|ui| {
                ui.set_width(PANE_WIDTH);
                tabs(ui);
            });
            ui.vertical(|ui| {
                ui.set_width(width - PANE_WIDTH - PANE_GAP);
                body(ui);
            });
        });
    }
    picked
}

fn pane_row(ui: &mut Ui, look: &Look, pane: &Pane, selected: bool, width: f32) -> Response {
    let p = &look.palette;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, PANE_ROW), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::Tab, true, selected, pane.label));
    let painter = ui.painter_at(rect);
    let ink = if selected {
        painter.rect_filled(rect, office::ROW_RADIUS, color(p.accent_subtle));
        let mark = pos2(rect.left() + 3.0, rect.center().y);
        let bar = Rect::from_center_size(mark, vec2(3.0, 18.0));
        painter.rect_filled(bar, 2.0, color(p.accent_default));
        color(p.accent_text)
    } else {
        if resp.hovered() {
            painter.rect_filled(rect, office::ROW_RADIUS, color(p.control_bg_hover));
        }
        color(p.text_primary)
    };
    if resp.has_focus() {
        painter.rect_stroke(
            rect,
            office::ROW_RADIUS,
            egui::Stroke::new(1.5, color(p.accent_default)),
            egui::StrokeKind::Inside,
        );
    }
    let center = pos2(rect.left() + 23.0, rect.center().y);
    let glyph = Rect::from_center_size(center, vec2(20.0, 20.0));
    office::nav_icon(&painter, look, glyph, pane.icon, ink, true);
    let font = if selected {
        look.bold_font(13.5)
    } else {
        look.font(13.5)
    };
    let mut job = egui::text::LayoutJob::simple_singleline(pane.label.to_owned(), font, ink);
    job.wrap = egui::text::TextWrapping::truncate_at_width((width - 51.0).max(0.0));
    let label = painter.layout_job(job);
    let y = center.y - label.size().y / 2.0;
    painter.galley(pos2(rect.left() + 42.0, y), label, ink);
    resp.on_hover_text(pane.label)
}

/// The three values of the display theme, in the order they are drawn.
pub const THEMES: [(&str, &str); 3] = [("system", "monitor"), ("light", "sun"), ("dark", "moon")];

/// The display theme as three icon segments (system, light, dark) in one rounded track, the
/// selected one in the accent's soft tint. `labels` are the visible and spoken names in the same
/// order; `current` is one of `"system"`, `"light"` and `"dark"`. Returns the value clicked.
pub fn theme_choice(
    ui: &mut Ui,
    look: &Look,
    current: &str,
    labels: [&str; 3],
) -> Option<&'static str> {
    let items = [
        (THEMES[0].0, THEMES[0].1, labels[0]),
        (THEMES[1].0, THEMES[1].1, labels[1]),
        (THEMES[2].0, THEMES[2].1, labels[2]),
    ];
    segmented(ui, look, current, &items)
}

/// The fill of the selected segment of a [`segmented`] track: the accent's soft tint where it
/// stands out from the track, and the panel's own colour where it does not (the light palettes'
/// tint is nearly the track's grey), so the choice made is always plain to see.
pub fn selected_fill(p: &crate::Palette) -> crate::Rgba {
    let track = control_fills(p)[0];
    let apart = |a: crate::Rgba, b: crate::Rgba| {
        let d = |x: u8, y: u8| (i32::from(x) - i32::from(y)).abs();
        d(a.r, b.r) + d(a.g, b.g) + d(a.b, b.b)
    };
    if apart(p.accent_subtle, track) >= SELECTED_APART {
        p.accent_subtle
    } else {
        p.surface_panel
    }
}

/// How far apart, summed over red, green and blue, the selected segment and the track must be.
const SELECTED_APART: i32 = 36;

/// What a segment needs besides its label: the icon on the left and the padding on both sides.
const SEGMENT_CHROME: f32 = 52.0;
/// The narrowest a segment is drawn, so every one stays a comfortable target.
const SEGMENT_MIN: f32 = 96.0;

/// The width of each segment of a [`segmented`] track that has `available` points for them, given
/// what each needs for its icon and whole label (`natural`).
///
/// With room, every segment is as wide as the widest one. When that does not fit (one long
/// translation among short ones), each takes only what it needs. When even that does not fit, the
/// widest are narrowed to a common width until the row fits, and their labels are cut short: the
/// track never grows past the space it was given, so it cannot push the page wider than the window.
pub fn segment_widths(natural: &[f32], available: f32) -> Vec<f32> {
    let count = natural.len() as f32;
    if natural.is_empty() {
        return Vec::new();
    }
    let needs: Vec<f32> = natural
        .iter()
        .map(|w| {
            if w.is_finite() {
                w.max(SEGMENT_MIN)
            } else {
                SEGMENT_MIN
            }
        })
        .collect();
    let widest = needs.iter().copied().fold(SEGMENT_MIN, f32::max);
    if !available.is_finite() || widest * count <= available {
        return vec![widest; natural.len()];
    }
    if needs.iter().sum::<f32>() <= available {
        return needs;
    }
    // Narrow the widest first: find the cap under which the row fits. Segments already under the
    // cap keep their width, and none goes under the minimum, even if the row then overflows.
    let mut sorted = needs.clone();
    sorted.sort_by(f32::total_cmp);
    let mut left = available;
    let mut cap = SEGMENT_MIN;
    for (n, width) in sorted.iter().enumerate() {
        let share = left / (sorted.len() - n) as f32;
        if *width > share {
            cap = share.max(SEGMENT_MIN);
            break;
        }
        left -= width;
    }
    needs.into_iter().map(|w| w.min(cap)).collect()
}

/// A row of icon segments in one rounded track, one selected: `(value, icon, label)` per
/// segment. Returns the value clicked this frame. Use it for two to four exclusive choices that
/// a picture says better than a word (the display theme), and a [`dropdown_row`] otherwise.
pub fn segmented<'a>(
    ui: &mut Ui,
    look: &Look,
    current: &str,
    items: &[(&'a str, &str, &str)],
) -> Option<&'a str> {
    let p = &look.palette;
    let pad = 3.0;
    let natural: Vec<f32> = items
        .iter()
        .map(|(_, _, label)| {
            let text = ui.painter().layout_no_wrap(
                (*label).to_owned(),
                look.bold_font(13.0),
                color(p.text_primary),
            );
            text.size().x + SEGMENT_CHROME
        })
        .collect();
    let widths = segment_widths(&natural, ui.available_width() - pad * 2.0);
    let height = 30.0;
    let size = vec2(widths.iter().sum::<f32>() + pad * 2.0, height + pad * 2.0);
    let (track, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter()
        .rect_filled(track, 12.0, color(control_fills(p)[0]));
    let mut picked = None;
    let mut left = track.left() + pad;
    for (n, (value, icon, label)) in items.iter().enumerate() {
        let width = widths.get(n).copied().unwrap_or(SEGMENT_MIN);
        let rect = Rect::from_min_size(pos2(left, track.top() + pad), vec2(width, height));
        left += width;
        // A label its segment cannot hold ends in an ellipsis and is shown whole on hover.
        let cut = natural.get(n).is_some_and(|needed| *needed > width + 0.5);
        let resp = ui.interact(
            rect,
            ui.make_persistent_id(("ndl_segmented", *value)),
            Sense::click(),
        );
        let selected = current == *value;
        resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, selected, *label));
        let painter = ui.painter();
        let ink = if selected {
            painter.rect_filled(rect, 9.0, color(selected_fill(p)));
            color(p.accent_text)
        } else {
            if resp.hovered() {
                painter.rect_filled(rect, 9.0, color(p.control_bg_hover));
            }
            color(p.text_secondary)
        };
        let center = pos2(rect.left() + 20.0, rect.center().y);
        let glyph = Rect::from_center_size(center, vec2(18.0, 18.0));
        office::nav_icon(painter, look, glyph, icon, ink, true);
        let font = if selected {
            look.bold_font(13.0)
        } else {
            look.font(13.0)
        };
        let mut job = egui::text::LayoutJob::simple_singleline((*label).to_owned(), font, ink);
        job.wrap =
            egui::text::TextWrapping::truncate_at_width((width - SEGMENT_CHROME + 1.0).max(0.0));
        let text = painter.layout_job(job);
        painter.galley(
            pos2(rect.left() + 36.0, rect.center().y - text.size().y / 2.0),
            text,
            ink,
        );
        if resp.clicked() && !selected {
            picked = Some(*value);
        }
        if cut {
            resp.on_hover_text(*label);
        }
    }
    picked
}

/// A settings row holding the [`segmented`] choices instead of a 220 pt column, so the row's label
/// and the segments line up with the dropdown rows around it.
pub fn segmented_row<'a>(
    ui: &mut Ui,
    look: &Look,
    label: &str,
    current: &str,
    items: &[(&'a str, &str, &str)],
) -> Option<&'a str> {
    ui.label(
        egui::RichText::new(label)
            .font(look.font(13.5))
            .color(color(look.palette.text_primary)),
    );
    let out = segmented(ui, look, current, items);
    ui.end_row();
    out
}

/// [`segmented_row`] for the display theme: system, light and dark.
pub fn theme_row(
    ui: &mut Ui,
    look: &Look,
    label: &str,
    current: &str,
    labels: [&str; 3],
) -> Option<&'static str> {
    ui.label(
        egui::RichText::new(label)
            .font(look.font(13.5))
            .color(color(look.palette.text_primary)),
    );
    let out = theme_choice(ui, look, current, labels);
    ui.end_row();
    out
}

/// A [`office::setting`] row holding a dropdown: `options` are `(value, label)` pairs, `current`
/// the value shown. Every selector in Preferences is one of these, never a row of radio buttons.
/// Returns the value picked this frame.
pub fn dropdown_row(
    ui: &mut Ui,
    look: &Look,
    label: &str,
    id: &str,
    current: &str,
    options: &[(&str, &str)],
) -> Option<String> {
    let shown = options
        .iter()
        .find(|(v, _)| *v == current)
        .map_or(current, |(_, l)| *l);
    let mut picked = None;
    let name = ui.label(
        egui::RichText::new(label)
            .font(look.font(13.5))
            .color(color(look.palette.text_primary)),
    );
    let combo = egui::ComboBox::from_id_salt(("ndl_office_dropdown", id))
        .width(office::CONTROL_WIDTH)
        .selected_text(shown)
        .show_ui(ui, |ui| {
            for (value, text) in options {
                if ui.selectable_label(current == *value, *text).clicked() {
                    picked = Some((*value).to_owned());
                }
            }
        });
    combo.response.labelled_by(name.id);
    ui.end_row();
    picked
}

/// A [`office::setting`] row holding a number: a drag value with an optional `suffix` (" min",
/// " pt"). Returns whether it changed.
pub fn number_row(
    ui: &mut Ui,
    look: &Look,
    label: &str,
    value: &mut f64,
    range: std::ops::RangeInclusive<f64>,
    speed: f64,
    suffix: &str,
) -> bool {
    let name = ui.label(
        egui::RichText::new(label)
            .font(look.font(13.5))
            .color(color(look.palette.text_primary)),
    );
    let resp = ui.add_sized(
        vec2(office::CONTROL_WIDTH, ui.spacing().interact_size.y),
        egui::DragValue::new(value)
            .range(range)
            .speed(speed)
            .suffix(suffix),
    );
    let changed = resp.changed();
    resp.labelled_by(name.id);
    ui.end_row();
    changed
}

/// A settings row holding a single-line text field, [`office::CONTROL_WIDTH`] wide. Returns whether
/// the text changed.
pub fn text_row(ui: &mut Ui, look: &Look, label: &str, text: &mut String) -> bool {
    let name = ui.label(
        egui::RichText::new(label)
            .font(look.font(13.5))
            .color(color(look.palette.text_primary)),
    );
    let resp = ui.add(egui::TextEdit::singleline(text).desired_width(office::CONTROL_WIDTH));
    let changed = resp.changed();
    resp.labelled_by(name.id);
    ui.end_row();
    changed
}

/// A checkbox with an optional line of secondary text under it. Returns whether it changed.
pub fn toggle(ui: &mut Ui, look: &Look, label: &str, hint: Option<&str>, value: &mut bool) -> bool {
    let changed = ui.checkbox(value, label).changed();
    if let Some(hint) = hint {
        ui.horizontal(|ui| {
            ui.add_space(ui.spacing().icon_width + ui.spacing().icon_spacing);
            office::hint(ui, look, hint);
        });
    }
    ui.add_space(2.0);
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Accent, Mode};

    fn frame(run: impl FnMut(&mut Ui)) {
        let ctx = egui::Context::default();
        let mut run = run;
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| run(ui));
        out.textures_delta.clear();
    }

    #[test]
    fn search_combines_pane_and_localized_control_words() {
        let q = folded("  TAMANO  interfaz  ");
        assert!(matches_setting(&q, "Interfaz", "Tamaño de interfaz"));
        assert!(matches_setting(&folded("tamaño interfaz"), "Interfaz", "Tamaño"));
        assert!(matches_setting(&folded("impresion"), "Pantalla", "Impresión"));
        assert!(matches_setting(&folded("reglas ver"), "Ver", "Mostrar reglas"));
        assert!(!matches_setting("color nube", "Ver", "Color de página"));
    }

    #[test]
    fn translated_theme_cards_hold_their_size() {
        for width in [280.0, 560.0] {
            for mode in [Mode::Light, Mode::Dark] {
                let look = Look::new(mode.palette_with(Accent::Celdas));
                let mut baseline = None;
                for current in ["light", "system", "dark"] {
                    frame(|ui| {
                        ui.set_width(width);
                        let start = ui.cursor().top();
                        let labels = ["Usar el tema del sistema", "Claro", "Oscuro"];
                        assert_eq!(theme_cards(ui, &look, "Tema", current, labels), None);
                        assert!(ui.min_rect().width() <= width + 1.0);
                        let height = ui.cursor().top() - start;
                        assert_eq!(*baseline.get_or_insert(height), height);
                    });
                }
            }
        }
    }

    #[test]
    fn nothing_is_picked_without_a_click() {
        let look = Look::new(Mode::Dark.palette_with(Accent::Letra));
        let panes = [Pane::new("a", "A", "settings"), Pane::new("b", "B", "nope")];
        frame(|ui| {
            assert_eq!(preferences(ui, &look, &panes, "a", |_| {}), None);
            assert_eq!(
                theme_choice(ui, &look, "dark", ["System", "Light", "Dark"]),
                None
            );
            office::settings(ui, "t", |ui| {
                assert_eq!(
                    dropdown_row(
                        ui,
                        &look,
                        "Units",
                        "u",
                        "cm",
                        &[("in", "Inches"), ("cm", "Centimeters")]
                    ),
                    None
                );
            });
        });
    }

    #[test]
    fn compact_preferences_leave_the_body_the_full_column() {
        let look = Look::new(Mode::Light.palette_with(Accent::Letra));
        let panes = [
            Pane::new("one", "General", "settings"),
            Pane::new("two", "Appearance", "appearance"),
        ];
        frame(|ui| {
            ui.set_width(320.0);
            preferences(ui, &look, &panes, "one", |ui| {
                assert!((ui.available_width() - 320.0).abs() < 1.0);
            });
        });
    }

    #[test]
    fn the_theme_icons_exist() {
        for (_, icon) in THEMES {
            assert!(crate::icons::get(icon).is_some(), "{icon}");
        }
    }

    #[test]
    fn segments_share_the_widest_width_when_there_is_room() {
        assert_eq!(segment_widths(&[100.0, 120.0, 90.0], 600.0), vec![120.0; 3]);
        assert_eq!(segment_widths(&[60.0, 70.0], f32::INFINITY), vec![96.0; 2]);
    }

    #[test]
    fn a_long_label_does_not_widen_the_short_ones_when_space_is_tight() {
        // "Usar la configuración del sistema" beside "Claro" and "Oscuro".
        let widths = segment_widths(&[282.0, 92.0, 98.0], 500.0);
        assert_eq!(widths, vec![282.0, 96.0, 98.0]);
    }

    #[test]
    fn the_track_never_grows_past_the_space_it_has() {
        let widths = segment_widths(&[282.0, 92.0, 98.0], 360.0);
        assert!(widths.iter().sum::<f32>() <= 360.0 + 0.01, "{widths:?}");
        assert_eq!(widths[1], 96.0);
        assert_eq!(widths[2], 98.0);
        assert!(widths[0] < 282.0);
        // Two long labels are narrowed to the same width.
        let widths = segment_widths(&[300.0, 280.0, 96.0], 400.0);
        assert_eq!(widths, vec![152.0, 152.0, 96.0]);
        // Nothing goes under the minimum, and odd input is not a panic.
        assert_eq!(segment_widths(&[300.0, 300.0], 10.0), vec![96.0; 2]);
        assert_eq!(segment_widths(&[f32::NAN], -5.0), vec![96.0]);
        assert!(segment_widths(&[], 100.0).is_empty());
    }

    #[test]
    fn a_long_theme_label_stays_inside_the_settings_column() {
        let look = Look::new(Mode::Dark.palette_with(Accent::Letra));
        let ctx = egui::Context::default();
        let mut used = 0.0;
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.allocate_ui(vec2(480.0, 200.0), |ui| {
                ui.set_max_width(480.0);
                office::settings(ui, "wide", |ui| {
                    theme_row(
                        ui,
                        &look,
                        "Interface theme:",
                        "system",
                        ["Usar la configuración del sistema", "Claro", "Oscuro"],
                    );
                });
                used = ui.min_rect().width();
            });
        });
        out.textures_delta.clear();
        assert!(
            used <= 480.5,
            "the row is {used} pt wide in a 480 pt column"
        );
    }

    #[test]
    fn the_selected_segment_stands_out_from_the_track_in_every_palette() {
        for mode in [Mode::Light, Mode::Dark] {
            for accent in [
                Accent::Letra,
                Accent::Celdas,
                Accent::Lamina,
                Accent::Nodalia,
            ] {
                let p = mode.palette_with(accent);
                let (fill, track) = (selected_fill(&p), control_fills(&p)[0]);
                let d = |x: u8, y: u8| (i32::from(x) - i32::from(y)).abs();
                let apart = d(fill.r, track.r) + d(fill.g, track.g) + d(fill.b, track.b);
                assert!(
                    apart >= SELECTED_APART,
                    "{mode:?} {accent:?}: {fill:?} on {track:?}"
                );
            }
        }
    }
}
