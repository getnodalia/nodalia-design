#![cfg(feature = "engineering")]

use egui::{FontDefinitions, FontFamily};
use nodalia_theme::engineering::{self as eng, Look, TreeHit, TreeRow};
use nodalia_theme::{contrast, for_egui, Accent, Mode};

#[test]
fn arco_leads_every_family_and_keeps_what_was_there() {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "app-cjk".into(),
        std::sync::Arc::new(egui::FontData::from_static(eng::PLEX_MONO)),
    );
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .push("app-cjk".into());
    eng::add_fonts(&mut fonts);

    let regular = &fonts.families[&FontFamily::Proportional];
    assert_eq!(regular[0], "ndl-arco-tecnica-400");
    assert!(regular.contains(&"app-cjk".to_owned()), "fallbacks kept");
    for (family, bytes) in [
        (eng::MEDIUM, eng::ARCO_MEDIUM),
        (eng::SEMIBOLD, eng::ARCO_SEMIBOLD),
        (eng::BOLD, eng::ARCO_BOLD),
    ] {
        let list = &fonts.families[&FontFamily::Name(family.into())];
        let face = &fonts.font_data[&list[0]];
        assert_eq!(face.bytes(), bytes, "{family}");
        assert!(
            list.contains(&"app-cjk".to_owned()),
            "{family} keeps fallbacks"
        );
    }
    assert_eq!(
        fonts.families[&FontFamily::Monospace][0],
        "ndl-plex-mono-400"
    );
    let mono = &fonts.families[&FontFamily::Monospace][0];
    assert_eq!(fonts.font_data[mono].bytes(), eng::ARCO_MONO);
}

#[test]
fn korean_arabic_and_armenian_are_arcos_in_every_weight_and_in_code() {
    let fonts = eng::font_definitions();
    let ctx = egui::Context::default();
    ctx.set_fonts(fonts.clone());
    let mut frame = ctx.run_ui(egui::RawInput::default(), |_| {});
    frame.textures_delta.clear();
    for (family, faces) in [
        (FontFamily::Proportional, nodalia_arco::SCRIPTS),
        (FontFamily::Name(eng::MEDIUM.into()), nodalia_arco::SCRIPTS),
        (
            FontFamily::Name(eng::SEMIBOLD.into()),
            nodalia_arco::SCRIPTS_STRONG,
        ),
        (
            FontFamily::Name(eng::BOLD.into()),
            nodalia_arco::SCRIPTS_STRONG,
        ),
        (FontFamily::Monospace, nodalia_arco::SCRIPTS_MONO),
    ] {
        let list = &fonts.families[&family];
        for (at, (name, bytes)) in faces.into_iter().enumerate() {
            assert_eq!(list[at + 1], name, "{family:?}");
            assert_eq!(fonts.font_data[name].bytes(), bytes);
        }
        let id = egui::FontId::new(13.0, family);
        ctx.fonts_mut(|f| {
            for c in ['한', '글', 'ش', 'گ', 'ێ', 'Ա', 'և'] {
                assert!(f.has_glyph(&id, c), "{c} in {id:?}");
            }
        });
    }
}

#[test]
fn adding_twice_does_not_duplicate_faces() {
    let mut fonts = eng::font_definitions();
    eng::add_fonts(&mut fonts);
    let regular = &fonts.families[&FontFamily::Proportional];
    assert_eq!(
        regular
            .iter()
            .filter(|f| *f == "ndl-arco-tecnica-400")
            .count(),
        1
    );
    let mono = &fonts.families[&FontFamily::Monospace];
    assert_eq!(mono.iter().filter(|f| *f == "ndl-plex-mono-400").count(), 1);
}

#[test]
fn the_embedded_faces_are_the_ones_named() {
    // The name table of each file carries the PostScript name.
    let has = |bytes: &[u8], name: &str| {
        let wide: Vec<u8> = name.encode_utf16().flat_map(u16::to_be_bytes).collect();
        bytes.windows(wide.len()).any(|w| w == wide)
    };
    for (bytes, name) in [
        (eng::ARCO_REGULAR, "NodaliaArcoTecnica-Regular"),
        (eng::ARCO_MEDIUM, "NodaliaArcoTecnica-Medium"),
        (eng::ARCO_SEMIBOLD, "NodaliaArcoTecnica-SemiBold"),
        (eng::ARCO_BOLD, "NodaliaArcoTecnica-Bold"),
        (eng::PLEX_MONO, "IBMPlexMono"),
    ] {
        assert!(has(bytes, name), "{name}");
    }
}

