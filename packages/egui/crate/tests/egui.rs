#![cfg(feature = "egui")]

use nodalia_theme::for_egui::{self, color, Appearance};
use nodalia_theme::{contrast, Density, Mode};

#[test]
fn visuals_follow_the_palette_in_every_mode() {
    for mode in Mode::ALL {
        let p = mode.palette();
        let v = for_egui::visuals(mode);
        assert_eq!(v.dark_mode, mode.is_dark(), "{}", mode.name());
        assert_eq!(v.panel_fill, color(p.surface_panel));
        assert_eq!(
            v.widgets.inactive.bg_fill,
            color(for_egui::control_fills(p)[0])
        );
        assert_eq!(
            v.widgets.noninteractive.fg_stroke.color,
            color(p.text_primary)
        );
        assert_eq!(v.selection.bg_fill, color(p.selection_bg));
        assert_eq!(v.error_fg_color, color(p.status_danger_fg));
    }
}

#[test]
fn the_colour_pairs_egui_draws_keep_their_contrast() {
    for mode in Mode::ALL {
        let p = mode.palette();
        let text = if mode.is_high_contrast() { 7.0 } else { 4.5 };
        for (name, fg, bg, minimum) in [
            ("text on control", p.text_primary, p.control_bg, text),
            (
                "text on hovered control",
                p.text_primary,
                p.control_bg_hover,
                text,
            ),
            (
                "text on pressed control",
                p.text_primary,
                p.control_bg_pressed,
                4.5,
            ),
            ("selected content", p.accent_text, p.selection_bg, 4.5),
            ("link on panel", p.text_link, p.surface_panel, 4.5),
            ("weak text on panel", p.text_secondary, p.surface_panel, 4.5),
            ("error on panel", p.status_danger_fg, p.surface_panel, 4.5),
            (
                "warning on panel",
                p.status_warning_fg,
                p.surface_panel,
                4.5,
            ),
            (
                "focus outline on panel",
                p.accent_text,
                p.surface_panel,
                3.0,
            ),
        ] {
            let ratio = contrast(fg, bg);
            assert!(
                ratio >= minimum,
                "{}: {name} is {ratio:.2}, needs {minimum}",
                mode.name()
            );
        }
    }
}

#[test]
fn style_takes_metrics_from_the_density() {
    for density in Density::ALL {
        let s = for_egui::style(&Appearance {
            density,
            ..Appearance::default()
        });
        assert_eq!(s.spacing.interact_size.y, density.control_height);
        assert_eq!(s.spacing.item_spacing.x, density.gap);
        assert_eq!(s.spacing.button_padding.x, density.control_padding_x);
        // A button is as tall as the control height: body line plus vertical padding.
        assert!(
            nodalia_theme::line_height::BODY + 2.0 * s.spacing.button_padding.y
                <= density.control_height
        );
    }
}

#[test]
fn text_sizes_and_motion_come_from_the_tokens() {
    let s = for_egui::style(&Appearance::default());
    assert_eq!(
        s.text_styles[&egui::TextStyle::Body].size,
        nodalia_theme::font_size::BODY
    );
    assert_eq!(
        s.text_styles[&egui::TextStyle::Heading].size,
        nodalia_theme::font_size::TITLE
    );
    assert!((s.animation_time - 0.16).abs() < 1e-6);
    let reduced = for_egui::style(&Appearance {
        reduced_motion: true,
        ..Appearance::default()
    });
    assert_eq!(reduced.animation_time, 0.0);
}

#[test]
fn apply_installs_the_style_in_a_context() {
    let ctx = egui::Context::default();
    for_egui::apply(
        &ctx,
        &Appearance {
            mode: Mode::Dark,
            ..Appearance::default()
        },
    );
    assert_eq!(ctx.theme(), egui::Theme::Dark);
    assert_eq!(
        ctx.global_style().visuals.panel_fill,
        color(Mode::Dark.palette().surface_panel)
    );

    for_egui::apply_system(
        &ctx,
        &Appearance {
            mode: Mode::LightHc,
            ..Appearance::default()
        },
    );
    let mut dark = None;
    ctx.style_mut_of(egui::Theme::Dark, |s| dark = Some(s.visuals.panel_fill));
    assert_eq!(dark, Some(color(Mode::DarkHc.palette().surface_panel)));
}

#[test]
fn an_app_accent_changes_the_accent_and_nothing_else() {
    use nodalia_theme::Accent;
    for mode in Mode::ALL {
        let base = for_egui::visuals(mode);
        let vortia = for_egui::visuals_with(mode, Accent::Vortia);
        assert_ne!(
            vortia.selection.bg_fill,
            base.selection.bg_fill,
            "{}",
            mode.name()
        );
        assert_ne!(vortia.hyperlink_color, base.hyperlink_color);
        assert_eq!(vortia.panel_fill, base.panel_fill);
        assert_eq!(
            vortia.widgets.inactive.bg_fill,
            base.widgets.inactive.bg_fill
        );
        assert_eq!(vortia.error_fg_color, base.error_fg_color);
    }
    let style = for_egui::style(&Appearance {
        accent: Accent::Luz,
        ..Appearance::default()
    });
    assert_eq!(
        style.visuals.selection.bg_fill,
        color(Mode::Light.palette_with(Accent::Luz).selection_bg)
    );
}

