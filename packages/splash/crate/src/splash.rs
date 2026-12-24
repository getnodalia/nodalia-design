// SPDX-License-Identifier: MIT
use egui::epaint::text::{FontInsert, FontPriority, InsertFontFamily};
use egui::epaint::RectShape;
use egui::{
    pos2, vec2, Align2, Color32, ColorImage, CornerRadius, CursorIcon, FontData, FontFamily,
    FontId, Pos2, Rect, Role, Sense, TextureHandle, TextureOptions, Ui, ViewportCommand,
    WidgetInfo,
};

use std::time::{Duration, Instant};

use std::path::PathBuf;

use crate::home::Home;
use crate::texts::{texts, Texts};
use crate::{preference, Progress};

/// The picture's corners: the same 16 pt as an island in the suites.
pub const CARD_RADIUS: u8 = 16;
/// The space between the window's edge and the picture.
const GAP: f32 = 12.0;
/// The space around the column that holds the name.
const PAD: f32 = 40.0;
const ICON: f32 = 72.0;
const TITLE: f32 = 40.0;
const BAR_HEIGHT: f32 = 3.0;
/// The name is set in Sora SemiBold, the brand's display face, whatever fonts the app uses. Only its
/// Latin letters are bundled: every Nodalia app has a Latin name.
const TITLE_FAMILY: &str = "nodalia-splash-title";
const TITLE_FONT: &[u8] = include_bytes!("../fonts/Sora-SemiBold-latin.ttf");
/// How long the banner stays at least, so a fast start reads as a banner and not as a flicker.
pub const MIN_VISIBLE: Duration = Duration::from_millis(400);

/// The colours of the banner. Apps build them from the palette they already use
/// (`surface_window`, `surface_panel`, `text_primary`, `text_secondary`, `accent_default`,
/// `control_track`), so the banner follows light, dark and the app's accent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colors {
    pub window: Color32,
    pub card: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub track: Color32,
}

impl Colors {
    pub fn new(
        window: Color32,
        card: Color32,
        text: Color32,
        muted: Color32,
        accent: Color32,
        track: Color32,
    ) -> Self {
        Self {
            window,
            card,
            text,
            muted,
            accent,
            track,
        }
    }

    /// Neutral dark colours with the app's `accent`, for apps that have no palette to hand yet.
    pub fn dark(accent: [u8; 3]) -> Self {
        Self::new(
            Color32::from_rgb(0x14, 0x15, 0x17),
            Color32::from_rgb(0x1f, 0x20, 0x23),
            Color32::from_rgb(0xf2, 0xf2, 0xf3),
            Color32::from_rgb(0x9a, 0x9c, 0xa1),
            Color32::from_rgb(accent[0], accent[1], accent[2]),
            Color32::from_rgb(0x30, 0x32, 0x36),
        )
    }

    /// Neutral light colours with the app's `accent`.
    pub fn light(accent: [u8; 3]) -> Self {
        Self::new(
            Color32::from_rgb(0xe9, 0xea, 0xec),
            Color32::from_rgb(0xff, 0xff, 0xff),
            Color32::from_rgb(0x1a, 0x1b, 0x1e),
            Color32::from_rgb(0x6a, 0x6c, 0x72),
            Color32::from_rgb(accent[0], accent[1], accent[2]),
            Color32::from_rgb(0xdc, 0xde, 0xe1),
        )
    }
}

/// The loading banner: the app's portrait, its name and version, a progress line and what is
/// being prepared. Draw it with [`Splash::ui`] over the whole window each frame until the
/// preparation answers.
pub struct Splash {
    name: String,
    version: String,
    colors: Colors,
    icon: Option<TextureHandle>,
    icon_data: Option<(Vec<u8>, [usize; 2])>,
    backdrop: Option<TextureHandle>,
    backdrop_data: Option<(Vec<u8>, [usize; 2])>,
    credit: String,
    fallback_status: String,
    min_visible: Duration,
    painted: Option<Instant>,
    pub(crate) home: Option<Home>,
    pub(crate) texts: Texts,
    /// Undoes a zoom the app sets while it is built behind the banner.
    pub(crate) scale: f32,
}

/// What the person answers when the app kept failing to open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Answer {
    Normally,
    Defaults,
}

