// SPDX-License-Identifier: MIT
//! The choice in an egui app: the window's icon, showing it at start and the Preferences control.

use std::path::PathBuf;
use std::sync::Arc;

use egui::{
    mutex::Mutex, vec2, Align, Color32, CornerRadius, FontId, IconData, Id, Layout, Rect, Role,
    Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, ViewportCommand, WidgetInfo,
};

use crate::{preference, show_in_system, texts, AppIcon, Style};

/// The drawing's side in the Preferences control, in points.
const TILE: f32 = 72.0;
/// One option's width; the name goes under the drawing.
const OPTION: f32 = 104.0;
/// The drawing's own corners: 112 on a 512 tile.
const ROUNDING: f32 = TILE * 112.0 / 512.0;

/// The person's choice of icon. The app's `main` leaves it in the context and Preferences, which may
/// be in another crate, draws it with [`preferences`]:
///
/// ```ignore
/// let icon = Chooser::load(&nodalia_app_icon::apps::LIENZO, settings_folder());
/// let window = egui::ViewportBuilder::default().with_icon(icon.window_icon());
/// // when the window is open, in the closure eframe calls to make the app
/// let _ = icon.install(&cc.egui_ctx);
/// // in Preferences
/// nodalia_app_icon::preferences(ui, language);
/// ```
#[derive(Debug)]
pub struct Chooser {
    icon: &'static AppIcon,
    dir: Option<PathBuf>,
    style: Style,
    failed: bool,
}

impl Chooser {
    /// Reads the choice from the app's settings folder. With no folder it lasts until the app closes.
    pub fn load(icon: &'static AppIcon, dir: Option<PathBuf>) -> Self {
        let style = preference::style(dir.as_deref());
        Self {
            icon,
            dir,
            style,
            failed: false,
        }
    }

    pub fn style(&self) -> Style {
        self.style
    }

    /// The icon to open the window with. On macOS it is empty, which keeps the bundle's: a window
    /// has none there, and [`Self::start`] sets the Dock's.
    pub fn window_icon(&self) -> IconData {
        if cfg!(target_os = "macos") {
            return IconData::default();
        }
        window_icon(self.icon, self.style)
    }

    /// The drawing `side` pixels wide, on every system: what a start banner shows.
    pub fn picture(&self, side: usize) -> IconData {
        drawing(self.icon, self.style, side)
    }

    /// Shows the choice in the dock, the taskbar and the app menu. Call it once, on the first
    /// frame. A failure here is not shown to the person, who asked for nothing; it is returned for
    /// the log.
    ///
    /// # Errors
    /// See [`show_in_system`].
    pub fn start(&self) -> std::io::Result<()> {
        show_in_system(self.icon, self.style)
    }

    /// [`Self::start`]s the choice and leaves it in `ctx` for [`preferences`].
    ///
    /// # Errors
    /// Those of [`Self::start`]; the choice is installed all the same.
    pub fn install(self, ctx: &egui::Context) -> std::io::Result<()> {
        let started = self.start();
        ctx.data_mut(|data| data.insert_temp(Id::NULL, Installed(Arc::new(Mutex::new(self)))));
        started
    }