#[test]
fn scroll_areas_keep_a_small_bounce() {
    // The bounce itself is small because the apps build on Nodalia's egui (getnodalia/foundation); the
    // style must not switch it off.
    let style = for_egui::style(&Appearance::default());
    assert!(
        style.spacing.scroll.kinetic.rubber_band,
        "lists and side bars keep the small bounce at their ends"
    );
}

#[test]
fn controls_have_no_outline_and_stay_a_shade_off_their_background() {
    for mode in Mode::ALL {
        let v = for_egui::visuals(mode);
        let p = mode.palette();
        for w in [
            &v.widgets.inactive,
            &v.widgets.hovered,
            &v.widgets.active,
            &v.widgets.open,
        ] {
            assert_eq!(w.bg_stroke.width, 0.0, "{mode:?}: a button has no outline");
        }
        assert_ne!(
            v.widgets.inactive.bg_fill,
            color(p.surface_panel),
            "{mode:?}: a button differs from its panel"
        );
        assert_ne!(
            v.widgets.inactive.bg_fill, v.window_fill,
            "{mode:?}: a button differs from the dialog it sits on"
        );
    }
}

#[test]
fn the_scroll_bar_floats_with_no_track_and_no_outline() {
    let s = for_egui::style(&Appearance::default()).spacing.scroll;
    assert!(s.floating, "the bar floats over the content");
    assert_eq!(
        s.floating_allocated_width, 0.0,
        "nothing is reserved for it"
    );
    assert!(
        s.floating_width < s.bar_width,
        "it rests thinner than it grabs"
    );
    assert_eq!(s.dormant_background_opacity, 0.0);
    assert_eq!(s.active_background_opacity, 0.0);
    assert_eq!(
        s.interact_background_opacity, 0.0,
        "no track, so no outline"
    );
    assert!(s.dormant_handle_opacity < s.active_handle_opacity);
    assert!(s.active_handle_opacity < s.interact_handle_opacity);
}

#[test]
fn the_slider_survives_odd_ranges() {
    use nodalia_theme::slider::Slider;
    let ctx = egui::Context::default();
    for_egui::apply(&ctx, &Appearance::default());
    for (lo, hi, log) in [
        (10.0, 400.0, true),
        (0.0, 1.0, false),
        (5.0, 5.0, true),
        (-3.0, 3.0, true),
        (9.0, 1.0, false),
    ] {
        let mut v: f64 = lo;
        let mut out = ctx.run_ui(Default::default(), |ui| {
            ui.add(Slider::new(&mut v, lo..=hi).logarithmic(log).width(1.0));
        });
        out.textures_delta.clear();
        assert!(v.is_finite());
    }
}

/// Every shape painted, with the groups opened up.
fn flat(shape: &egui::Shape, out: &mut Vec<egui::Shape>) {
    if let egui::Shape::Vec(v) = shape {
        v.iter().for_each(|s| flat(s, out));
    } else {
        out.push(shape.clone());
    }
}

#[test]
fn the_slider_is_a_capsule_with_a_round_thumb_and_no_outline() {
    use nodalia_theme::slider::Slider;
    for (value, at_left) in [(0i32, true), (100, false)] {
        let ctx = egui::Context::default();
        for_egui::apply(&ctx, &Appearance::default());
        let mut v = value;
        let mut out = ctx.run_ui(Default::default(), |ui| {
            ui.add(Slider::new(&mut v, 0..=100).show_value(false).width(120.0));
        });
        out.textures_delta.clear();
        let mut shapes = Vec::new();
        out.shapes.iter().for_each(|s| flat(&s.shape, &mut shapes));
        let capsule = shapes
            .iter()
            .find_map(|s| match s {
                egui::Shape::Rect(r) if (r.rect.width() - 120.0).abs() < 0.1 => Some(r.rect),
                _ => None,
            })
            .expect("the capsule");
        assert!((capsule.height() - 26.0).abs() < 0.1);
        let thumb = shapes
            .iter()
            .rev()
            .find_map(|s| match s {
                egui::Shape::Circle(c) => Some(*c),
                _ => None,
            })
            .expect("the thumb");
        // Concentric with the round end it rests against, so the gap is even all round.
        let end = if at_left {
            capsule.left() + 13.0
        } else {
            capsule.right() - 13.0
        };
        assert!((thumb.center.x - end).abs() < 0.1, "{thumb:?} {capsule:?}");
        for s in &shapes {
            match s {
                egui::Shape::Rect(r) => assert!(r.stroke.is_empty(), "{r:?}"),
                egui::Shape::Circle(c) => assert!(c.stroke.is_empty(), "{c:?}"),
                _ => {}
            }
        }
    }
}

