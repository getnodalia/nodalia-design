//! What the Nodalia office apps (Letra, Celdas, Lámina) share in their windows beside the File
//! view: the palette their chrome is drawn with, dialog buttons that read as buttons, colour
//! swatches that show on any background, and the ink of a tool that is not available.
//!
//! ```
//! use nodalia_theme::{office_chrome, Accent, Mode};
//!
//! let dark = office_chrome::palette(Mode::Dark, Accent::Celdas);
//! let ndl = Mode::Dark.palette_with(Accent::Celdas);
//! // The office apps' dark chrome is lighter than NDL's, so tools stand out on the ribbon.
//! assert!(dark.surface_panel.r > ndl.surface_panel.r);
//! assert_eq!(office_chrome::palette(Mode::Light, Accent::Celdas), Mode::Light.palette_with(Accent::Celdas));
//! ```

use egui::{vec2, Color32, CornerRadius, Painter, Rect, RichText, Stroke, StrokeKind, Ui};

use crate::{for_egui::color, Accent, Mode, Palette, Rgba};

/// The palette of an office app's chrome. Light and the high-contrast modes are NDL's. Dark is
/// NDL's with every surface a few steps lighter: a ribbon holds dozens of small tools, and on a
/// near-black panel their inks, fills and disabled states sit too close to tell apart.
pub fn palette(mode: Mode, accent: Accent) -> Palette {
    let mut p = mode.palette_with(accent);
    if mode != Mode::Dark {
        return p;
    }
    p.surface_window = Rgba::new(23, 25, 31, 255);
    p.surface_sunken = Rgba::new(17, 18, 23, 255);
    p.surface_panel = Rgba::new(39, 42, 52, 255);
    p.surface_raised = Rgba::new(49, 53, 65, 255);
    p.surface_overlay = Rgba::new(49, 53, 65, 255);
    p.border_subtle = Rgba::new(62, 66, 81, 255);
    p.border_default = Rgba::new(92, 98, 118, 255);
    p.control_bg = Rgba::new(59, 63, 78, 255);
    p.control_bg_hover = Rgba::new(63, 68, 84, 255);
    p.control_bg_pressed = Rgba::new(73, 78, 96, 255);
    p.control_bg_disabled = Rgba::new(46, 49, 61, 255);
    p.control_field_bg = Rgba::new(28, 30, 38, 255);
    p.text_tertiary = Rgba::new(152, 158, 176, 255);
    p.text_disabled = Rgba::new(124, 130, 150, 255);
    p.selection_bg_inactive = Rgba::new(59, 63, 78, 255);
    // The selected state's fill keeps its hue and stays a step off the lighter panel.
    p.accent_subtle = mix(p.accent_subtle, p.accent_default, 0.1);
    p.selection_bg = p.accent_subtle;
    p
}

const fn lerp(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t + 0.5) as u8
}

const fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    Rgba::new(lerp(a.r, b.r, t), lerp(a.g, b.g, t), lerp(a.b, b.b, t), 255)
}

fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    Color32::from_rgb(
        lerp(a.r(), b.r(), t),
        lerp(a.g(), b.g(), t),
        lerp(a.b(), b.b(), t),
    )
}

/// WCAG relative luminance of an opaque colour.
fn luminance(c: Color32) -> f32 {
    let lin = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// WCAG contrast ratio of two opaque colours, 1 to 21.
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// The ink of a tool that is not available, drawn on `surface`: an opaque colour between the
/// two. A translucent ink darkens where an icon's strokes cross and softens its edges, which
/// reads as blur; an opaque one keeps the glyph as sharp as an available tool's.
pub fn disabled_ink(ink: Color32, surface: Color32) -> Color32 {
    let [r, g, b, _] = ink.to_srgba_unmultiplied();
    blend(surface, Color32::from_rgb(r, g, b), 0.42)
}

fn ribbon(p: &Painter) -> Color32 {
    let dark = p.ctx().global_style().visuals.dark_mode;
    let mode = if dark { Mode::Dark } else { Mode::Light };
    color(palette(mode, Accent::Nodalia).surface_panel)
}

/// [`disabled_ink`] on the ribbon of the theme `p` paints in.
pub fn disabled_ink_on_ribbon(p: &Painter, ink: Color32) -> Color32 {
    disabled_ink(ink, ribbon(p))
}

/// `ink` as the opaque colour it shows as over the ribbon of the theme `p` paints in; an
/// opaque ink is returned as it is.
pub fn opaque_on_ribbon(p: &Painter, ink: Color32) -> Color32 {
    if ink.a() == 255 {
        return ink;
    }
    let [r, g, b, a] = ink.to_srgba_unmultiplied();
    blend(ribbon(p), Color32::from_rgb(r, g, b), f32::from(a) / 255.0)
}

/// How a colour swatch is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Swatch {
    /// The pointer or the keyboard is on it.
    pub hovered: bool,
    /// It is the colour in effect.
    pub selected: bool,
}

