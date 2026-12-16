//! The editable list box of the Nodalia office apps: the Font and Font Size boxes of Letra,
//! Celdas and Lámina are this one control, so the three look and behave the same.
//!
//! It is one filled field with the text inside and a chevron at its end (no outline: the fill is
//! what sets it apart), and a list under it. Typing narrows the list when `search` is on (the
//! Font box) and applies the typed text as it is when nothing in the list matches, since a
//! document may name a font that is not installed. Up and Down move the highlight, Enter applies
//! the highlighted entry or the typed text, Escape puts the current value back. The Size box is
//! the same control without search: Enter applies exactly what was typed.
//!
//! The control only draws and answers with the chosen text; the app acts on it.

use egui::{
    pos2, vec2, Align, Align2, Color32, CornerRadius, FontId, Id, Key, Layout, Modifiers, Order,
    Rect, Response, Sense, Shape, Stroke, TextEdit, Ui, UiBuilder,
};

/// Height of the field, the same in every office app.
pub const HEIGHT: f32 = 26.0;
/// Width of the chevron's area.
const ARROW: f32 = 22.0;
/// Height of one row of the list.
const ROW: f32 = 26.0;
/// Most the list shows before it scrolls.
const MAX_LIST: f32 = 340.0;
/// Radius of the field and of the list.
const RADIUS: u8 = 8;

/// A list entry drawn by the app (a font drawn in its own face, say): paint it into `ui` and
/// return the response of what was drawn.
pub type Preview<'a> = &'a dyn Fn(&mut Ui, &str) -> Response;

/// What to draw.
pub struct Combo<'a> {
    /// Unique among the combos of the window.
    pub id: &'a str,
    /// Width of the field in points.
    pub width: f32,
    /// The value now in effect.
    pub current: &'a str,
    /// The entries, in list order.
    pub items: &'a [String],
    /// Recently used entries, listed first under `recent_heading` while nothing is typed.
    pub recent: &'a [String],
    pub recent_heading: &'a str,
    /// The heading over `items` when `recent` is shown.
    pub all_heading: &'a str,
    /// Entries after the list that return their own value: `(value, label)`.
    pub actions: &'a [(&'a str, &'a str)],
    /// Typing filters the list (the Font box).
    pub search: bool,
    /// The list is as wide as the field, or at least this wide.
    pub list_width: f32,
    /// Spoken name and hover hint of the field (already translated).
    pub hint: &'a str,
    pub enabled: bool,
    /// Moves the keyboard focus into the field this frame (a key tip or a shortcut).
    pub focus: bool,
    /// Draws an entry itself instead of as plain text.
    pub preview: Option<Preview<'a>>,
}

impl<'a> Combo<'a> {
    /// A combo with no recent entries, actions or preview.
    pub fn new(id: &'a str, width: f32, current: &'a str, items: &'a [String]) -> Self {
        Combo {
            id,
            width,
            current,
            items,
            recent: &[],
            recent_heading: "",
            all_heading: "",
            actions: &[],
            search: false,
            list_width: 0.0,
            hint: "",
            enabled: true,
            focus: false,
            preview: None,
        }
    }
}

#[derive(Clone, Default)]
struct State {
    open: bool,
    /// What was typed; `None` shows the current value.
    draft: Option<String>,
    typed: bool,
    highlight: Option<usize>,
    moved: bool,
    reveal: bool,
}

/// The indices of `items` matching `query`, ignoring case: exact matches, then names starting
/// with it, then names containing it, each group in list order. A blank query matches all.
pub fn matches(query: &str, items: &[String]) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return (0..items.len()).collect();
    }
    let (mut exact, mut prefix, mut inner) = (Vec::new(), Vec::new(), Vec::new());
    for (i, item) in items.iter().enumerate() {
        let name = item.to_lowercase();
        if name == q {
            exact.push(i);
        } else if name.starts_with(&q) {
            prefix.push(i);
        } else if name.contains(&q) {
            inner.push(i);
        }
    }
    exact.extend(prefix);
    exact.extend(inner);
    exact
}