#[test]
fn a_press_on_the_slider_sets_a_value_on_its_step() {
    use nodalia_theme::slider::Slider;
    let ctx = egui::Context::default();
    for_egui::apply(&ctx, &Appearance::default());
    let mut v = 0.0f32;
    let mut rect = egui::Rect::NOTHING;
    let mut changed = false;
    for frame in 0..3 {
        let pos = rect.center();
        let events = if frame < 2 {
            vec![]
        } else {
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
            ]
        };
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let r = ui.add(
                Slider::new(&mut v, 0.0..=10.0)
                    .step_by(5.0)
                    .show_value(false)
                    .width(120.0),
            );
            rect = r.rect;
            changed |= r.changed();
        });
        out.textures_delta.clear();
    }
    assert!(changed);
    assert_eq!(v, 5.0);
}

#[test]
fn the_slider_fills_with_the_accent_an_app_names() {
    use nodalia_theme::slider::{set_accent, Slider};
    let ctx = egui::Context::default();
    for_egui::apply(&ctx, &Appearance::default());
    let accent = egui::Color32::from_rgb(1, 200, 3);
    let mut v = 50;
    let mut has_accent = || {
        let mut out = ctx.run_ui(Default::default(), |ui| {
            // An app whose selected text is white on a filled selection.
            ui.visuals_mut().selection.stroke.color = egui::Color32::WHITE;
            ui.add(Slider::new(&mut v, 0..=100).show_value(false));
        });
        out.textures_delta.clear();
        let mut shapes = Vec::new();
        out.shapes.iter().for_each(|s| flat(&s.shape, &mut shapes));
        shapes
            .iter()
            .any(|s| matches!(s, egui::Shape::Rect(r) if r.fill == accent))
    };
    assert!(!has_accent());
    set_accent(&ctx, accent);
    assert!(has_accent());
}

#[test]
fn a_capsule_an_app_drags_keeps_the_thumb_on_its_own_track() {
    use nodalia_theme::slider::Capsule;
    let track = egui::Rect::from_min_size(egui::pos2(50.0, 40.0), egui::vec2(100.0, 2.0));
    let ramp = [
        egui::Color32::RED,
        egui::Color32::GREEN,
        egui::Color32::BLUE,
    ];
    let shapes = |capsule: Capsule<'_>| {
        let ctx = egui::Context::default();
        for_egui::apply(&ctx, &Appearance::default());
        let mut capsule = Some(capsule);
        let mut out = ctx.run_ui(Default::default(), |ui| {
            let r = ui.interact(track, egui::Id::unique("s"), egui::Sense::drag());
            if let Some(c) = capsule.take() {
                c.paint(ui, &r);
            }
        });
        out.textures_delta.clear();
        let mut shapes = Vec::new();
        out.shapes.iter().for_each(|s| flat(&s.shape, &mut shapes));
        shapes
    };
    let circle = |s: &egui::Shape| matches!(s, egui::Shape::Circle(_));
    let thumb_x = |shapes: &[egui::Shape]| {
        shapes.iter().rev().find_map(|s| match s {
            egui::Shape::Circle(c) => Some(c.center.x),
            _ => None,
        })
    };
    let height = 16.0;
    let ends = 8.0;
    assert_eq!(Capsule::overhang(height), ends);

    // From the middle: the bar covers only what lies between zero and the thumb.
    let s = shapes(Capsule::new(track, 0.75).height(height).from(0.5));
    assert_eq!(thumb_x(&s), Some(125.0));
    let rects: Vec<_> = s
        .iter()
        .filter_map(|s| match s {
            egui::Shape::Rect(r) => Some(r.rect),
            _ => None,
        })
        .collect();
    assert!(rects
        .iter()
        .any(|r| (r.left() - 42.0).abs() < 0.1 && (r.right() - 158.0).abs() < 0.1));
    assert!(rects
        .iter()
        .any(|r| (r.left() - 100.0).abs() < 0.1 && r.right() < 133.0));

    // A ramp is one mesh the size of the capsule; bad fractions stay on the track.
    let s = shapes(Capsule::new(track, f32::NAN).height(height).gradient(&ramp));
    assert_eq!(thumb_x(&s), Some(50.0));
    let mesh = s
        .iter()
        .find_map(|s| match s {
            egui::Shape::Mesh(m) => Some(m.calc_bounds()),
            _ => None,
        })
        .expect("the ramp");
    assert!(
        (mesh.width() - 117.0).abs() < 0.2 && (mesh.height() - 17.0).abs() < 0.2,
        "{mesh:?}"
    );
    assert_eq!(thumb_x(&shapes(Capsule::new(track, 9.0))), Some(150.0));

    // Values that differ show neither bar nor thumb.
    assert!(!shapes(Capsule::mixed(track)).iter().any(circle));
}