impl Splash {
    pub fn new(name: &str, version: &str, colors: Colors) -> Self {
        Self {
            name: name.to_owned(),
            version: version.to_owned(),
            colors,
            icon: None,
            icon_data: None,
            backdrop: None,
            backdrop_data: None,
            credit: String::new(),
            fallback_status: String::new(),
            min_visible: MIN_VISIBLE,
            painted: None,
            home: None,
            texts: texts("en"),
            scale: 1.0,
        }
    }

    /// Gives the banner the app's settings folder (`None`: nothing to keep) and the interface
    /// language. It then stays as long as Preferences says ([`preference::stay`]), and `Boot` keeps
    /// [`crate::start_times`] and, after two launches in a row that never finished, asks whether to
    /// open with the default settings. That puts `settings` (file names inside the folder) aside as
    /// a copy; pass an empty list for an app that has a safe start of its own.
    pub fn with_home(mut self, dir: Option<PathBuf>, settings: &[&str], language: &str) -> Self {
        self.texts = texts(language);
        self.min_visible = self
            .min_visible
            .max(preference::min_visible(dir.as_deref()));
        self.home = dir.map(|dir| Home::new(dir, settings));
        self
    }

    #[cfg_attr(not(feature = "boot"), allow(dead_code))]
    pub(crate) fn version(&self) -> &str {
        &self.version
    }

    /// The portrait, as the RGBA bytes the app already decodes for its window icon. A size that
    /// does not match the bytes is ignored (the banner then shows no portrait).
    pub fn with_icon_rgba(mut self, rgba: Vec<u8>, width: u32, height: u32) -> Self {
        let (w, h) = (width as usize, height as usize);
        if w > 0 && h > 0 && w.checked_mul(h).and_then(|n| n.checked_mul(4)) == Some(rgba.len()) {
            self.icon_data = Some((rgba, [w, h]));
        }
        self
    }

    /// The banner's picture, as RGBA bytes: an openly licensed image about what the app is for. It
    /// fills an island beside the name, cropped around its centre and never tinted, so it looks the
    /// same in light and dark. A size that does not match the bytes is ignored.
    pub fn with_backdrop_rgba(mut self, rgba: Vec<u8>, width: u32, height: u32) -> Self {
        let (w, h) = (width as usize, height as usize);
        if w > 0 && h > 0 && w.checked_mul(h).and_then(|n| n.checked_mul(4)) == Some(rgba.len()) {
            self.backdrop_data = Some((rgba, [w, h]));
        }
        self
    }

    /// Like [`Splash::with_backdrop_rgba`], from the bytes of a JPEG file. A file that cannot be
    /// read leaves a plain island. Keep it near 1280 px wide: it is decoded before the
    /// first frame.
    #[cfg(feature = "jpeg")]
    pub fn with_backdrop_jpeg(self, jpeg: &[u8]) -> Self {
        match image::load_from_memory_with_format(jpeg, image::ImageFormat::Jpeg) {
            Ok(picture) => {
                let picture = picture.into_rgba8();
                let (w, h) = picture.dimensions();
                self.with_backdrop_rgba(picture.into_raw(), w, h)
            }
            Err(_) => self,
        }
    }

    /// The credit line shown small under the progress, e.g. "Tour Eiffel, July 1888".
    pub fn with_credit(mut self, credit: &str) -> Self {
        self.credit = credit.to_owned();
        self
    }

    /// What the status line says while the worker has not reported anything yet.
    pub fn with_status(mut self, status: &str) -> Self {
        self.fallback_status = status.to_owned();
        self
    }

    /// How long the banner stays at least once it is on screen (default [`MIN_VISIBLE`]).
    pub fn with_min_visible(mut self, min: Duration) -> Self {
        self.min_visible = min;
        self
    }

    /// When the banner was first drawn, for measuring how soon a launch shows something.
    pub fn first_paint(&self) -> Option<Instant> {
        self.painted
    }

    /// Whether the banner has been on screen for its minimum time. Hold the hand-over to the app
    /// until this is true; a banner that is gone before it can be read looks like a glitch.
    pub fn visible_long_enough(&self) -> bool {
        self.painted
            .is_some_and(|at| at.elapsed() >= self.min_visible)
    }

    /// The colours it is drawn with.
    pub fn colors(&self) -> Colors {
        self.colors
    }