#[test]
fn the_parts_draw_and_the_text_styles_follow_the_scale() {
    let ctx = egui::Context::default();
    eng::install_fonts(&ctx);
    let look = Look::new(Mode::Dark.palette_with(Accent::Torno));
    let mut hit = TreeHit::None;
    for _ in 0..2 {
        let mut out = ctx.run_ui(Default::default(), |ui| {
            eng::island(&look).show(ui, |ui| {
                eng::panel_header(ui, &look, "Browser", |ui| {
                    ui.label("1 body");
                });
                let row = TreeRow {
                    depth: 1,
                    expanded: Some(true),
                    icon: "folder",
                    label: "Bodies",
                    selected: true,
                    muted: false,
                };
                hit = eng::tree_row(ui, &look, &row).1;
                eng::properties(ui, "t", |ui| {
                    eng::property(ui, &look, "Length", |ui| eng::value(ui, &look, "12.500 mm"));
                });
                ui.horizontal(|ui| {
                    eng::ribbon_tab(ui, &look, "Model", true);
                    eng::ribbon_group(ui, &look, "Create", |ui| {
                        eng::ribbon_tool(ui, &look, "extrude", "Extrude", false);
                    });
                });
            });
        });
        out.textures_delta.clear();
    }
    assert_eq!(hit, TreeHit::None);
    let style = ctx.global_style();
    assert_eq!(style.text_styles[&egui::TextStyle::Body], eng::body());
    assert_eq!(
        style.text_styles[&egui::TextStyle::Heading],
        eng::panel_title()
    );
    assert_eq!(
        style.text_styles[&egui::TextStyle::Monospace],
        eng::value_font()
    );
    assert_eq!(
        style.visuals.menu_corner_radius,
        egui::CornerRadius::same(eng::menu::metric::RADIUS),
        "a combo box's list gets the suite's menu surface too"
    );
}

#[test]
fn the_shell_parts_draw() {
    use eng::{Document, TitleAction, TitleBar, TitleLabels, ViewItem};
    let ctx = egui::Context::default();
    eng::install_fonts(&ctx);
    let look = Look::new(Mode::Light.palette_with(Accent::Forja));
    let docs = [
        Document {
            name: "Bracket",
            modified: true,
        },
        Document {
            name: "A very long drawing name that is clipped",
            modified: false,
        },
    ];
    let bar = TitleBar {
        app: "Forja",
        icon: None,
        documents: &docs,
        active: Some(0),
        labels: TitleLabels {
            home: "Home",
            file: "File",
            save: "Save",
            undo: "Undo",
            redo: "Redo",
            new_document: "New",
            close_document: "Close",
            search: "Search commands",
            menu: "Menu",
        },
        quick_access: &[TitleAction::Save, TitleAction::Undo, TitleAction::Redo],
        controls_width: nodalia_theme::window_controls::WIDTH,
        leading_width: 0.0,
    };
    let mut controls = egui::Rect::NOTHING;
    for _ in 0..2 {
        let mut out = ctx.run_ui(Default::default(), |ui| {
            let t = eng::title_bar(ui, &look, &bar);
            assert_eq!(t.action, None);
            controls = t.controls;
            eng::status_bar(
                ui,
                |ui| {
                    ui.label("Model");
                },
                |ui| {
                    eng::status_toggle(ui, &look, "grid", "Grid", true);
                    eng::status_value(ui, &look, "12.5000, 4.0039, 0.0000");
                },
            );
            let items = [
                ViewItem::Tool {
                    icon: "orbit",
                    name: "Orbit",
                    active: true,
                },
                ViewItem::Separator,
                ViewItem::Tool {
                    icon: "zoom",
                    name: "Zoom",
                    active: false,
                },
            ];
            assert_eq!(eng::view_bar(ui, &look, &items), None);
        });
        out.textures_delta.clear();
    }
    assert!((controls.width() - nodalia_theme::window_controls::WIDTH).abs() < 0.01);
    assert!((controls.height() - eng::layout::TITLE_BAR).abs() < 0.01);
}