/// The edge a swatch of `fill` needs on `surface`: a hairline of the fill itself, a shade
/// towards the opposite of the surface, or a line clear of the surface when the two are close
/// (black on a dark menu, white on a light one).
pub fn swatch_edge(fill: Color32, surface: Color32) -> Color32 {
    let pole = if luminance(surface) < 0.2 {
        Color32::WHITE
    } else {
        Color32::BLACK
    };
    let fill = Color32::from_rgb(fill.r(), fill.g(), fill.b());
    if contrast(fill, surface) < 2.2 {
        blend(surface, pole, 0.45)
    } else {
        blend(fill, pole, 0.14)
    }
}

/// Paints a colour swatch into `rect` on `surface`: the colour, an edge that keeps it apart
/// from the background ([`swatch_edge`]), a ring in the text colour under the pointer and a
/// thicker one in the accent when it is the colour in effect.
pub fn paint_swatch(
    p: &Painter,
    rect: Rect,
    fill: Color32,
    surface: Color32,
    palette: &Palette,
    state: Swatch,
) {
    let radius = CornerRadius::same(3);
    p.rect_filled(rect, radius, fill);
    p.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, swatch_edge(fill, surface)),
        StrokeKind::Inside,
    );
    if state.selected || state.hovered {
        let (width, ink) = if state.selected {
            (2.0, color(palette.accent_default))
        } else {
            (1.5, color(palette.text_primary))
        };
        // A gap in the surface colour, so the ring shows around a swatch of its own colour.
        p.rect_stroke(rect, radius, Stroke::new(1.0, surface), StrokeKind::Outside);
        p.rect_stroke(
            rect.expand(1.0),
            CornerRadius::same(4),
            Stroke::new(width, ink),
            StrokeKind::Outside,
        );
    }
}

/// The bar under a fill or font colour tool that shows the colour it applies, on `surface`:
/// the colour with an edge when it is close to the surface (a dark fill on a dark ribbon).
pub fn paint_color_bar(p: &Painter, rect: Rect, fill: Color32, surface: Color32) {
    p.rect_filled(rect, CornerRadius::same(1), fill);
    let fill = Color32::from_rgb(fill.r(), fill.g(), fill.b());
    if contrast(fill, surface) < 2.2 {
        p.rect_stroke(
            rect,
            CornerRadius::same(1),
            Stroke::new(1.0, swatch_edge(fill, surface)),
            StrokeKind::Outside,
        );
    }
}

/// Padding of a dialog button around its label.
pub const BUTTON_PADDING: egui::Vec2 = egui::Vec2::new(14.0, 6.0);
/// The narrowest a dialog button is drawn.
pub const BUTTON_MIN_WIDTH: f32 = 80.0;

/// Makes every button drawn in `ui` from here on read as a button on a dialog or a menu, in
/// every mode: filled a clear step off the surface, with no outline and NDL's control corners.
/// Call it once at the top of a dialog's body; the ribbon keeps its own flat tools. The row of
/// buttons that closes the dialog takes [`footer_style`].
pub fn dialog_style(ui: &mut Ui, palette: &Palette) {
    let radius = CornerRadius::same(crate::component::CONTROL_RADIUS as u8);
    let style = ui.style_mut();
    let w = &mut style.visuals.widgets;
    w.inactive.weak_bg_fill = color(palette.control_bg);
    w.hovered.weak_bg_fill = color(palette.control_bg_hover);
    w.active.weak_bg_fill = color(palette.control_bg_pressed);
    w.open.weak_bg_fill = color(palette.control_bg_pressed);
    for state in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
        state.bg_stroke = Stroke::NONE;
        state.corner_radius = radius;
        state.expansion = 0.0;
    }
    // Keyboard focus shows as a ring in the focus colour.
    style.visuals.selection.stroke = Stroke::new(1.5, color(palette.border_focus));
}

/// [`dialog_style`] with room around each label ([`BUTTON_PADDING`]): for the row of buttons
/// that answers or closes a dialog (Save, Don't Save, Cancel). Call it inside that row.
pub fn footer_style(ui: &mut Ui, palette: &Palette) {
    dialog_style(ui, palette);
    ui.spacing_mut().button_padding = BUTTON_PADDING;
    ui.spacing_mut().item_spacing.x = 8.0;
}

/// The button of the action a dialog proposes (Save, OK): the accent with the on-accent text.
/// Add it with `ui.add`; the other buttons are plain `ui.button`s under [`dialog_style`].
pub fn primary_button(palette: &Palette, text: impl Into<String>) -> egui::Button<'static> {
    filled(text.into(), palette.accent_default, palette.text_on_accent)
}

