#![cfg(feature = "creator")]

use egui::{pos2, vec2, Rect};
use nodalia_theme::creator::{self as cr, layout, Look};
use nodalia_theme::{for_egui::color, Accent, Mode};

fn run(mut draw: impl FnMut(&mut egui::Ui)) {
    let ctx = egui::Context::default();
    for _ in 0..2 {
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| draw(ui));
        out.textures_delta.clear();
    }
}

fn look(mode: Mode) -> Look {
    Look::new(mode.palette_with(Accent::Lienzo))
}

#[test]
fn every_part_draws_in_both_modes_at_the_suite_measures() {
    for mode in [Mode::Light, Mode::Dark] {
        let look = look(mode);
        let mut sizes = Vec::new();
        run(|ui| {
            sizes.clear();
            sizes.push(cr::primary_button(ui, &look, "OK", true).rect.size());
            sizes.push(cr::secondary_button(ui, &look, "Cancel", true).rect.size());
            sizes.push(cr::tab(ui, &look, "Tools", true).rect.size());
            ui.set_width(220.0);
            sizes.push(cr::nav_row(ui, &look, "General", true, false).rect.size());
            sizes.push(cr::home_row(ui, &look, "home", "Home", true).rect.size());
            let mut q = String::new();
            cr::search_field(ui, &look, &mut q, "Search", 200.0);
            assert_eq!(
                cr::workspace_selector(
                    ui,
                    &look,
                    "ws",
                    "Essentials",
                    &["Essentials", "Motion", "Mine"],
                    2,
                    &["New Workspace…"],
                    130.0
                ),
                None
            );
            let close = Rect::from_min_size(pos2(0.0, 0.0), vec2(layout::CLOSE, layout::CLOSE));
            assert!(!cr::close_button(
                ui,
                &look,
                close,
                egui::Id::NULL.with("close")
            ));
            cr::round_island_corners(
                ui.painter(),
                &look,
                Rect::from_min_size(pos2(0.0, 0.0), vec2(100.0, 100.0)),
            );
        });
        assert_eq!(sizes[0].y, layout::BUTTON_HEIGHT);
        assert!(
            sizes[0].x >= layout::BUTTON_MIN_WIDTH,
            "OK keeps the minimum width"
        );
        assert!(sizes[1].x >= layout::BUTTON_MIN_WIDTH);
        assert_eq!(sizes[3].y, layout::NAV_ROW);
        assert_eq!(sizes[4].y, layout::HOME_ROW);
    }
}

#[test]
fn the_primary_button_inverts_the_text_colour() {
    // Black in light themes, white in dark ones, with the panel as ink: the contrast the
    // creator suite's main actions rely on.
    for mode in [Mode::Light, Mode::Dark] {
        let p = mode.palette_with(Accent::Pluma);
        assert!(
            nodalia_theme::contrast(p.surface_panel, p.text_primary) >= 7.0,
            "{mode:?}"
        );
    }
    let light = Mode::Light.palette();
    assert!(color(light.text_primary).r() < 64, "light: a dark button");
}

#[test]
fn the_island_frame_has_the_suite_radius() {
    let frame = cr::island(&look(Mode::Light));
    assert_eq!(
        frame.corner_radius,
        egui::CornerRadius::same(layout::ISLAND_RADIUS)
    );
    assert_eq!(
        cr::field_frame(&look(Mode::Dark)).corner_radius,
        egui::CornerRadius::same(layout::FIELD_RADIUS)
    );
}

fn home_labels() -> cr::home::RecentLabels<'static> {
    cr::home::RecentLabels {
        heading: "Recent Files",
        grid: "Grid view",
        list: "List view",
        remove: "Remove from Recent",
        clear: "Clear Recent Files",
        no_folder: "On your computer",
        drop: "Drop a file anywhere to open it.",
        drop_icon: "image",
    }
}