#[test]
fn the_title_bar_starts_with_the_app_icon_when_there_is_one() {
    use eng::{TitleAction, TitleBar, TitleLabels};
    fn walk(shape: &egui::Shape, texts: &mut Vec<String>, images: &mut Vec<egui::TextureId>) {
        match shape {
            egui::Shape::Text(t) => texts.push(t.galley.text().to_owned()),
            egui::Shape::Mesh(m) => images.push(m.texture_id),
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, texts, images)),
            _ => {}
        }
    }
    let ctx = egui::Context::default();
    eng::install_fonts(&ctx);
    let look = Look::new(Mode::Dark.palette_with(Accent::Forja));
    let icon = egui::TextureId::User(7);
    let bar = TitleBar {
        app: "Forja",
        icon: Some(icon),
        documents: &[],
        active: None,
        labels: TitleLabels {
            home: "Home",
            file: "File",
            save: "Save",
            undo: "Undo",
            redo: "Redo",
            new_document: "New",
            close_document: "Close",
            search: "Search commands",
            menu: "Menu",
        },
        quick_access: &[TitleAction::Save],
        controls_width: 0.0,
        leading_width: 0.0,
    };
    let (mut texts, mut images) = (Vec::new(), Vec::new());
    for _ in 0..2 {
        let mut out = ctx.run_ui(Default::default(), |ui| {
            eng::title_bar(ui, &look, &bar);
        });
        out.textures_delta.clear();
        texts.clear();
        images.clear();
        for s in &out.shapes {
            walk(&s.shape, &mut texts, &mut images);
        }
    }
    assert!(images.contains(&icon), "the icon is painted");
    assert!(
        !texts.iter().any(|t| t == "Forja"),
        "the name gives way to the icon"
    );
}

#[test]
fn the_title_bar_keeps_the_apps_own_button_between_the_search_and_the_menu() {
    use eng::{TitleAction, TitleBar, TitleLabels};
    let ctx = egui::Context::default();
    eng::install_fonts(&ctx);
    let look = Look::new(Mode::Light.palette_with(Accent::Forja));
    let bar = TitleBar {
        app: "Forja",
        icon: None,
        documents: &[],
        active: None,
        labels: TitleLabels {
            home: "Home",
            file: "File",
            save: "Save",
            undo: "Undo",
            redo: "Redo",
            new_document: "New",
            close_document: "Close",
            search: "Search commands",
            menu: "Menu",
        },
        quick_access: &[],
        controls_width: 0.0,
        leading_width: 0.0,
    };
    let mut own = egui::Rect::NOTHING;
    let mut out = ctx.run_ui(Default::default(), |ui| {
        let background = |ui: &mut egui::Ui, rect| {
            ui.interact(
                rect,
                ui.scope_id().with("drag"),
                egui::Sense::click_and_drag(),
            )
        };
        let t = eng::title_bar_trailing(ui, &look, &bar, background, |ui| {
            own = ui.button("Assistant").rect;
        });
        let place = |wanted: TitleAction| {
            t.targets
                .iter()
                .find(|(a, _)| *a == wanted)
                .map(|(_, r)| *r)
                .expect("the bar has it")
        };
        assert!(own.right() <= place(TitleAction::Menu).left());
        assert!(own.left() >= place(TitleAction::Search).right());
    });
    out.textures_delta.clear();
}