/// The button of an action that loses work (Delete): the danger colour.
pub fn danger_button(palette: &Palette, text: impl Into<String>) -> egui::Button<'static> {
    filled(
        text.into(),
        palette.status_danger_fg,
        palette.surface_overlay,
    )
}

fn filled(text: String, fill: Rgba, ink: Rgba) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text).color(color(ink)))
        .fill(color(fill))
        .min_size(vec2(BUTTON_MIN_WIDTH, 0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ACCENTS: [Accent; 3] = [Accent::Letra, Accent::Celdas, Accent::Lamina];

    #[test]
    fn dark_chrome_is_lighter_and_its_layers_stay_apart() {
        for accent in ACCENTS {
            let p = palette(Mode::Dark, accent);
            let ndl = Mode::Dark.palette_with(accent);
            assert!(luminance(color(p.surface_panel)) > luminance(color(ndl.surface_panel)));
            // Window < ribbon < menu < button < hover < pressed.
            let steps = [
                p.surface_window,
                p.surface_panel,
                p.surface_overlay,
                p.control_bg,
                p.control_bg_hover,
                p.control_bg_pressed,
            ];
            for w in steps.windows(2) {
                assert!(
                    luminance(color(w[1])) > luminance(color(w[0])),
                    "{accent:?}: {w:?}"
                );
            }
            for surface in [p.surface_panel, p.surface_overlay] {
                let s = color(surface);
                assert!(contrast(color(p.text_primary), s) >= 7.0, "{accent:?}");
                assert!(contrast(color(p.text_secondary), s) >= 4.5, "{accent:?}");
            }
            assert!(contrast(color(p.text_disabled), color(p.surface_panel)) >= 3.0);
            assert!(
                contrast(color(p.accent_text), color(p.accent_subtle)) >= 4.5,
                "{accent:?}"
            );
            assert!(
                contrast(color(p.text_on_accent), color(p.accent_default)) >= 4.5,
                "{accent:?}"
            );
        }
    }

    #[test]
    fn other_modes_are_ndl() {
        for mode in [Mode::Light, Mode::LightHc, Mode::DarkHc] {
            assert_eq!(
                palette(mode, Accent::Letra),
                mode.palette_with(Accent::Letra)
            );
        }
    }

    #[test]
    fn a_button_is_apart_from_the_dialog_under_it() {
        for mode in [Mode::Light, Mode::Dark] {
            for accent in ACCENTS {
                let p = palette(mode, accent);
                for surface in [p.surface_overlay, p.surface_panel] {
                    assert!(
                        contrast(color(p.control_bg), color(surface)) >= 1.12,
                        "{mode:?} {accent:?}"
                    );
                    assert!(contrast(color(p.accent_default), color(surface)) >= 3.0);
                }
            }
        }
    }

    #[test]
    fn every_swatch_shows_on_light_and_dark_menus() {
        for mode in [Mode::Light, Mode::Dark] {
            let surface = color(palette(mode, Accent::Celdas).surface_overlay);
            for v in (0..=255).step_by(15) {
                for fill in [
                    Color32::from_gray(v),
                    Color32::from_rgb(v, 0, 0),
                    Color32::from_rgb(0, v / 2, v),
                ] {
                    let edge = swatch_edge(fill, surface);
                    let best = contrast(edge, surface).max(contrast(fill, surface));
                    assert!(best >= 1.9, "{mode:?} {fill:?}: {best}");
                }
            }
        }
    }

    #[test]
    fn disabled_ink_is_opaque_and_between_ink_and_surface() {
        let surface = Color32::from_rgb(39, 42, 52);
        let ink = Color32::from_rgb(238, 240, 244);
        let d = disabled_ink(ink.gamma_multiply(0.35), surface);
        assert_eq!(d.a(), 255);
        assert!(contrast(d, surface) > 2.0 && contrast(d, surface) < contrast(ink, surface));
    }

    #[test]
    fn dialog_buttons_are_filled_and_the_primary_one_is_the_accent() {
        let p = palette(Mode::Dark, Accent::Celdas);
        let ctx = egui::Context::default();
        let mut sizes = Vec::new();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            footer_style(ui, &p);
            let w = &ui.visuals().widgets;
            assert_eq!(w.inactive.weak_bg_fill, color(p.control_bg));
            assert_eq!(w.inactive.bg_stroke, Stroke::NONE);
            sizes.push(ui.button("No").rect.size());
            sizes.push(ui.add(primary_button(&p, "OK")).rect.size());
        });
        output.textures_delta.clear();
        assert!(sizes[0].y >= 26.0, "{sizes:?}");
        assert!(sizes[1].x >= BUTTON_MIN_WIDTH);
    }
}
