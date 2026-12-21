// SPDX-License-Identifier: MIT
use egui::{
    pos2, vec2, Align2, Color32, ColorImage, CornerRadius, FontFamily, FontId, Rect, Sense,
    TextureHandle, TextureOptions, Ui, ViewportCommand,
};

use std::time::{Duration, Instant};

use crate::Progress;

/// The card's corners: the same 16 pt as an island in the suites.
pub const CARD_RADIUS: u8 = 16;
const CARD_WIDTH: f32 = 420.0;
const ICON: f32 = 96.0;
const BAR_HEIGHT: f32 = 4.0;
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
        }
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

    /// A picture for the window's background, as RGBA bytes: an openly licensed image about what
    /// the app is for. It is scaled to cover the window and veiled with the window colour so the
    /// text stays readable in light and dark. A size that does not match the bytes is ignored.
    pub fn with_backdrop_rgba(mut self, rgba: Vec<u8>, width: u32, height: u32) -> Self {
        let (w, h) = (width as usize, height as usize);
        if w > 0 && h > 0 && w.checked_mul(h).and_then(|n| n.checked_mul(4)) == Some(rgba.len()) {
            self.backdrop_data = Some((rgba, [w, h]));
        }
        self
    }

    /// Like [`Splash::with_backdrop_rgba`], from the bytes of a JPEG file. A file that cannot be
    /// read leaves the plain background. Keep it near 1280 px wide: it is decoded before the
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

    /// The credit line shown small in the corner, e.g. "Photo: Tour Eiffel, 1888 · public domain".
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

    /// Paints the banner over `ui`'s whole area and keeps the animation running.
    pub fn ui(&mut self, ui: &mut Ui, progress: &Progress) {
        self.painted.get_or_insert_with(Instant::now);
        let rect = ui.max_rect();
        let c = self.colors;
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, CornerRadius::ZERO, c.window);
        if self.backdrop.is_none() {
            if let Some((rgba, size)) = &self.backdrop_data {
                let image = ColorImage::from_rgba_unmultiplied(*size, rgba);
                self.backdrop = Some(ui.ctx().load_texture(
                    "nodalia-splash-backdrop",
                    image,
                    TextureOptions::LINEAR,
                ));
            }
        }
        if let (Some(tex), Some((_, [w, h]))) = (&self.backdrop, &self.backdrop_data) {
            // Cover: fill the window, cropping the picture's longer side around its centre.
            let (iw, ih) = (*w as f32, *h as f32);
            let (rw, rh) = (rect.width().max(1.0), rect.height().max(1.0));
            let scale = (rw / iw).max(rh / ih);
            let (vw, vh) = (rw / scale / iw, rh / scale / ih);
            let uv = Rect::from_min_max(
                pos2((1.0 - vw) / 2.0, (1.0 - vh) / 2.0),
                pos2((1.0 + vw) / 2.0, (1.0 + vh) / 2.0),
            );
            painter.image(tex.id(), rect, uv, Color32::WHITE);
            painter.rect_filled(rect, CornerRadius::ZERO, c.window.gamma_multiply(0.72));
        }
        Self::drag(ui, rect);

        if self.icon.is_none() {
            if let Some((rgba, size)) = &self.icon_data {
                let image = ColorImage::from_rgba_unmultiplied(*size, rgba);
                self.icon = Some(ui.ctx().load_texture(
                    "nodalia-splash-icon",
                    image,
                    TextureOptions::LINEAR,
                ));
            }
        }

        let (fraction, status) = progress.get();
        let status = if status.is_empty() {
            self.fallback_status.as_str()
        } else {
            status.as_str()
        };

        let card_w = CARD_WIDTH.min((rect.width() - 32.0).max(120.0));
        let card_h = 292.0_f32.min((rect.height() - 32.0).max(120.0));
        let card = Rect::from_center_size(rect.center(), vec2(card_w, card_h));
        let card_fill = if self.backdrop.is_some() {
            c.card.gamma_multiply(0.9)
        } else {
            c.card
        };
        painter.rect_filled(card, CornerRadius::same(CARD_RADIUS), card_fill);

        let mut y = card.top() + 36.0;
        if let Some(icon) = &self.icon {
            let r = Rect::from_min_size(pos2(card.center().x - ICON / 2.0, y), vec2(ICON, ICON));
            painter.image(
                icon.id(),
                r,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
            y += ICON + 18.0;
        } else {
            y += 12.0;
        }
        painter.text(
            pos2(card.center().x, y),
            Align2::CENTER_TOP,
            &self.name,
            FontId::new(24.0, FontFamily::Proportional),
            c.text,
        );
        y += 32.0;
        painter.text(
            pos2(card.center().x, y),
            Align2::CENTER_TOP,
            &self.version,
            FontId::new(12.0, FontFamily::Proportional),
            c.muted,
        );

        let bar_w = card_w - 72.0;
        let bar = Rect::from_min_size(
            pos2(card.center().x - bar_w / 2.0, card.bottom() - 62.0),
            vec2(bar_w, BAR_HEIGHT),
        );
        let pill = CornerRadius::same((BAR_HEIGHT / 2.0) as u8);
        painter.rect_filled(bar, pill, c.track);
        // Before the worker reports anything the bar slides (indeterminate); afterwards it fills.
        let time = ui.input(|i| i.time) as f32;
        let fill = if fraction <= 0.0 {
            let seg = bar_w * 0.28;
            let travel = bar_w - seg;
            let t = (time * 0.9).fract();
            let t = if t < 0.5 { t * 2.0 } else { (1.0 - t) * 2.0 };
            let x = bar.left() + travel * (t * t * (3.0 - 2.0 * t));
            Rect::from_min_size(pos2(x, bar.top()), vec2(seg, BAR_HEIGHT))
        } else {
            let shown = ui.ctx().animate_value_with_time(
                ui.scope_id().with("nodalia-splash-fill"),
                fraction,
                0.18,
            );
            Rect::from_min_size(bar.min, vec2((bar_w * shown).max(BAR_HEIGHT), BAR_HEIGHT))
        };
        painter.rect_filled(fill, pill, c.accent);
        painter.text(
            pos2(card.center().x, bar.bottom() + 14.0),
            Align2::CENTER_TOP,
            status,
            FontId::new(12.0, FontFamily::Proportional),
            c.muted,
        );
        if self.backdrop.is_some() && !self.credit.is_empty() {
            painter.text(
                pos2(rect.left() + 14.0, rect.bottom() - 12.0),
                Align2::LEFT_BOTTOM,
                &self.credit,
                FontId::new(11.0, FontFamily::Proportional),
                c.muted,
            );
        }
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(16));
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
}
