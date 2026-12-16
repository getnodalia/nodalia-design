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
pub const HEIGHT: f32 = 24.0;
/// Width of the chevron's area.
const ARROW: f32 = 22.0;
/// Height of one row of the list.
const ROW: f32 = 24.0;
/// Most the list shows before it scrolls.
const MAX_LIST: f32 = 440.0;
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
    /// Name a screen reader gives the arrow button (for example "Font options"); empty: derived from `hint`.
    pub arrow_label: &'a str,
    pub enabled: bool,
    /// Called each frame with the entry the pointer is over (a live preview of a font).
    pub on_hover: Option<&'a dyn Fn(&str)>,
    /// A note shown with a warning mark inside the field (a font that is not installed).
    pub warning: Option<&'a str>,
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
            arrow_label: "",
            enabled: true,
            on_hover: None,
            warning: None,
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

/// One selectable entry of the list, by position in the app's slices (nothing is copied: a font
/// list holds thousands of families).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Entry {
    Recent(usize),
    Item(usize),
    Action(usize),
}

impl Entry {
    fn label<'a>(self, c: &'a Combo<'_>) -> &'a str {
        match self {
            Entry::Recent(i) => c.recent.get(i).map_or("", String::as_str),
            Entry::Item(i) => c.items.get(i).map_or("", String::as_str),
            Entry::Action(i) => c.actions.get(i).map_or("", |a| a.1),
        }
    }

    fn value<'a>(self, c: &'a Combo<'_>) -> &'a str {
        match self {
            Entry::Action(i) => c.actions.get(i).map_or("", |a| a.0),
            other => other.label(c),
        }
    }
}