    /// Saves and shows another style.
    pub fn choose(&mut self, ctx: &egui::Context, style: Style) {
        self.style = style;
        // eframe sets a window's icon this way on Linux; Windows would only change the small one,
        // so `show_in_system` does both there.
        if cfg!(not(any(target_os = "macos", windows))) {
            let icon = Arc::new(window_icon(self.icon, style));
            ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, ViewportCommand::Icon(Some(icon)));
        }
        let saved = self
            .dir
            .as_deref()
            .map_or(Ok(()), |dir| preference::set_style(dir, style));
        let shown = show_in_system(self.icon, style);
        self.failed = saved.is_err() || shown.is_err();
    }

    /// The Preferences control: the three drawings side by side with their names, in the app's own
    /// colours. Returns whether the choice changed; it is already saved and shown.
    pub fn ui(&mut self, ui: &mut Ui, language: &str) -> bool {
        let words = texts(language);
        let mut chosen = None;
        // From the top, or a grid centres its cell on the row's last height and the drawings move.
        ui.with_layout(Layout::top_down(Align::Min), |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                for style in Style::ALL {
                    if self.option(ui, style, words.style(style)) {
                        chosen = Some(style);
                    }
                }
            });
        });
        if self.failed {
            ui.colored_label(ui.visuals().error_fg_color, words.failed);
        } else if cfg!(any(target_os = "macos", windows)) && self.style != Style::default() {
            ui.weak(words.closed);
        }
        match chosen {
            Some(style) if style != self.style || self.failed => {
                self.choose(ui.ctx(), style);
                true
            }
            _ => false,
        }
    }

    fn option(&self, ui: &mut Ui, style: Style, name: &str) -> bool {
        let selected = style == self.style;
        let visuals = ui.visuals().clone();
        let text = if selected {
            visuals.strong_text_color()
        } else {
            visuals.text_color()
        };
        let font = FontId::proportional(13.0);
        let name_galley = ui.painter().layout(name.to_owned(), font, text, OPTION);
        let height = 8.0 + TILE + 10.0 + name_galley.size().y + 6.0;
        let (rect, response) = ui.allocate_exact_size(vec2(OPTION, height), Sense::CLICK);
        response.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, selected, name));
        if !ui.is_rect_visible(rect) {
            return response.clicked();
        }
        let painter = ui.painter();
        if response.hovered() || response.has_focus() {
            let radius = CornerRadius::same(12);
            painter.rect_filled(rect, radius, visuals.widgets.hovered.weak_bg_fill);
            if response.has_focus() {
                painter.rect_stroke(rect, radius, visuals.selection.stroke, StrokeKind::Inside);
            }
        }
        let top = egui::pos2(rect.center().x - TILE / 2.0, rect.top() + 8.0);
        let tile = Rect::from_min_size(top, vec2(TILE, TILE));
        if let Some(texture) = texture(ui.ctx(), self.icon, style, TILE) {
            let whole = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            painter.image(texture.id(), tile, whole, Color32::WHITE);
        }
        if selected {
            let ring = Stroke::new(2.5, ring_color(&visuals));
            let radius = CornerRadius::from(ROUNDING + 4.0);
            painter.rect_stroke(tile.expand(4.0), radius, ring, StrokeKind::Middle);
        }
        let at = egui::pos2(
            rect.center().x - name_galley.size().x / 2.0,
            tile.bottom() + 10.0,
        );
        painter.galley(at, name_galley, text);
        response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
    }
}

/// The app's selection colour, for the ring around the chosen drawing. Some themes mark a selection
/// with a fill a shade off the background and the accent in its stroke: whichever shows is used.
fn ring_color(visuals: &egui::Visuals) -> Color32 {
    let light = |color: Color32| egui::Rgba::from(visuals.panel_fill.blend(color)).intensity();
    let behind = light(Color32::TRANSPARENT);
    let contrast = |color: Color32| {
        let on_top = light(color);
        (on_top.max(behind) + 0.05) / (on_top.min(behind) + 0.05)
    };
    let (fill, stroke) = (visuals.selection.bg_fill, visuals.selection.stroke.color);
    if contrast(fill) >= 3.0 || contrast(fill) >= contrast(stroke) {
        fill
    } else {
        stroke
    }
}

/// The choice [`Chooser::install`] left in the context.
#[derive(Clone)]
struct Installed(Arc<Mutex<Chooser>>);

fn chooser(ctx: &egui::Context) -> Option<Installed> {
    ctx.data(|data| data.get_temp(Id::NULL))
}

/// Whether this app lets the person choose: its web version does not, and Preferences leaves out the
/// whole row there.
pub fn installed(ctx: &egui::Context) -> bool {
    chooser(ctx).is_some()
}