#[test]
fn home_draws_in_the_office_view_with_the_suite_type() {
    use eng::{RecentDocument, StartCard};
    use nodalia_theme::office::{self, Entry, Nav};
    let ctx = egui::Context::default();
    eng::install_fonts(&ctx);
    let look = Look::new(Mode::Dark.palette_with(Accent::Forja));
    let home = eng::home_look(&look);
    assert_eq!(home.bold, egui::FontFamily::Name(eng::SEMIBOLD.into()));
    let nav = Nav {
        back: "",
        top: vec![
            Entry::item("home", "Home", "home"),
            Entry::item("open", "Open", "folder-open"),
        ],
        bottom: vec![Entry::item("options", "Preferences", "settings")],
        selected: Some("home"),
    };
    let cards = [StartCard {
        icon: "line",
        name: "Drawing (mm)",
        detail: "Metric units",
    }];
    let recents = [RecentDocument {
        name: "Bracket.dxf",
        folder: "~/Drawings",
        when: "2026-11-14 04:00",
        icon: "line",
        thumbnail: None,
    }];
    for _ in 0..2 {
        let mut out = ctx.run_ui(Default::default(), |ui| {
            let picked = office::file_view(ui, &home, &nav, |ui| {
                eng::home_header(ui, &look, None, "Forja", "Version 0.1.0");
                assert_eq!(eng::start_cards(ui, &look, &cards), None);
                assert_eq!(
                    eng::recent_documents(ui, &look, &recents, "Nothing yet"),
                    None
                );
                assert_eq!(eng::recent_documents(ui, &look, &[], "Nothing yet"), None);
            });
            assert_eq!(picked, None);
        });
        out.textures_delta.clear();
    }
}

#[test]
fn a_ribbon_group_is_as_wide_as_its_tools() {
    let ctx = egui::Context::default();
    eng::install_fonts(&ctx);
    let look = Look::new(Mode::Light.palette_with(Accent::Forja));
    let mut group = egui::Rect::NOTHING;
    for _ in 0..2 {
        let mut out = ctx.run_ui(Default::default(), |ui| {
            ui.horizontal(|ui| {
                let before = ui.cursor().left();
                eng::ribbon_group(ui, &look, "Fields", |ui| {
                    eng::ribbon_tool(ui, &look, "line", "Line", false);
                });
                group = egui::Rect::from_x_y_ranges(before..=ui.cursor().left(), 0.0..=1.0);
            });
        });
        out.textures_delta.clear();
    }
    // One tool, a gap and the divider: nowhere near the window's width.
    assert!(
        group.width() < eng::layout::TOOL.x + 40.0,
        "{} points wide",
        group.width()
    );
}

#[test]
fn home_items_report_their_responses() {
    use eng::{RecentDocument, StartCard};
    use nodalia_theme::office::{self, Entry, Nav};
    let ctx = egui::Context::default();
    eng::install_fonts(&ctx);
    let look = Look::new(Mode::Light.palette_with(Accent::Forja));
    let home = eng::home_look(&look);
    let nav = Nav {
        back: "Back",
        top: vec![Entry::item("home", "Home", "home")],
        bottom: vec![Entry::item("options", "Preferences", "settings")],
        selected: Some("home"),
    };
    let cards = [StartCard {
        icon: "line",
        name: "Drawing",
        detail: "Inches",
    }];
    let recents = [RecentDocument {
        name: "a.dxf",
        folder: "~",
        when: "",
        icon: "line",
        thumbnail: None,
    }];
    let (mut entries, mut card, mut recent) = (Vec::new(), Vec::new(), Vec::new());
    let mut out = ctx.run_ui(Default::default(), |ui| {
        office::file_view_with(
            ui,
            &home,
            &nav,
            |id, r| entries.push((id.to_owned(), r.rect)),
            |ui| {
                eng::start_cards_with(ui, &look, &cards, |i, r| card.push((i, r.rect)));
                eng::recent_documents_with(ui, &look, &recents, "", |i, r| {
                    recent.push((i, r.rect))
                });
            },
        );
    });
    out.textures_delta.clear();
    let ids: Vec<&str> = entries.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(ids, [office::BACK, "home", "options"]);
    assert!(entries.iter().all(|(_, r)| r.is_positive()));
    assert_eq!(card.len(), 1);
    assert_eq!(card[0].1.size(), eng::START_CARD);
    assert_eq!(recent.len(), 1);
    assert!((recent[0].1.height() - eng::RECENT_ROW).abs() < 0.01);
}