#[test]
fn the_home_screen_draws_wide_and_narrow_with_and_without_recent_files() {
    use cr::home;
    let rail = home::Rail {
        new_file: "New file",
        open: "Open…",
        home: "Home",
        learn: Some("Learn"),
        links: &[home::Link {
            icon: "globe",
            label: "Website",
            url: "https://getnodalia.com/lienzo",
        }],
    };
    let files = [
        home::Recent {
            name: "poster.psd",
            folder: "/home/me/art",
            path: "/home/me/art/poster.psd",
            thumb: None,
        },
        home::Recent {
            name: "a very long file name that has to be shortened to fit.png",
            folder: "",
            path: "x.png",
            thumb: Some((egui::TextureId::default(), vec2(40.0, 20.0))),
        },
    ];
    let mark = |p: &egui::Painter, r: Rect| {
        p.rect_filled(r, 4.0, egui::Color32::RED);
    };
    for mode in [Mode::Light, Mode::Dark] {
        let look = look(mode);
        for width in [1200.0, 500.0] {
            for list in [&files[..], &[]] {
                for mut grid in [true, false] {
                    let ctx = egui::Context::default();
                    let input = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 800.0))),
                        ..Default::default()
                    };
                    let mut drew = false;
                    let mut out = ctx.run_ui(input, |ui| {
                        let rect = ui.max_rect();
                        let picked = home::view(ui, &look, rect, "Lienzo", &mark, &rail, |ui| {
                            let pick = home::recents(ui, &look, &home_labels(), list, &mut grid);
                            assert_eq!(pick, None);
                            home::section_heading(ui, &look, "Quickly start a new file");
                            drew = true;
                        });
                        assert_eq!(picked, None);
                    });
                    out.textures_delta.clear();
                    assert!(drew);
                }
            }
        }
    }
}

#[test]
fn a_home_with_sections_draws_them_in_place_of_the_home_row() {
    use cr::home;
    let rail = home::Rail {
        new_file: "New file",
        open: "Open…",
        home: "Home",
        learn: None,
        links: &[],
    };
    let sections = [
        home::Section {
            icon: "home",
            label: "Recents",
            selected: true,
        },
        home::Section {
            icon: "globe",
            label: "Online",
            selected: false,
        },
        home::Section {
            icon: "image",
            label: "Templates",
            selected: false,
        },
    ];
    let mark = |p: &egui::Painter, r: Rect| {
        p.rect_filled(r, 4.0, egui::Color32::RED);
    };
    for mode in [Mode::Light, Mode::Dark] {
        let look = look(mode);
        for width in [1200.0, 500.0] {
            let ctx = egui::Context::default();
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 800.0))),
                ..Default::default()
            };
            let mut drew = false;
            let mut out = ctx.run_ui(input, |ui| {
                let rect = ui.max_rect();
                let picked = home::view_with_sections(
                    ui,
                    &look,
                    rect,
                    "Trama",
                    &mark,
                    &rail,
                    &sections,
                    |ui| {
                        home::section_heading(ui, &look, "Recent files");
                        drew = true;
                    },
                );
                assert_eq!(picked, None);
            });
            out.textures_delta.clear();
            assert!(drew);
        }
    }
}

#[test]
fn the_home_icons_exist() {
    for name in [
        "home",
        "sparkle",
        "globe",
        "link",
        "file",
        "image",
        "close",
        "grid-view",
        "list-view",
    ] {
        assert!(nodalia_theme::icons::get(name).is_some(), "{name}");
    }
}

/// A dialog puts its close button flush with the edge where it clips its content: the disc and
/// its antialiased rim still draw whole.
#[test]
fn the_close_disc_is_not_clipped_by_a_flush_edge() {
    let look = look(Mode::Light);
    let ctx = egui::Context::default();
    let close = Rect::from_min_size(pos2(100.0, 20.0), vec2(layout::CLOSE, layout::CLOSE));
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        ui.set_clip_rect(Rect::from_min_max(
            pos2(0.0, 0.0),
            close.right_top() + vec2(0.0, 400.0),
        ));
        cr::close_button(ui, &look, close, egui::Id::NULL.with("close"));
    });
    out.textures_delta.clear();
    let discs: Vec<_> = out
        .shapes
        .iter()
        .filter_map(|c| match &c.shape {
            egui::Shape::Circle(s) if s.radius > 8.0 => Some((s.center, s.radius, c.clip_rect)),
            _ => None,
        })
        .collect();
    assert_eq!(discs.len(), 1, "{discs:?}");
    for (centre, radius, clip) in discs {
        let disc = Rect::from_center_size(centre, vec2(2.0 * radius, 2.0 * radius)).expand(1.0);
        assert!(
            clip.contains_rect(disc),
            "the disc {disc:?} is clipped by {clip:?}"
        );
    }
}