    /// Follows a change of light/dark or accent.
    pub fn set_colors(&mut self, colors: Colors) {
        self.colors = colors;
    }

    /// Lets the user drag the (undecorated) window by the banner, as a title bar would.
    fn drag(ui: &Ui, rect: Rect) {
        let response = ui.interact(
            rect,
            ui.scope_id().with("nodalia-splash-drag"),
            Sense::drag(),
        );
        if response.drag_started() {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
    }

    /// The family the name is set in. The app's own `set_fonts` drops it while the banner is still
    /// up; it is then added again, and the app's text face stands in for the frame in between.
    fn title_family(ui: &Ui) -> FontFamily {
        let family = FontFamily::Name(TITLE_FAMILY.into());
        let bound = |ui: &Ui| ui.fonts(|f| f.definitions().families.contains_key(&family));
        if !bound(ui) {
            ui.ctx().add_font(FontInsert::new(
                TITLE_FAMILY,
                FontData::from_static(TITLE_FONT),
                vec![InsertFontFamily {
                    family: family.clone(),
                    priority: FontPriority::Highest,
                }],
            ));
            if !bound(ui) {
                return FontFamily::Proportional;
            }
        }
        family
    }

    /// How much of an icon's width is transparent before its shape starts, at mid height.
    fn left_margin((rgba, [w, h]): &(Vec<u8>, [usize; 2])) -> f32 {
        let row = rgba.chunks_exact(4).skip(h / 2 * w).take(*w);
        let empty = row.take_while(|px| px.last().is_some_and(|a| *a < 128));
        (empty.count() as f32 / *w as f32).min(0.25)
    }

    /// The part of a `size` picture that covers `area`, cropping its longer side around the centre.
    fn cover(size: [usize; 2], area: Rect) -> Rect {
        let (iw, ih) = (size[0] as f32, size[1] as f32);
        let (rw, rh) = (area.width().max(1.0), area.height().max(1.0));
        let scale = (rw / iw).max(rh / ih);
        let (vw, vh) = (rw / scale / iw, rh / scale / ih);
        Rect::from_min_max(
            pos2((1.0 - vw) / 2.0, (1.0 - vh) / 2.0),
            pos2((1.0 + vw) / 2.0, (1.0 + vh) / 2.0),
        )
    }

    /// Where the column and the picture go: side by side, or the picture above in a narrow window.
    fn areas(rect: Rect, k: f32) -> (Rect, Rect) {
        let inner = rect.shrink(GAP * k);
        if rect.width() >= 640.0 * k {
            let split = rect.left() + (rect.width() * 0.34).clamp(280.0 * k, 440.0 * k);
            (
                Rect::from_min_max(rect.min, pos2(split, rect.bottom())),
                Rect::from_min_max(pos2(split, inner.top()), inner.max),
            )
        } else {
            let split = rect.top() + rect.height() * 0.42;
            (
                Rect::from_min_max(pos2(rect.left(), split), rect.max),
                Rect::from_min_max(inner.min, pos2(inner.right(), split)),
            )
        }
    }

    fn texture(ui: &Ui, name: &str, data: &Option<(Vec<u8>, [usize; 2])>) -> Option<TextureHandle> {
        let (rgba, size) = data.as_ref()?;
        let image = ColorImage::from_rgba_unmultiplied(*size, rgba);
        Some(ui.ctx().load_texture(name, image, TextureOptions::LINEAR))
    }

    /// Paints the banner over `ui`'s whole area and keeps the animation running.
    pub fn ui(&mut self, ui: &mut Ui, progress: &Progress) {
        self.draw(ui, progress, false);
    }

    /// The banner with a question instead of the progress: the last launches never finished.
    #[cfg_attr(not(feature = "boot"), allow(dead_code))]
    pub(crate) fn ask(&mut self, ui: &mut Ui) -> Option<Answer> {
        self.draw(ui, &Progress::detached(), true)
    }

    fn draw(&mut self, ui: &mut Ui, progress: &Progress, asking: bool) -> Option<Answer> {
        self.painted.get_or_insert_with(Instant::now);
        let title_family = Self::title_family(ui);
        let rect = ui.max_rect();
        let c = self.colors;
        let k = self.scale;
        let painter = ui.painter_at(rect);
        let (column, picture) = Self::areas(rect, self.scale);
        painter.rect_filled(rect, CornerRadius::ZERO, c.window);
        Self::drag(ui, rect);

        if self.backdrop.is_none() {
            self.backdrop = Self::texture(ui, "nodalia-splash-backdrop", &self.backdrop_data);
        }
        if self.icon.is_none() {
            self.icon = Self::texture(ui, "nodalia-splash-icon", &self.icon_data);
        }
        let island = CornerRadius::same((f32::from(CARD_RADIUS) * k) as u8);
        painter.rect_filled(picture, island, c.card);
        if let (Some(tex), Some((_, size))) = (&self.backdrop, &self.backdrop_data) {
            painter.add(
                RectShape::filled(picture, island, Color32::WHITE)
                    .with_texture(tex.id(), Self::cover(*size, picture)),
            );
        }

        let body = column.shrink2(vec2(
            (PAD * k).min(column.width() * 0.1),
            (PAD * k).min(column.height() * 0.1),
        ));
        let small = |size: f32| FontId::new(size * k, FontFamily::Proportional);
        let mut at: Pos2 = body.min;
        if let Some(icon) = &self.icon {
            // The portraits sit on the icon grid with a transparent margin: hang it outside the
            // column, so the portrait's edge and the name's line up.
            let margin = self.icon_data.as_ref().map_or(0.0, Self::left_margin) * ICON * k;
            let r = Rect::from_min_size(pos2(at.x - margin, at.y), vec2(ICON, ICON) * k);
            let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            painter.image(icon.id(), r, whole, Color32::WHITE);
            at.y += (ICON + 24.0) * k;
        }
        let set = |size: f32| {
            painter.layout_no_wrap(
                self.name.clone(),
                FontId::new(size, title_family.clone()),
                c.text,
            )
        };
        let mut title = set(TITLE * k);
        if title.size().x > body.width() {
            title = set((TITLE * k * body.width() / title.size().x).max(12.0 * k));
        }
        let title_height = title.size().y;
        painter.galley(at, title, c.text);
        at.y += title_height + 6.0 * k;
        painter.text(at, Align2::LEFT_TOP, &self.version, small(13.0), c.muted);

        // From the bottom up: credit, progress line, what is being prepared.
        let mut y = body.bottom();
        if self.backdrop.is_some() && !self.credit.is_empty() {
            painter.text(
                pos2(body.left(), y),
                Align2::LEFT_BOTTOM,
                &self.credit,
                small(11.0),
                c.muted,
            );
            y -= 34.0 * k;
        }
        if asking {
            return self.question(ui, body, y);
        }
        let (fraction, status) = progress.get();
        let status = if status.is_empty() {
            self.fallback_status.as_str()
        } else {
            status.as_str()
        };
        let width = body.width();
        let bar_height = BAR_HEIGHT * k;
        let bar = Rect::from_min_size(pos2(body.left(), y - bar_height), vec2(width, bar_height));
        let pill = CornerRadius::same(2);
        painter.rect_filled(bar, pill, c.track);
        // Before the worker reports anything the bar slides (indeterminate); afterwards it fills.
        let fill = if fraction <= 0.0 {
            let seg = width * 0.28;
            let t = (ui.input(|i| i.time) * 0.9).fract() as f32;
            let t = if t < 0.5 { t * 2.0 } else { (1.0 - t) * 2.0 };
            let x = bar.left() + (width - seg) * (t * t * (3.0 - 2.0 * t));
            Rect::from_min_size(pos2(x, bar.top()), vec2(seg, bar_height))
        } else {
            let id = ui.scope_id().with("nodalia-splash-fill");
            let shown = ui.ctx().animate_value_with_time(id, fraction, 0.18);
            Rect::from_min_size(bar.min, vec2((width * shown).max(bar_height), bar_height))
        };
        painter.rect_filled(fill, pill, c.accent);
        painter.text(
            pos2(body.left(), bar.top() - 10.0 * k),
            Align2::LEFT_BOTTOM,
            status,
            small(12.0),
            c.muted,
        );
        ui.ctx().request_repaint_after(Duration::from_millis(16));
        None
    }

    /// Two buttons at the foot of the column with the reason above them, laid out from the bottom.
    fn question(&self, ui: &Ui, body: Rect, bottom: f32) -> Option<Answer> {
        let (c, t) = (self.colors, self.texts);
        let painter = ui.painter();
        let mut y = bottom;
        let mut answer = None;
        let choices = [
            (Answer::Defaults, t.open_defaults, c.track, c.text),
            (Answer::Normally, t.open_normally, c.accent, c.window),
        ];
        for (choice, label, fill, ink) in choices {
            let font = FontId::new(13.0, FontFamily::Proportional);
            let galley = painter.layout(label.to_owned(), font, ink, body.width() - 24.0);
            let size = vec2(body.width(), galley.size().y + 20.0);
            let rect = Rect::from_min_size(pos2(body.left(), y - size.y), size);
            let id = ui.scope_id().with(("nodalia-splash-answer", label));
            let response = ui
                .interact(rect, id, Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
            let lit = response.hovered() || response.has_focus();
            let fill = if lit { fill.gamma_multiply(0.85) } else { fill };
            painter.rect_filled(rect, CornerRadius::same(12), fill);
            painter.galley(rect.center() - galley.size() / 2.0, galley, ink);
            if response.clicked() {
                answer = Some(choice);
            }
            y = rect.top() - 8.0;
        }
        y -= 12.0;
        let failed = t.failed(&self.name);
        for (text, size, ink) in [(t.copy_kept, 12.0, c.muted), (&failed, 14.0, c.text)] {
            let font = FontId::new(size, FontFamily::Proportional);
            let galley = painter.layout(text.to_owned(), font, ink, body.width());
            y -= galley.size().y;
            painter.galley(pos2(body.left(), y), galley, ink);
            y -= 8.0;
        }
        answer
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn run(splash: &mut Splash, progress: &Progress) -> usize {
        let ctx = egui::Context::default();
        let mut shapes = 0;
        for _ in 0..3 {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| splash.ui(ui, progress));
            shapes = out.shapes.len();
            out.textures_delta.clear();
        }
        shapes
    }

    #[test]
    fn draws_with_and_without_a_portrait_or_progress() {
        let p = Progress::detached();
        let mut bare = Splash::new("Forja", "1.0.0", Colors::dark([192, 106, 79]));
        assert!(run(&mut bare, &p) > 0);
        p.step(0.4, "Reading settings");
        let mut with_icon = Splash::new("Forja", "1.0.0", Colors::light([192, 106, 79]))
            .with_icon_rgba(vec![255; 4 * 4 * 4], 4, 4);
        assert!(run(&mut with_icon, &p) > 0);
    }

    #[test]
    fn draws_over_a_backdrop_and_ignores_a_bad_one() {
        let p = Progress::detached();
        let mut s = Splash::new("A", "1", Colors::dark([1, 2, 3]))
            .with_backdrop_rgba(vec![128; 8 * 4 * 4], 8, 4)
            .with_credit("Photo: test");
        assert!(run(&mut s, &p) > 0);
        let bad =
            Splash::new("A", "1", Colors::dark([1, 2, 3])).with_backdrop_rgba(vec![0; 3], 8, 4);
        assert!(bad.backdrop_data.is_none());
    }

    #[cfg(feature = "jpeg")]
    #[test]
    fn a_damaged_jpeg_leaves_the_plain_background() {
        let mut s =
            Splash::new("A", "1", Colors::dark([1, 2, 3])).with_backdrop_jpeg(b"not a jpeg");
        assert!(s.backdrop_data.is_none());
        assert!(run(&mut s, &Progress::detached()) > 0);
    }

    #[test]
    fn stays_for_its_minimum_time_once_painted() {
        let p = Progress::detached();
        let mut s = Splash::new("A", "1", Colors::dark([1, 2, 3]))
            .with_min_visible(Duration::from_secs(3600));
        assert!(!s.visible_long_enough(), "not even drawn yet");
        run(&mut s, &p);
        assert!(s.first_paint().is_some());
        assert!(!s.visible_long_enough());
        let mut quick =
            Splash::new("A", "1", Colors::dark([1, 2, 3])).with_min_visible(Duration::ZERO);
        run(&mut quick, &p);
        assert!(quick.visible_long_enough());
    }

    #[test]
    fn a_portrait_whose_size_does_not_match_is_ignored() {
        let s = Splash::new("A", "1", Colors::dark([0, 0, 0])).with_icon_rgba(vec![0; 10], 4, 4);
        assert!(s.icon_data.is_none());
        let s = Splash::new("A", "1", Colors::dark([0, 0, 0])).with_icon_rgba(vec![], 0, 0);
        assert!(s.icon_data.is_none());
        // Dimensions that overflow when multiplied must not panic.
        let s = Splash::new("A", "1", Colors::dark([0, 0, 0])).with_icon_rgba(
            vec![0; 4],
            u32::MAX,
            u32::MAX,
        );
        assert!(s.icon_data.is_none());
    }

    #[test]
    fn a_tiny_window_does_not_panic() {
        let ctx = egui::Context::default();
        let mut splash = Splash::new("A", "1", Colors::dark([1, 2, 3]));
        let p = Progress::detached();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(40.0, 30.0))),
            ..Default::default()
        };
        ctx.run_ui(input, |ui| splash.ui(ui, &p))
            .textures_delta
            .clear();
    }

    #[test]
    fn a_picture_is_cropped_around_its_centre_and_never_stretched() {
        let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(100.0, 100.0));
        let uv = Splash::cover([200, 100], area);
        assert_eq!(uv, Rect::from_min_max(pos2(0.25, 0.0), pos2(0.75, 1.0)));
    }

    #[test]
    fn the_picture_never_covers_the_name() {
        for (w, h) in [
            (1400.0, 900.0),
            (640.0, 480.0),
            (420.0, 700.0),
            (200.0, 120.0),
        ] {
            let window = Rect::from_min_size(pos2(0.0, 0.0), vec2(w, h));
            let (column, picture) = Splash::areas(window, 1.0);
            assert!(!column.shrink(0.5).intersects(picture), "{w}x{h}");
            assert!(window.contains_rect(column));
        }
    }

    #[test]
    fn the_name_keeps_its_face_when_the_app_sets_its_own_fonts() {
        let ctx = egui::Context::default();
        let mut s = Splash::new("Código", "1", Colors::dark([1, 2, 3]));
        let p = Progress::detached();
        let mut frame = |ctx: &egui::Context| {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| s.ui(ui, &p));
            out.textures_delta.clear();
        };
        frame(&ctx);
        ctx.set_fonts(egui::FontDefinitions::default());
        frame(&ctx);
        frame(&ctx);
        let family = FontFamily::Name(TITLE_FAMILY.into());
        assert!(ctx.fonts(|f| f.definitions().families.contains_key(&family)));
    }

    #[test]
    fn the_icons_transparent_margin_is_measured() {
        let mut icon = vec![255; 8 * 4 * 4];
        for row in icon.chunks_exact_mut(8 * 4) {
            row[3] = 0;
        }
        assert_eq!(Splash::left_margin(&(icon, [8, 4])), 0.125);
        assert_eq!(Splash::left_margin(&(vec![0; 64], [4, 4])), 0.25);
    }

    #[test]
    fn the_question_is_answered_with_a_click() {
        let ctx = egui::Context::default();
        let mut s = Splash::new("Forja", "1", Colors::dark([1, 2, 3])).with_home(None, &[], "es");
        let size = egui::vec2(1000.0, 700.0);
        let mut run = |events: Vec<egui::Event>| {
            let mut answer = None;
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events,
                ..Default::default()
            };
            ctx.run_ui(input, |ui| answer = s.ask(ui).or(answer))
                .textures_delta
                .clear();
            answer
        };
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let (defaults, normally) = (pos2(150.0, 630.0), pos2(150.0, 585.0));
        for (at, wanted) in [(defaults, Answer::Defaults), (normally, Answer::Normally)] {
            assert_eq!(run(vec![egui::Event::PointerMoved(at)]), None);
            assert_eq!(run(vec![button(at, true)]), None);
            assert_eq!(run(vec![button(at, false)]), Some(wanted));
        }
    }

    #[test]
    fn with_home_never_shortens_the_banner() {
        let s = Splash::new("A", "1", Colors::dark([1, 2, 3]))
            .with_min_visible(Duration::from_secs(9))
            .with_home(None, &[], "fr");
        assert_eq!(s.min_visible, Duration::from_secs(9));
        assert_eq!(s.texts, texts("fr"));
    }
}