/// Every selectable entry in the order the list shows them: recents, then the matches, then the
/// actions.
fn entries(c: &Combo<'_>, st: &State, query: &str) -> Vec<Entry> {
    let mut out = Vec::new();
    let filtering = c.search && st.typed && !query.trim().is_empty();
    if !filtering {
        out.extend((0..c.recent.len()).map(Entry::Recent));
    }
    if filtering {
        out.extend(matches(query, c.items).into_iter().map(Entry::Item));
    } else {
        // The current family is marked under Recently Used only: under All as well it would look like two were chosen.
        out.extend(
            (0..c.items.len())
                .filter(|i| {
                    c.items
                        .get(*i)
                        .is_none_or(|it| !(it == c.current && c.recent.contains(it)))
                })
                .map(Entry::Item),
        );
    }
    if !filtering {
        out.extend((0..c.actions.len()).map(Entry::Action));
    }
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
    if !st.open {
        egui::Popup::close_id(ui.ctx(), id.with("list"));
    }
    let mut picked: Option<String> = None;

    let (frame, _) = ui.allocate_exact_size(vec2(c.width, HEIGHT), Sense::hover());
    let arrow_rect = Rect::from_min_max(
        pos2(frame.right() - ARROW, frame.top()),
        frame.right_bottom(),
    );
    let text_rect = Rect::from_min_max(frame.min, pos2(arrow_rect.left(), frame.bottom()));
    let bg = ui.painter().add(Shape::Noop);
    let whole = ui.interact(frame, id.with("whole"), Sense::hover());
    // The padding around the text focuses the field too; the field itself is added on top of this.
    let pad = ui.interact(text_rect, id.with("pad"), Sense::click());
    if (c.focus || pad.clicked()) && c.enabled {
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
            .desired_width(text_rect.width() - if c.warning.is_some() { 30.0 } else { 14.0 });
        let out = edit.show(ui);
        let resp = out.response;
        if !c.hint.is_empty() {
            let hint = c.hint.to_string();
            resp.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::TextInput, true, hint.clone())
            });
            if !st.open {
                let r: egui::Response = (*resp).clone();
                r.on_hover_text(c.hint);
            }
        }
        // Everything below reads the field through `resp` after this closure.
        let flags = (
            resp.gained_focus(),
            resp.lost_focus(),
            resp.changed(),
            resp.has_focus(),
        );
        ui.data_mut(|d| d.insert_temp(id.with("resp"), flags));
    });
    let (gained, lost, changed, focused) = ui
        .data(|d| d.get_temp::<(bool, bool, bool, bool)>(id.with("resp")))
        .unwrap_or_default();
    let arrow = ui.interact(arrow_rect, id.with("arrow"), Sense::click());
    {
        let name = if c.arrow_label.is_empty() {
            c.hint.to_string()
        } else {
            c.arrow_label.to_string()
        };
        if !name.is_empty() {
            let enabled = c.enabled;
            arrow.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, enabled, name.clone())
            });
        }
    }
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
    let current_row = list
        .iter()
        .position(|e| !matches!(e, Entry::Action(_)) && e.value(&c) == c.current);
    if st.open {
        if !st.moved {
            st.highlight = if st.typed {
                (!list.is_empty()).then_some(0)
            } else {
                current_row
            };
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
        let by_list = (st.moved || (st.typed && !text.trim().is_empty())) && st.open;
        let hl = st.highlight.and_then(|h| list.get(h));
        picked = Some(match (by_list, hl) {
            (true, Some(e)) => e.value(&c).to_string(),
            _ => text.trim().to_string(),
        })
        .filter(|s| !s.is_empty() || st.typed);
        st = State::default();
    } else if (focused || lost) && ui.input(|i| i.key_pressed(Key::Escape)) {
        st = State::default();
    }

    // Painted last so hover and focus are known; sits under the field and the chevron.
    let hovered = ui.rect_contains_pointer(frame) && c.enabled;
    let v = ui.visuals();
    let fill = if c.enabled && (focused || st.open) {
        v.text_edit_bg_color()
    } else if hovered {
        v.widgets.hovered.weak_bg_fill
    } else {
        // (A disabled box keeps this fill: only its text and chevron fade.)
        // A shade off the theme's field fill, away from the surface's lightness: the fill alone sets the box
        // apart from its surface, so it has to be a clear step from it.
        v.text_edit_bg_color().lerp_to_gamma(
            if v.dark_mode {
                Color32::WHITE
            } else {
                Color32::BLACK
            },
            0.06,
        )
    };
    let ring = if focused || st.open {
        v.selection.stroke
    } else {
        Stroke::NONE
    };
    let ink = if c.enabled {
        v.widgets.inactive.fg_stroke.color
    } else {
        v.widgets.noninteractive.fg_stroke.color.gamma_multiply(0.5)
    };
    ui.painter().set(
        bg,
        egui::epaint::RectShape::new(
            frame,
            CornerRadius::same(RADIUS),
            fill,
            ring,
            egui::StrokeKind::Inside,
        ),
    );
    chevron(ui, arrow_rect, st.open, ink);
    if let Some(note) = c.warning {
        ui.ctx()
            .accesskit_node_builder(te_id, |n| n.set_description(note));
        let mark = Rect::from_center_size(
            pos2(arrow_rect.left() - 9.0, frame.center().y),
            vec2(14.0, 14.0),
        );
        let warn = ui.visuals().warn_fg_color;
        let tri = vec![
            pos2(mark.center().x, mark.top() + 1.0),
            pos2(mark.right() - 1.0, mark.bottom() - 1.0),
            pos2(mark.left() + 1.0, mark.bottom() - 1.0),
        ];
        ui.painter()
            .add(Shape::closed_line(tri, Stroke::new(1.5, warn)));
        ui.painter().line_segment(
            [
                pos2(mark.center().x, mark.top() + 5.0),
                pos2(mark.center().x, mark.bottom() - 5.0),
            ],
            Stroke::new(1.5, warn),
        );
        ui.painter()
            .circle_filled(pos2(mark.center().x, mark.bottom() - 3.0), 0.9, warn);
        let hit = ui.interact(mark, id.with("warn"), Sense::hover());
        hit.on_hover_text(note);
    }

    if st.open {
        let width = frame.width().max(c.list_width);
        let pos = frame.left_bottom() + vec2(0.0, 3.0);
        let mut clicked: Option<String> = None;
        let area = egui::Area::new(id.with("list"))
            .order(Order::Foreground)
            .fixed_pos(pos)
            .constrain(true)
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style())
                    .corner_radius(CornerRadius::same(RADIUS))
                    .inner_margin(4.0)
                    .show(ui, |ui| {
                        ui.set_width(width - 8.0);
                        draw_rows(ui, &c, &list, &mut st, current_row, &mut clicked);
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

    // Mirror the list into egui's popup state so the rest of the UI (and tests) see it open.
    // Closing lags one frame (it happens at the start of the next call), so a click that picks a row
    // is still seen as "over a popup" by whatever sits under the list in the same frame.
    if st.open {
        egui::Popup::open_id(ui.ctx(), id.with("list"));
    }
    ui.data_mut(|d| d.insert_temp(id, st));
    (picked, whole)
}

/// A line of the list: a heading, a rule, or an entry (by position in the entry list).
#[derive(Clone, Copy)]
enum Line {
    Heading(bool),
    Rule,
    Entry(usize),
}

fn lines(c: &Combo<'_>, list: &[Entry]) -> Vec<Line> {
    let mut out = Vec::with_capacity(list.len() + 4);
    let mut was = None;
    for (i, e) in list.iter().enumerate() {
        let kind = std::mem::discriminant(e);
        if was != Some(kind) {
            match e {
                Entry::Recent(_) if !c.recent_heading.is_empty() => out.push(Line::Heading(true)),
                Entry::Item(_)
                    if !c.recent.is_empty() && !c.all_heading.is_empty() && was.is_some() =>
                {
                    out.push(Line::Heading(false))
                }
                Entry::Action(_) if was.is_some() => out.push(Line::Rule),
                _ => {}
            }
            was = Some(kind);
        }
        out.push(Line::Entry(i));
    }
    out
}

/// The list's rows, only those in view built (a font list is thousands of rows long).
fn draw_rows(
    ui: &mut Ui,
    c: &Combo<'_>,
    list: &[Entry],
    st: &mut State,
    current_row: Option<usize>,
    clicked: &mut Option<String>,
) {
    let rows = lines(c, list);
    ui.spacing_mut().item_spacing.y = 0.0;
    // The height is known from the row count, so the list is the right size on the frame its
    // content changes (a shrinking, then regrowing viewport would otherwise draw too few rows).
    let height = (rows.len() as f32 * ROW).min(MAX_LIST);
    let mut area = egui::ScrollArea::vertical()
        .max_height(height)
        .min_scrolled_height(height)
        .auto_shrink([false, false]);
    if st.reveal {
        let target = st.highlight.and_then(|h| {
            rows.iter()
                .position(|l| matches!(l, Line::Entry(i) if *i == h))
        });
        if let Some(t) = target {
            area = area.vertical_scroll_offset((t as f32 * ROW - MAX_LIST / 2.0).max(0.0));
        }
        st.reveal = false;
    }
    area.show_rows(ui, ROW, rows.len(), |ui, range| {
        for line in rows.get(range).unwrap_or(&[]) {
            let (rect, resp) =
                ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
            let v = ui.visuals().clone();
            if let Line::Entry(i) = *line {
                if let Some(entry) = list
                    .get(i)
                    .copied()
                    .filter(|e| c.preview.is_none() || matches!(e, Entry::Action(_)))
                {
                    let name = entry.label(c).to_string();
                    resp.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Button, true, name.clone())
                    });
                }
            }
            match *line {
                Line::Heading(recent) => {
                    let text = if recent {
                        c.recent_heading
                    } else {
                        c.all_heading
                    };
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, text));
                    ui.painter().text(
                        pos2(rect.left() + 10.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        text,
                        FontId::proportional(11.0),
                        v.weak_text_color(),
                    );
                }
                Line::Rule => {
                    let y = rect.center().y;
                    ui.painter().hline(
                        rect.x_range(),
                        y,
                        Stroke::new(1.0, v.widgets.noninteractive.bg_fill),
                    );
                }
                Line::Entry(i) => {
                    let Some(entry) = list.get(i).copied() else {
                        continue;
                    };
                    let is_current = Some(i) == current_row;
                    let over = resp.hovered() || ui.rect_contains_pointer(rect);
                    if st.highlight == Some(i) || over {
                        ui.painter().rect_filled(
                            rect,
                            CornerRadius::same(6),
                            v.widgets.hovered.weak_bg_fill,
                        );
                    } else if is_current {
                        ui.painter().rect_filled(
                            rect,
                            CornerRadius::same(6),
                            v.selection.bg_fill.gamma_multiply(0.5),
                        );
                    }
                    let label = entry.label(c);
                    match (&c.preview, entry) {
                        (Some(preview), Entry::Recent(_) | Entry::Item(_)) => {
                            let mut row = ui.new_child(
                                UiBuilder::new()
                                    .max_rect(rect.shrink2(vec2(8.0, 0.0)))
                                    .layout(Layout::left_to_right(Align::Center)),
                            );
                            let r = preview(&mut row, label);
                            if r.clicked() {
                                *clicked = Some(entry.value(c).to_string());
                            }
                        }
                        _ => {
                            let color = if is_current {
                                v.selection.stroke.color
                            } else {
                                v.widgets.inactive.fg_stroke.color
                            };
                            ui.painter().text(
                                pos2(rect.left() + 10.0, rect.center().y),
                                Align2::LEFT_CENTER,
                                label,
                                FontId::proportional(13.0),
                                color,
                            );
                        }
                    }
                    if over && !matches!(entry, Entry::Action(_)) {
                        if let Some(f) = c.on_hover {
                            f(entry.label(c));
                        }
                    }
                    if resp.clicked() {
                        *clicked = Some(entry.value(c).to_string());
                    }
                }
            }
        }
    });
}