#[test]
fn a_long_card_name_wraps_and_a_long_detail_ends_inside_the_card() {
    use eng::StartCard;
    let ctx = egui::Context::default();
    eng::install_fonts(&ctx);
    let look = Look::new(Mode::Light.palette_with(Accent::Torno));
    let cards = [StartCard {
        icon: "cube",
        name: "Nouvelle conception en pouces",
        detail: "Pouces · ouvre l’espace Conception",
    }];
    let mut card = egui::Rect::NOTHING;
    let mut out = ctx.run_ui(Default::default(), |ui| {
        eng::start_cards_with(ui, &look, &cards, |_, r| card = r.rect);
    });
    out.textures_delta.clear();
    let texts: Vec<_> = out
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Text(t) => Some((
                t.galley.job.text.clone(),
                egui::Rect::from_min_size(t.pos, t.galley.size()),
                t.galley.rows.len(),
            )),
            _ => None,
        })
        .collect();
    let name = texts
        .iter()
        .find(|(t, ..)| t == cards[0].name)
        .expect("the name is painted");
    let detail = texts
        .iter()
        .find(|(t, ..)| t == cards[0].detail)
        .expect("the detail is painted");
    for (text, rect, _) in [name, detail] {
        assert!(
            card.shrink(10.0).contains_rect(*rect),
            "{text:?} at {rect:?} leaves {card:?}"
        );
    }
    assert_eq!(name.2, 2, "the name takes a second line");
    assert!(
        name.1.bottom() <= detail.1.top(),
        "the name sits above the detail"
    );
    assert!(
        name.1.top() >= card.top() + 54.0,
        "the name clears the icon badge"
    );
}

mod menu {
    use super::*;
    use egui::{pos2, Event, Modifiers, PointerButton, RawInput};
    use nodalia_theme::engineering::menu;

    fn frame(ctx: &egui::Context, events: Vec<Event>, ui_fn: impl FnMut(&mut egui::Ui)) {
        let mut ui_fn = ui_fn;
        let input = RawInput {
            events,
            screen_rect: Some(egui::Rect::from_min_size(
                pos2(0.0, 0.0),
                egui::vec2(600.0, 400.0),
            )),
            ..RawInput::default()
        };
        let mut out = ctx.run_ui(input, |ui| ui_fn(ui));
        out.textures_delta.clear();
    }

    #[test]
    fn rows_are_menu_rows_and_only_enabled_ones_are_clicked() {
        let ctx = egui::Context::default();
        eng::install_fonts(&ctx);
        let look = Look::new(Mode::Dark.palette_with(Accent::Forja));
        let rects = std::cell::RefCell::new(Vec::new());
        let draw = |ui: &mut egui::Ui| {
            let mut got = rects.borrow_mut();
            got.clear();
            let on = menu::item(
                ui,
                &look,
                &menu::Item::new("Open…").icon("folder").shortcut("Ctrl+O"),
            );
            let off = menu::item(ui, &look, &menu::Item::new("Export").enabled(false));
            got.push((on.rect, on.clicked()));
            got.push((off.rect, off.clicked()));
        };
        frame(&ctx, vec![], draw);
        let (on, off) = {
            let r = rects.borrow();
            (r[0].0, r[1].0)
        };
        assert_eq!(on.height(), menu::metric::ROW);
        assert!(on.width() >= menu::metric::MIN_WIDTH - 2.0 * f32::from(menu::metric::MARGIN));
        let click = |at: egui::Pos2| {
            let button = |pressed| Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            vec![Event::PointerMoved(at), button(true), button(false)]
        };
        frame(&ctx, click(on.center()), draw);
        assert!(rects.borrow()[0].1, "the enabled row was clicked");
        frame(&ctx, click(off.center()), draw);
        assert!(!rects.borrow()[1].1, "a disabled row never is");
    }

    #[test]
    fn a_menu_with_a_submenu_a_check_a_heading_and_a_separator_draws() {
        let ctx = egui::Context::default();
        eng::install_fonts(&ctx);
        let look = Look::new(Mode::Light.palette_with(Accent::Vortia));
        for _ in 0..3 {
            frame(&ctx, vec![], |ui| {
                menu::surface(&look).show(ui, |ui| {
                    menu::heading(ui, &look, "Document");
                    menu::item(ui, &look, &menu::Item::new("Show grid").checked(true));
                    menu::separator(ui, &look);
                    menu::submenu(ui, &look, &menu::Item::new("Open recent"), |ui| {
                        menu::item(ui, &look, &menu::Item::new("Bracket.dxf"));
                    });
                });
            });
        }
    }
}