/// Every selectable entry in the order the list shows them: recents, then the matches, then the
/// actions. Returns `(label, value)`.
fn entries(c: &Combo<'_>, st: &State, query: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let filtering = c.search && st.typed;
    if !filtering {
        out.extend(c.recent.iter().map(|r| (r.clone(), r.clone())));
    }
    let idx = if filtering { matches(query, c.items) } else { (0..c.items.len()).collect() };
    out.extend(idx.into_iter().filter_map(|i| c.items.get(i)).map(|s| (s.clone(), s.clone())));
    out.extend(c.actions.iter().map(|(v, l)| (l.to_string(), v.to_string())));
    out
}

fn select_all(ctx: &egui::Context, id: Id, text: &str) {
    if let Some(mut state) = TextEdit::load_state(ctx, id) {
        let all = egui::text::CCursorRange::two(
            egui::text::CCursor::new(0),
            egui::text::CCursor::new(text.chars().count()),
        );
        state.cursor.set_char_range(Some(all));
        state.store(ctx, id);
    }
}

/// Draws the combo. Returns the entry chosen or the text applied this frame.
pub fn combo(ui: &mut Ui, c: Combo<'_>) -> Option<String> {
    show(ui, c).0
}

/// [`combo`], with the response of the whole field (for a key tip or a tooltip) too.
pub fn show(ui: &mut Ui, c: Combo<'_>) -> (Option<String>, Response) {
    let id = ui.make_persistent_id(("ndl.office.combo", c.id));
    let te_id = id.with("edit");
    let mut st: State = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    let mut picked: Option<String> = None;

    let (frame, _) = ui.allocate_exact_size(vec2(c.width, HEIGHT), Sense::hover());
    let arrow_rect = Rect::from_min_max(pos2(frame.right() - ARROW, frame.top()), frame.right_bottom());
    let text_rect = Rect::from_min_max(frame.min, pos2(arrow_rect.left(), frame.bottom()));
    let bg = ui.painter().add(Shape::Noop);
    let whole = ui.interact(frame, id.with("whole"), Sense::hover());
    if c.focus && c.enabled {
        ui.memory_mut(|m| m.request_focus(te_id));
    }

    let mut text = st.draft.clone().unwrap_or_else(|| c.current.to_string());
    let had_focus = ui.memory(|m| m.has_focus(te_id));
    // Up and Down belong to the list while it is open: take them before the field moves its caret.
    let mut step = 0i32;
    if st.open && had_focus && ui.is_enabled() {
        ui.input_mut(|i| {
            if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                step += 1;
            }
            if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                step -= 1;
            }
        });
    }

    let mut field_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(text_rect.shrink2(vec2(9.0, 0.0)))
            .layout(Layout::left_to_right(Align::Center)),
    );
    field_ui.add_enabled_ui(c.enabled, |ui| {
        let edit = TextEdit::singleline(&mut text)
            .id(te_id)
            .font(FontId::proportional(13.0))
            .frame(egui::Frame::NONE)
            .align(Align2::LEFT_CENTER)
            .desired_width(text_rect.width() - 14.0);
        let out = edit.show(ui);
        let resp = out.response;
        if !c.hint.is_empty() {
            let hint = c.hint.to_string();
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, hint.clone()));
        }
        // Everything below reads the field through `resp` after this closure.
        let flags = (resp.gained_focus(), resp.lost_focus(), resp.changed(), resp.has_focus());
        ui.data_mut(|d| d.insert_temp(id.with("resp"), flags));
    });
    let (gained, lost, changed, focused) =
        ui.data(|d| d.get_temp::<(bool, bool, bool, bool)>(id.with("resp"))).unwrap_or_default();
    let arrow = ui.interact(arrow_rect, id.with("arrow"), Sense::click());
    if !c.hint.is_empty() {
        arrow.clone().on_hover_text(c.hint);
    }

    let was_open = st.open;
    if arrow.clicked() && c.enabled {
        if was_open {
            st.open = false;
        } else {
            st.open = true;
            st.typed = false;
            st.moved = false;
            st.reveal = true;
            ui.memory_mut(|m| m.request_focus(te_id));
            select_all(ui.ctx(), te_id, &text);
        }
    } else if changed {
        st.draft = Some(text.clone());
        st.typed = true;
        st.moved = false;
        st.highlight = None;
        st.reveal = true;
        st.open = c.search;
    } else if gained && !was_open {
        select_all(ui.ctx(), te_id, &text);
    }

    // The list, with the highlight kept on a valid row.
    let list = entries(&c, &st, &text);
    let current_row = list.iter().position(|(_, v)| v == c.current);
    if st.open {
        if !st.moved {
            st.highlight = if st.typed { (!list.is_empty()).then_some(0) } else { current_row };
        }
        if step != 0 && !list.is_empty() {
            st.moved = true;
            st.reveal = true;
            let last = list.len() - 1;
            st.highlight = Some(match (st.highlight, step > 0) {
                (Some(h), true) => (h + 1).min(last),
                (Some(h), false) => h.saturating_sub(1),
                (None, true) => 0,
                (None, false) => last,
            });
        }
    }

    // Enter applies the highlighted entry when the person typed or moved, else the text as it is.
    if lost && ui.input(|i| i.key_pressed(Key::Enter)) && c.enabled {
        let by_list = (st.typed || st.moved) && st.open;
        let hl = st.highlight.and_then(|h| list.get(h));
        picked = Some(match (by_list, hl) {
            (true, Some((_, v))) => v.clone(),
            _ => text.trim().to_string(),
        })
        .filter(|s| !s.is_empty());
        st = State::default();
    } else if focused && ui.input(|i| i.key_pressed(Key::Escape)) {
        st = State::default();
    }

    // Painted last so hover and focus are known; sits under the field and the chevron.
    let hovered = ui.rect_contains_pointer(frame) && c.enabled;
    let v = ui.visuals();
    let fill = if !c.enabled {
        v.widgets.noninteractive.weak_bg_fill
    } else if focused || st.open {
        v.extreme_bg_color
    } else if hovered {
        v.widgets.hovered.weak_bg_fill
    } else {
        v.widgets.inactive.weak_bg_fill
    };
    let ring = if focused || st.open { v.selection.stroke } else { Stroke::NONE };
    let ink = if c.enabled { v.widgets.inactive.fg_stroke.color } else { v.widgets.noninteractive.fg_stroke.color.gamma_multiply(0.5) };
    ui.painter().set(
        bg,
        egui::epaint::RectShape::new(frame, CornerRadius::same(RADIUS), fill, ring, egui::StrokeKind::Inside),
    );
    chevron(ui, arrow_rect, st.open, ink);

    if st.open {
        let width = frame.width().max(c.list_width);
        let pos = frame.left_bottom() + vec2(0.0, 3.0);
        let mut clicked: Option<String> = None;
        let area = egui::Area::new(id.with("list"))
            .order(Order::Foreground)
            .fixed_pos(pos)
            .constrain(true)
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style()).corner_radius(CornerRadius::same(RADIUS)).inner_margin(4.0).show(ui, |ui| {
                    ui.set_width(width - 8.0);
                    egui::ScrollArea::vertical().max_height(MAX_LIST).auto_shrink([false, true]).show(ui, |ui| {
                        draw_rows(ui, &c, &list, &mut st, current_row, &mut clicked);
                    });
                });
            });
        let popup_rect = area.response.rect;
        picked = picked.or(clicked);
        if picked.is_some() {
            st = State::default();
        } else if ui.input(|i| i.pointer.any_pressed()) {
            let at = ui.input(|i| i.pointer.interact_pos());
            if at.is_some_and(|p| !popup_rect.contains(p) && !frame.contains(p)) {
                st = State::default();
            }
        }
    } else if !focused && !st.typed {
        st.draft = None;
    }
    if picked.is_none() && !focused && !st.open {
        st.draft = None;
        st.typed = false;
    }

    ui.data_mut(|d| d.insert_temp(id, st));
    (picked, whole)
}