#[test]
fn the_picker_is_a_field_that_opens_a_searchable_list() {
    let look = look(Mode::Light);
    let names: Vec<String> = (0..20).map(|i| format!("Language {i}")).collect();
    let items: Vec<&str> = names.iter().map(String::as_str).collect();
    let ctx = egui::Context::default();
    let popup = egui::Id::NULL.with(("ndl_creator_picker", "lang"));
    for frame in 0..4 {
        if frame == 2 {
            egui::Popup::open_id(&ctx, popup);
        }
        let mut size = vec2(0.0, 0.0);
        let mut picked = Some(0);
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let before = ui.cursor().min;
            picked = cr::picker(ui, &look, "lang", "Language 3", &items, Some(3), 260.0);
            size = ui.min_rect().max - before;
        });
        out.textures_delta.clear();
        assert_eq!(picked, None, "nothing is picked without a click");
        assert_eq!(size.y, layout::CONTROL_HEIGHT, "the closed field's height");
    }
    assert!(egui::Popup::is_id_open(&ctx, popup), "the list stays open");
}

/// Every rectangle `draw` paints, as (fill, outline width).
fn painted_rects(mut draw: impl FnMut(&mut egui::Ui)) -> Vec<(egui::Color32, f32)> {
    fn collect(shape: &egui::Shape, out: &mut Vec<(egui::Color32, f32)>) {
        match shape {
            egui::Shape::Rect(r) => out.push((r.fill, r.stroke.width)),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, out)),
            _ => {}
        }
    }
    let ctx = egui::Context::default();
    let mut rects = Vec::new();
    for _ in 0..2 {
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| draw(ui));
        out.textures_delta.clear();
        rects.clear();
        for clipped in &out.shapes {
            collect(&clipped.shape, &mut rects);
        }
    }
    rects
}

#[test]
fn a_secondary_button_and_a_field_are_a_fill_with_no_outline() {
    for mode in [Mode::Light, Mode::Dark] {
        let look = look(mode);
        let p = &look.palette;

        let button = painted_rects(|ui| {
            cr::secondary_button(ui, &look, "Cancel", true);
        });
        assert!(
            button.iter().all(|(_, outline)| *outline == 0.0),
            "{mode:?}: a secondary button has no outline: {button:?}"
        );
        let [rest, hover, pressed] = nodalia_theme::for_egui::control_fills(p);
        assert!(
            button.iter().any(|(fill, _)| *fill == color(rest)),
            "{mode:?}: a secondary button is filled with the control colour: {button:?}"
        );
        assert_ne!(
            rest, p.surface_panel,
            "{mode:?}: a button differs from its panel"
        );
        assert_ne!(
            rest, p.surface_overlay,
            "{mode:?}: a button differs from its dialog"
        );
        assert_ne!(rest, hover, "{mode:?}: hovering changes the fill");
        assert_ne!(hover, pressed, "{mode:?}: pressing changes the fill");

        let field = painted_rects(|ui| {
            cr::field_frame(&look).show(ui, |ui| ui.label("Name"));
        });
        let fill = nodalia_theme::for_egui::field_fill(p);
        assert!(
            field.iter().all(|(_, outline)| *outline == 0.0),
            "{mode:?}: a field has no outline: {field:?}"
        );
        assert!(
            field.iter().any(|(f, _)| *f == color(fill)),
            "{mode:?}: a field is filled: {field:?}"
        );
        assert_ne!(
            fill, p.surface_panel,
            "{mode:?}: a field differs from its panel"
        );
        assert_ne!(
            fill, p.surface_overlay,
            "{mode:?}: a field differs from its dialog"
        );
    }
}

#[test]
fn the_colour_pair_keeps_its_chips_inside_the_block_and_apart_from_its_buttons() {
    use cr::color_pair::{self as pair, Arrangement};
    for arrangement in [Arrangement::Stacked, Arrangement::Side] {
        for extra in [0.0, 9.0, 40.0] {
            let block =
                Rect::from_min_size(pos2(10.0, 20.0), pair::size(arrangement) + vec2(extra, 0.0));
            let l = pair::layout(block, arrangement);
            for r in [l.front, l.back] {
                assert_eq!(r.size(), vec2(pair::CHIP, pair::CHIP));
                assert!(
                    block.contains_rect(r),
                    "{arrangement:?} {extra}: {r:?} leaves {block:?}"
                );
            }
            assert!(
                block.expand(0.5).contains_rect(l.swap),
                "{arrangement:?} {extra}: swap leaves the block"
            );
            assert!(!l.default.intersects(l.swap));
            // The chips are centred in the block, to the pixel.
            let mid = (l.front.left() + l.back.right()) / 2.0;
            assert!((mid - block.center().x).abs() <= 0.5);
        }
    }
}