fn chevron(ui: &Ui, area: Rect, open: bool, ink: Color32) {
    let c = area.center();
    let (dy, w) = (if open { 2.0 } else { -2.0 }, 4.0);
    let pts = vec![
        pos2(c.x - w, c.y + dy),
        pos2(c.x, c.y - dy),
        pos2(c.x + w, c.y + dy),
    ];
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
        let list = items(&[
            "Times New Roman",
            "Arial",
            "Arial Narrow",
            "Material",
            "Aria",
        ]);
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
        let st = State {
            typed: true,
            ..State::default()
        };
        assert_eq!(entries(&c, &st, "1").len(), 3);
        c.search = true;
        assert_eq!(entries(&c, &st, "1"), vec![Entry::Item(2)]);
    }

    #[test]
    fn recents_come_first_and_vanish_while_typing() {
        let list = items(&["Arial", "Calibri"]);
        let recent = items(&["Calibri"]);
        let actions = [("add", "Add Font…")];
        let mut c = Combo::new("font", 150.0, "Arial", &list);
        c.recent = &recent;
        c.actions = &actions;
        c.search = true;
        let all = entries(&c, &State::default(), "");
        assert_eq!(
            all,
            vec![
                Entry::Recent(0),
                Entry::Item(0),
                Entry::Item(1),
                Entry::Action(0)
            ]
        );
        assert_eq!(all[0].value(&c), "Calibri");
        assert_eq!(all[3].value(&c), "add");
        let typing = State {
            typed: true,
            ..State::default()
        };
        assert_eq!(entries(&c, &typing, "cal"), vec![Entry::Item(1)]);
    }

    #[test]
    fn headings_and_rules_split_the_sections() {
        let list = items(&["Arial"]);
        let recent = items(&["Calibri"]);
        let actions = [("add", "Add Font…")];
        let mut c = Combo::new("font", 150.0, "Arial", &list);
        c.recent = &recent;
        c.recent_heading = "Recent";
        c.all_heading = "All";
        c.actions = &actions;
        let l = lines(&c, &entries(&c, &State::default(), ""));
        assert_eq!(l.len(), 3 + 1 + 1 + 1);
        assert!(matches!(l[0], Line::Heading(true)));
        assert!(matches!(l[2], Line::Heading(false)));
        assert!(matches!(l[4], Line::Rule));
    }
}