fn draw_rows(
    ui: &mut Ui,
    c: &Combo<'_>,
    list: &[(String, String)],
    st: &mut State,
    current_row: Option<usize>,
    clicked: &mut Option<String>,
) {
    let recent = if c.search && st.typed { 0 } else { c.recent.len() };
    let actions_from = list.len().saturating_sub(c.actions.len());
    let heading = |ui: &mut Ui, text: &str| {
        if !text.is_empty() {
            ui.add_space(2.0);
            ui.label(egui::RichText::new(text).small().weak());
        }
    };
    for (i, (label, value)) in list.iter().enumerate() {
        if i == 0 && recent > 0 {
            heading(ui, c.recent_heading);
        }
        if i == recent && recent > 0 {
            heading(ui, c.all_heading);
        }
        if i == actions_from && !c.actions.is_empty() {
            ui.separator();
        }
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
        let v = ui.visuals().clone();
        let is_current = Some(i) == current_row;
        let is_highlight = st.highlight == Some(i);
        if is_highlight || resp.hovered() {
            ui.painter().rect_filled(rect, CornerRadius::same(6), v.widgets.hovered.weak_bg_fill);
        } else if is_current {
            ui.painter().rect_filled(rect, CornerRadius::same(6), v.selection.bg_fill.gamma_multiply(0.5));
        }
        let drawn = match (&c.preview, i >= actions_from && !c.actions.is_empty()) {
            (Some(preview), false) => {
                let mut row = ui.new_child(
                    UiBuilder::new().max_rect(rect.shrink2(vec2(8.0, 0.0))).layout(Layout::left_to_right(Align::Center)).sense(Sense::hover()),
                );
                preview(&mut row, label);
                true
            }
            _ => false,
        };
        if !drawn {
            let color = if is_current { v.selection.stroke.color } else { v.widgets.inactive.fg_stroke.color };
            ui.painter().text(pos2(rect.left() + 10.0, rect.center().y), Align2::LEFT_CENTER, label, FontId::proportional(13.0), color);
        }
        if st.reveal && is_highlight {
            ui.scroll_to_rect(rect, None);
        }
        if resp.clicked() {
            *clicked = Some(value.clone());
        }
    }
    st.reveal = false;
}