/// [`Chooser::ui`] for the choice in the context. It draws nothing when there is none.
pub fn preferences(ui: &mut Ui, language: &str) -> bool {
    chooser(ui.ctx()).is_some_and(|installed| installed.0.lock().ui(ui, language))
}

fn window_icon(icon: &AppIcon, style: Style) -> IconData {
    // Big enough for a dock on a dense screen; X11 refuses properties much bigger than this.
    drawing(icon, style, 128)
}

fn drawing(icon: &AppIcon, style: Style, side: usize) -> IconData {
    icon.pixels(style, side)
        .map_or_else(IconData::default, |pixels| IconData {
            width: pixels.side as u32,
            height: pixels.side as u32,
            rgba: pixels.rgba,
        })
}

/// The drawing at `points`, sharp on this screen. It is made once per size and kept by egui, so
/// asking every frame is cheap. Also for the app's own Home and About.
pub fn texture(
    ctx: &egui::Context,
    icon: &AppIcon,
    style: Style,
    points: f32,
) -> Option<TextureHandle> {
    let side = (points * ctx.pixels_per_point()).round().clamp(16.0, 512.0) as usize;
    let id = Id::unique(("nodalia-app-icon", icon.id, style, side));
    if let Some(ready) = ctx.data(|data| data.get_temp::<TextureHandle>(id)) {
        return Some(ready);
    }
    let pixels = icon.pixels(style, side)?;
    let image = egui::ColorImage::from_rgba_unmultiplied([pixels.side; 2], &pixels.rgba);
    let made = ctx.load_texture("nodalia-app-icon", image, TextureOptions::LINEAR);
    ctx.data_mut(|data| data.insert_temp(id, made.clone()));
    Some(made)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::apps::PLUMA;

    /// The tests must not touch the menu of the person who runs them.
    fn no_desktop() {
        let nowhere = std::env::temp_dir().join("nodalia-app-icon-none");
        std::env::set_var("XDG_DATA_HOME", &nowhere);
        std::env::set_var("XDG_DATA_DIRS", &nowhere);
    }

    /// Draws Preferences once and returns where each option is, left to right.
    fn frame(
        ctx: &egui::Context,
        chooser: &mut Chooser,
        events: Vec<egui::Event>,
    ) -> (bool, Vec<Rect>) {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(600.0, 300.0))),
            events,
            ..Default::default()
        };
        let mut changed = false;
        let mut start = egui::Pos2::ZERO;
        let mut output = ctx.run_ui(input, |ui| {
            start = ui.cursor().min;
            changed = chooser.ui(ui, "es");
        });
        output.textures_delta.clear();
        let option = |i: u8| {
            let left = start + vec2(f32::from(i) * (OPTION + 8.0), 0.0);
            Rect::from_min_size(left, vec2(OPTION, TILE))
        };
        (changed, (0..3).map(option).collect())
    }

    fn click(at: egui::Pos2) -> Vec<Vec<egui::Event>> {
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        vec![
            vec![egui::Event::PointerMoved(at)],
            vec![button(true)],
            vec![button(false)],
        ]
    }

    /// Office and Engineering lay their Preferences out in a grid, with the title in one column.
    #[test]
    fn in_a_grid_the_rows_around_it_stay_clear() {
        let ctx = egui::Context::default();
        let mut chooser = Chooser::load(&PLUMA, None);
        let mut texts = Vec::new();
        for _ in 0..4 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(600.0, 400.0))),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                egui::Grid::new("preferences")
                    .num_columns(2)
                    .show(ui, |ui| {
                        ui.label("above");
                        ui.end_row();
                        ui.label("title");
                        chooser.ui(ui, "es");
                        ui.end_row();
                        ui.label("below");
                        ui.end_row();
                    });
            });
            output.textures_delta.clear();
            texts = output
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) => {
                        Some((text.galley.text().to_owned(), text.visual_bounding_rect()))
                    }
                    _ => None,
                })
                .collect();
        }
        let at = |name: &str| texts.iter().find(|(text, _)| text == name).unwrap().1;
        let name = at("La pieza");
        assert_eq!(at("La cara").top(), name.top());
        assert!(at("below").top() >= name.bottom(), "{texts:?}");
        let gap = name.top() - (8.0 + TILE + 10.0) - at("above").bottom();
        assert!((0.0..16.0).contains(&gap), "{gap} px over the drawings");
    }

    #[test]
    fn the_ring_shows_on_a_theme_with_a_pale_selection() {
        let mut visuals = egui::Visuals::light();
        let accent = Color32::from_rgb(40, 70, 130);
        (visuals.selection.bg_fill, visuals.selection.stroke.color) = (accent, Color32::WHITE);
        assert_eq!(ring_color(&visuals), accent);
        // Papel's.
        visuals.selection.bg_fill = Color32::from_rgb(232, 236, 244);
        visuals.selection.stroke.color = accent;
        assert_eq!(ring_color(&visuals), accent);
        let mut visuals = egui::Visuals::dark();
        (visuals.selection.bg_fill, visuals.selection.stroke.color) = (accent, Color32::WHITE);
        visuals.panel_fill = Color32::from_rgb(200, 200, 210);
        assert_eq!(ring_color(&visuals), accent);
    }

    #[test]
    fn a_banner_gets_the_chosen_drawing_at_its_size() {
        let mut chooser = Chooser::load(&PLUMA, None);
        let face = chooser.picture(256);
        assert_eq!((face.width, face.rgba.len()), (256, 256 * 256 * 4));
        chooser.style = Style::Piece;
        assert_ne!(chooser.picture(256).rgba, face.rgba);
    }

    #[test]
    fn picking_a_drawing_saves_it_and_picking_it_again_does_nothing() {
        no_desktop();
        let dir = std::env::temp_dir().join(format!("nodalia-app-icon-ui-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let ctx = egui::Context::default();
        let mut chooser = Chooser::load(&PLUMA, Some(dir.clone()));
        assert_eq!(chooser.style(), Style::Face);
        let options = frame(&ctx, &mut chooser, vec![]).1;

        for (at, expected, changes) in [
            (1, Style::Work, 1),
            (1, Style::Work, 0),
            (2, Style::Piece, 1),
        ] {
            let clicks = click(options[at].center()).into_iter();
            let changed = clicks
                .filter(|e| frame(&ctx, &mut chooser, e.clone()).0)
                .count();
            assert_eq!((chooser.style(), changed), (expected, changes));
            assert_eq!(Chooser::load(&PLUMA, Some(dir.clone())).style(), expected);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn preferences_draws_the_installed_choice_and_nothing_without_one() {
        no_desktop();
        let height = |ctx: &egui::Context| {
            let mut height = 0.0;
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                height = ui.scope(|ui| preferences(ui, "es")).response.rect.height();
            });
            output.textures_delta.clear();
            height
        };
        let ctx = egui::Context::default();
        assert!(!installed(&ctx));
        assert!(height(&ctx) < 1.0);
        Chooser::load(&PLUMA, None).install(&ctx).unwrap();
        assert!(installed(&ctx));
        assert!(height(&ctx) > TILE);
    }

    #[test]
    fn a_choice_that_cannot_be_saved_still_shows_and_says_so() {
        no_desktop();
        // A file where the settings folder should be.
        let file =
            std::env::temp_dir().join(format!("nodalia-app-icon-file-{}", std::process::id()));
        std::fs::write(&file, "").unwrap();
        let mut chooser = Chooser::load(&PLUMA, Some(file.clone()));
        chooser.choose(&egui::Context::default(), Style::Piece);
        assert_eq!(chooser.style(), Style::Piece);
        assert!(chooser.failed);
        let _ = std::fs::remove_file(file);
    }
}