#[test]
fn ribbon_tools_widen_for_long_labels_instead_of_overlapping() {
    let look = Look::new(Mode::Dark.palette_with(Accent::Torno));
    let ctx = egui::Context::default();
    eng::install_fonts(&ctx);
    let mut rects = Vec::new();
    for _ in 0..2 {
        rects.clear();
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::pos2(0.0, 0.0),
                    egui::vec2(800.0, 200.0),
                )),
                ..Default::default()
            },
            |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(2.0, 0.0);
                ui.horizontal(|ui| {
                    for text in ["Compare", "Save the full report"] {
                        rects.push(eng::ribbon_tool(ui, &look, "run", text, false).rect);
                        rects.push(eng::ribbon_tool_3d(ui, &look, "cfd-report", text, false).rect);
                    }
                });
            },
        );
        out.textures_delta.clear();
    }
    assert!(
        rects[0].width() >= 60.0,
        "short labels keep the standard cell"
    );
    assert!(rects[2].width() > 60.0, "a long label widens its cell");
    for pair in rects.windows(2) {
        assert!(
            pair[0].right() <= pair[1].left(),
            "neighbouring tools overlap"
        );
    }
}

#[test]
fn the_shared_about_window_is_drawn_in_the_suite_faces() {
    use nodalia_theme::about::{self, Info, Link};
    let ctx = egui::Context::default();
    eng::install_fonts(&ctx);
    let look = eng::about_look(&Look::new(Mode::Light.palette_with(Accent::Torno)));
    assert_eq!(look.strong, FontFamily::Name(eng::SEMIBOLD.into()));
    assert_eq!(look.medium, FontFamily::Name(eng::MEDIUM.into()));
    let links = [Link {
        label: "Website",
        url: "https://getnodalia.com/torno",
    }];
    let info = Info {
        name: "Torno",
        version: "Version 0.1.0",
        tagline: "Parametric 3D CAD.",
        suite: "Part of the Nodalia suite of engineering tools.",
        links: &links,
        footer: "MIT OR Apache-2.0",
    };
    for _ in 0..2 {
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            assert!(!about::heading(ui, &look, "About Torno", egui::Id::NULL.with("close")).closed);
            let page = about::page(ui, &look, &info, |_, _| {});
            assert_eq!(page.links.len(), 1);
            assert_eq!(page.picked, None);
        });
        out.textures_delta.clear();
    }
}

#[test]
fn the_ribbon_group_divider_can_be_seen_in_both_themes() {
    let light = Mode::Light.palette_with(Accent::Torno);
    let dark = Mode::Dark.palette_with(Accent::Torno);
    // Light `border_subtle` is the window colour, so the divider needs the default border there.
    assert!(nodalia_theme::contrast(eng::group_divider(&light), light.surface_panel) >= 1.7);
    assert_eq!(eng::group_divider(&light), light.border_default);
    assert_eq!(eng::group_divider(&dark), dark.border_subtle);
}

const SUITE: [Accent; 5] = [
    Accent::Forja,
    Accent::Torno,
    Accent::Vortia,
    Accent::Abaco,
    Accent::Circuito,
];

#[test]
fn every_engineering_app_draws_on_the_same_surfaces() {
    for mode in Mode::ALL {
        let first = eng::palette(mode, SUITE[0]);
        for accent in SUITE {
            let p = eng::palette(mode, accent);
            let surfaces = |p: &nodalia_theme::Palette| {
                [
                    p.surface_window,
                    p.surface_panel,
                    p.surface_raised,
                    p.surface_sunken,
                    p.surface_overlay,
                    p.control_bg,
                    p.control_field_bg,
                    p.border_subtle,
                ]
            };
            assert_eq!(surfaces(&p), surfaces(&first), "{mode:?} {accent:?}");
        }
    }
}