#[test]
fn the_colour_pair_paints_discs_rings_gradients_and_its_buttons() {
    use cr::color_pair::{self as pair, Arrangement, Inks};
    for mode in [Mode::Light, Mode::Dark] {
        let look = look(mode);
        let inks = Inks::of(&look);
        assert_ne!(inks.rim_light, inks.rim_dark);
        run(|ui| {
            let (rect, _) =
                ui.allocate_exact_size(pair::size(Arrangement::Stacked), egui::Sense::hover());
            let l = pair::layout(rect, Arrangement::Stacked);
            let p = ui.painter();
            let ring = pair::hole(l.back, 8.0);
            assert_eq!(ring, 7.0);
            pair::checker(p, l.back, ring);
            pair::sampled(p, l.back, ring, |u| {
                egui::Color32::from_gray((u.x * 255.0) as u8)
            });
            pair::rims(p, &inks, l.back, ring);
            pair::lift(p, &inks, l.front);
            pair::solid(p, &inks, l.front, 0.0, egui::Color32::WHITE);
            pair::slash(p, l.front);
            pair::lift(p, &inks, l.back);
            pair::solid(p, &inks, l.back, ring, egui::Color32::RED);
            pair::focus(p, &inks, l.front);
            let d = pair::diagonal(Rect::from_min_size(pos2(0.0, 0.0), vec2(36.0, 36.0)), 22.0);
            assert_eq!(d.back.max, pos2(36.0, 36.0));
            assert!(!d.swap.intersects(d.default));
            pair::swap_curve(p, &inks, l.swap, true);
            pair::default_dots(
                p,
                &inks,
                l.default,
                true,
                egui::Color32::BLACK,
                egui::Color32::WHITE,
            );
        });
    }
}

#[test]
fn a_sampled_chip_asks_only_for_points_of_its_own_shape() {
    use cr::color_pair as pair;
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(30.0, 30.0));
    for hole in [0.0, 7.0] {
        let seen = std::cell::RefCell::new(Vec::new());
        run(|ui| {
            pair::sampled(ui.painter(), rect, hole, |u| {
                seen.borrow_mut().push(u);
                egui::Color32::WHITE
            });
        });
        for u in seen.borrow().iter() {
            let d = (*u - vec2(0.5, 0.5)).length() * 30.0;
            assert!(
                d <= 15.0 + 1e-3 && d >= hole - 1e-3,
                "{u:?} is outside the chip (hole {hole})"
            );
        }
        assert!(!seen.borrow().is_empty());
    }
}

/// A ring's colour stays between its rims: egui does not draw a thick circle stroke centred on
/// its path, which once left the band outside the chip and a bare line in its opening.
#[test]
fn a_ring_chip_keeps_its_colour_inside_its_rims() {
    use cr::color_pair::{self as pair, Inks};
    let inks = Inks::of(&look(Mode::Dark));
    let ctx = egui::Context::default();
    let rect = Rect::from_min_size(pos2(20.0, 20.0), vec2(pair::CHIP, pair::CHIP));
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        pair::solid(
            ui.painter(),
            &inks,
            rect,
            pair::hole(rect, 8.0),
            egui::Color32::RED,
        );
    });
    out.textures_delta.clear();
    let mut discs = 0;
    for clipped in &out.shapes {
        let egui::Shape::Circle(c) = &clipped.shape else {
            continue;
        };
        let reach = c.radius + c.stroke.width;
        assert!(
            reach <= pair::CHIP / 2.0 + 1.5,
            "a circle reaches {reach} from the centre"
        );
        assert!(
            c.stroke.width <= 1.0,
            "a thick stroke stands in for the band"
        );
        if c.fill == egui::Color32::RED {
            assert_eq!(c.radius, pair::CHIP / 2.0);
            discs += 1;
        }
    }
    assert_eq!(discs, 1, "the ring is one disc of its colour");
}