fn chevron(ui: &Ui, area: Rect, open: bool, ink: Color32) {
    let c = area.center();
    let (dy, w) = (if open { 2.0 } else { -2.0 }, 4.0);
    let pts = vec![pos2(c.x - w, c.y + dy), pos2(c.x, c.y - dy), pos2(c.x + w, c.y + dy)];
    ui.painter().add(Shape::line(pts, Stroke::new(1.75, ink)));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn matches_order_exact_then_prefix_then_inner() {
        let list = items(&["Times New Roman", "Arial", "Arial Narrow", "Material", "Aria"]);
        assert_eq!(matches("arial", &list), vec![1, 2]);
        assert_eq!(matches("ari", &list), vec![1, 2, 4]);
        assert_eq!(matches("ria", &list), vec![1, 2, 3, 4]);
        assert_eq!(matches("  ", &list), vec![0, 1, 2, 3, 4]);
        assert!(matches("zzz", &list).is_empty());
    }

    #[test]
    fn typed_text_filters_only_when_searching() {
        let list = items(&["8", "9", "10"]);
        let mut c = Combo::new("size", 60.0, "9", &list);
        let st = State { typed: true, ..State::default() };
        assert_eq!(entries(&c, &st, "1").len(), 3);
        c.search = true;
        assert_eq!(entries(&c, &st, "1").len(), 1);
    }

    #[test]
    fn recents_come_first_and_vanish_while_typing() {
        let list = items(&["Arial", "Calibri"]);
        let recent = items(&["Calibri"]);
        let mut c = Combo::new("font", 150.0, "Arial", &list);
        c.recent = &recent;
        c.search = true;
        assert_eq!(entries(&c, &State::default(), "")[0].0, "Calibri");
        let typing = State { typed: true, ..State::default() };
        assert_eq!(entries(&c, &typing, "cal").len(), 1);
    }
}