#[test]
fn text_reads_on_every_surface_of_the_lifted_dark_palette() {
    let mode = Mode::Dark;
    for accent in SUITE {
        let p = eng::palette(mode, accent);
        for bg in [
            p.surface_window,
            p.surface_panel,
            p.surface_raised,
            p.surface_sunken,
            p.surface_overlay,
        ] {
            for fg in [
                p.text_primary,
                p.text_secondary,
                p.text_tertiary,
                p.accent_text,
            ] {
                let c = contrast(fg, bg);
                assert!(c >= 4.5, "{mode:?} {accent:?} {fg:?} on {bg:?}: {c:.2}");
            }
        }
        let c = contrast(p.text_primary, p.selection_bg);
        assert!(c >= 4.5, "{mode:?} {accent:?} text on selection: {c:.2}");
    }
}

#[test]
fn apply_dresses_egui_with_the_suite_palette_text_sizes_and_flat_controls() {
    let ctx = egui::Context::default();
    let appearance = for_egui::Appearance {
        mode: Mode::Dark,
        accent: Accent::Vortia,
        ..for_egui::Appearance::default()
    };
    for follow_system in [false, true] {
        eng::apply(&ctx, &appearance, follow_system);
        for (theme, mode) in [
            (egui::Theme::Dark, Mode::Dark),
            (egui::Theme::Light, Mode::Light),
        ] {
            if !follow_system && theme == egui::Theme::Light {
                continue;
            }
            let style = ctx.style_of(theme);
            let p = eng::palette(mode, Accent::Vortia);
            assert_eq!(style.visuals.panel_fill, for_egui::color(p.surface_panel));
            assert_eq!(style.visuals.widgets.inactive.bg_stroke, egui::Stroke::NONE);
            assert_eq!(style.text_styles[&egui::TextStyle::Body], eng::body());
        }
    }
}

/// The command search sits in the middle of the window, and gives way to the tabs and the menu
/// instead of covering them.
#[test]
fn the_title_bar_keeps_the_search_in_the_middle_and_clear_of_the_tabs() {
    use eng::{Document, TitleAction, TitleBar, TitleLabels};
    let ctx = egui::Context::default();
    eng::install_fonts(&ctx);
    let look = Look::new(Mode::Light.palette_with(Accent::Torno));
    let documents: [Document; 5] = std::array::from_fn(|_| Document {
        name: "Soporte de rodamiento",
        modified: false,
    });
    for (width, tabs) in [(1440.0, 1), (1440.0, 5), (1100.0, 2), (900.0, 1)] {
        let bar = TitleBar {
            app: "Torno",
            icon: None,
            documents: &documents[..tabs],
            active: Some(0),
            labels: TitleLabels {
                home: "Home",
                file: "File",
                save: "Save",
                undo: "Undo",
                redo: "Redo",
                new_document: "New",
                close_document: "Close",
                search: "Search commands",
                menu: "Menu",
            },
            quick_access: &[],
            controls_width: 0.0,
            leading_width: 0.0,
        };
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(width, 200.0),
            )),
            ..Default::default()
        };
        let mut targets = Vec::new();
        let mut out = ctx.run_ui(input, |ui| {
            targets = eng::title_bar(ui, &look, &bar).targets;
        });
        out.textures_delta.clear();
        let place = |wanted: TitleAction| {
            targets
                .iter()
                .find(|(a, _)| *a == wanted)
                .map(|(_, r)| *r)
                .expect("the bar has it")
        };
        let search = place(TitleAction::Search);
        assert!(
            search.right() < place(TitleAction::Menu).left(),
            "{width} {tabs}: {search:?}"
        );
        assert!(
            search.left() > place(TitleAction::NewDocument).right(),
            "{width} {tabs}: {search:?}"
        );
        if tabs == 1 && width > 1400.0 {
            assert!((search.center().x - width / 2.0).abs() < 1.0);
            assert_eq!(search.width(), 360.0);
        }
    }
}

/// The mode selector opens its list from either form of the island and reports the mode picked;
/// the tall ribbon's tools are taller than the standard ones.
#[test]
fn the_mode_island_opens_its_list_and_reports_the_mode_picked() {
    use egui::{pos2, vec2, Event, PointerButton, Rect};
    let ctx = egui::Context::default();
    eng::install_fonts(&ctx);
    let look = Look::new(eng::palette(Mode::Light, Accent::Forja));
    let modes = [
        eng::mode::Entry {
            icon: "module-draft",
            name: "Drawing",
            line: "2D drafting",
        },
        eng::mode::Entry {
            icon: "module-solid",
            name: "3D modelling",
            line: "Solids",
        },
    ];
    let selector = eng::mode::Selector {
        label: "Mode",
        modes: &modes,
        selected: 0,
    };
    for size in [
        vec2(eng::mode::WIDTH, eng::layout::RIBBON_TALL),
        vec2(180.0, 48.0),
    ] {
        let rect = Rect::from_min_size(pos2(8.0, 8.0), size);
        let frame = |events: Vec<Event>| {
            let mut picked = None;
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0))),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                picked = eng::mode::island(ui, &look, rect, &selector);
            });
            out.textures_delta.clear();
            picked
        };
        let press = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let click = |pos| {
            frame(vec![Event::PointerMoved(pos)]);
            frame(vec![press(pos, true)]);
            let picked = frame(vec![press(pos, false)]);
            picked.or_else(|| frame(vec![]))
        };
        assert_eq!(click(rect.center()), None, "a click only opens the list");
        // The second row of the list under the island.
        let second = pos2(rect.left() + 40.0, rect.bottom() + 8.0 + 46.0 + 20.0);
        assert_eq!(click(second), Some(1), "{size:?}");
        // The list is as wide as its rows need, not as the window lets it grow.
        click(rect.center());
        let beside = pos2(rect.left() + 400.0, second.y);
        assert_eq!(click(beside), None, "{size:?}: the list is too wide");
    }
    assert!(look.clone().with_tall_ribbon().tool().y > look.tool().y);
}

/// The steps bar opens the step clicked at every width, never the one already open, and each step
/// is a tab with its state in its name for a screen reader.
#[test]
fn the_steps_bar_opens_the_step_clicked_at_every_width() {
    use egui::{pos2, vec2, Event, PointerButton, Rect};
    use eng::steps::{self, State, Step};
    let ctx = egui::Context::default();
    eng::install_fonts(&ctx);
    let look = Look::new(eng::palette(Mode::Dark, Accent::Vortia)).with_drafting();
    let step = |icon, name, detail, state| Step {
        icon,
        name,
        detail,
        state,
    };
    let items = [
        step("flow-boundary", "Geometry", "5 patches", State::Done),
        step("flow-mesh", "Mesh", "7 500 cells", State::Attention),
        step("flow-solve", "Calculation", "Step 12", State::Running),
        step("flow-contour", "Results", "", State::Waiting),
    ];
    for s in &items {
        assert!(
            nodalia_theme::icons::drafting::get(s.icon).is_some(),
            "{} is not a drafting drawing",
            s.icon
        );
    }
    for width in [1216.0, 560.0, 260.0] {
        let rect = Rect::from_min_size(pos2(8.0, 8.0), vec2(width, steps::HEIGHT));
        let frame = |events: Vec<Event>| {
            let mut picked = None;
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1300.0, 600.0))),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                picked = steps::bar(ui, &look, rect, &items, 0);
            });
            out.textures_delta.clear();
            picked
        };
        let click = |x: f32| {
            let pos = pos2(x, rect.center().y);
            let press = |pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame(vec![Event::PointerMoved(pos)]);
            frame(vec![press(true)]);
            frame(vec![press(false)])
        };
        assert_eq!(click(rect.right() - 10.0), Some(3), "{width}");
        assert_eq!(click(rect.left() + 10.0), None, "{width}: it is open");
        assert_eq!(click(rect.right() + 10.0), None, "{width}: outside");
    }
    let rect = Rect::from_min_size(pos2(8.0, 8.0), vec2(300.0, steps::HEIGHT));
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        assert_eq!(steps::bar(ui, &look, rect, &[], 0), None, "an empty bar");
    });
    out.textures_delta.clear();
}
