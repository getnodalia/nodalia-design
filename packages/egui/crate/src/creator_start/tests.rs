// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;
use crate::shell::Colors;

const SCREEN: Vec2 = Vec2::new(1440.0, 844.0);

const SHEETS: [Sheet; 4] = [
    Sheet {
        name: "HD video",
        detail: "1280 × 720",
        size: (1280, 720),
    },
    Sheet {
        name: "Full HD",
        detail: "1920 × 1080",
        size: (1920, 1080),
    },
    Sheet {
        name: "Square",
        detail: "1080 × 1080",
        size: (1080, 1080),
    },
    Sheet {
        name: "Vertical",
        detail: "1080 × 1920",
        size: (1080, 1920),
    },
];

fn style() -> Style {
    Style::new(Colors::new(true, Accent::Anima))
}

fn works(titles: &[&'static str]) -> Vec<Work<'static>> {
    titles
        .iter()
        .map(|title| Work {
            title,
            detail: "Yesterday",
            ..Work::default()
        })
        .collect()
}

/// Runs frames of a `size` screen with a click at `at`, and returns what was picked.
fn click(size: Vec2, at: egui::Pos2, home: &Home, state: &mut State) -> Option<Pick> {
    let ctx = egui::Context::default();
    let screen = Rect::from_min_size(pos2(0.0, 0.0), size);
    let button = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let frames = [
        vec![],
        vec![egui::Event::PointerMoved(at)],
        vec![button(true)],
        vec![button(false)],
    ];
    let mut picked = None;
    for (i, events) in frames.into_iter().enumerate() {
        let input = egui::RawInput {
            screen_rect: Some(screen),
            time: Some(i as f64 * 0.1),
            events,
            ..Default::default()
        };
        let out = ctx.run_ui(input, |ui| {
            if let Some(p) = view(ui, &style(), Accent::Anima, screen, home, state) {
                picked = Some(p);
            }
        });
        out.drop_without_applying_deltas();
    }
    picked
}

/// Every pick a click somewhere on the screen gives, on a coarse grid.
fn picks(size: Vec2, home: &Home, state: &State) -> Vec<Pick> {
    let mut all = Vec::new();
    let mut y = 6.0;
    while y < size.y {
        let mut x = 6.0;
        while x < size.x {
            let mut s = state.clone();
            if let Some(p) = click(size, pos2(x, y), home, &mut s) {
                if !all.contains(&p) {
                    all.push(p);
                }
            }
            x += 46.0;
        }
        y += 34.0;
    }
    all
}

fn home<'a>(shelves: &'a [Shelf<'a>]) -> Home<'a> {
    Home {
        words: words("en"),
        kind: Kind::Animation,
        sheets: &SHEETS,
        custom: true,
        shelves,
        extras: &["Sample animation"],
    }
}

#[test]
fn every_sheet_button_and_work_can_be_picked() {
    let list = works(&["Firefly", "Balloon"]);
    let shelves = [Shelf::new(&list)];
    let got = picks(SCREEN, &home(&shelves), &State::default());
    for want in [
        Pick::Sheet(0),
        Pick::Sheet(1),
        Pick::Sheet(2),
        Pick::Sheet(3),
        Pick::Custom,
        Pick::Open,
        Pick::Extra(0),
        Pick::Work { shelf: 0, index: 0 },
        Pick::Work { shelf: 0, index: 1 },
    ] {
        assert!(got.contains(&want), "{want:?} is missing from {got:?}");
    }
}

#[test]
fn the_scroll_bar_has_room_under_the_captions() {
    // More works than fit across, so the tray scrolls sideways.
    let list = works(&[
        "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight",
    ]);
    let shelves = [Shelf::new(&list)];
    let h = home(&shelves);
    let island = crate::for_egui::color(style().colors.island);
    for size in [SCREEN, vec2(900.0, 700.0), vec2(1440.0, 1200.0)] {
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(pos2(0.0, 0.0), size);
        let mut state = State::default();
        let mut tray = Rect::NOTHING;
        let mut caption = f32::MIN;
        for i in 0..3 {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                time: Some(f64::from(i) * 0.1),
                ..Default::default()
            };
            let out = ctx.run_ui(input, |ui| {
                view(ui, &style(), Accent::Anima, screen, &h, &mut state);
            });
            for clipped in &out.shapes {
                match &clipped.shape {
                    egui::Shape::Rect(r) if r.fill == island && r.rect.width() > size.x / 2.0 => {
                        tray = r.rect;
                    }
                    egui::Shape::Text(t) if t.galley.text() == "Yesterday" => {
                        caption = caption.max(t.visual_bounding_rect().bottom());
                    }
                    _ => {}
                }
            }
            out.drop_without_applying_deltas();
        }
        // The bar floats in the last 14 points of the body, which ends 6 above the tray.
        assert!(
            caption > tray.top() && caption <= tray.bottom() - 6.0 - 14.0,
            "{size:?}: captions end at {caption}, the tray at {}",
            tray.bottom()
        );
    }
}

#[test]
fn a_missing_file_is_not_opened() {
    let list = [Work {
        title: "Gone",
        detail: "Not available",
        missing: true,
        ..Work::default()
    }];
    let shelves = [Shelf::new(&list)];
    let got = picks(SCREEN, &home(&shelves), &State::default());
    assert!(
        !got.iter().any(|p| matches!(p, Pick::Work { .. })),
        "{got:?}"
    );
}

#[test]
fn a_narrow_window_wraps_the_sheets_and_keeps_them_inside() {
    let (placed, height) = arrange(&SHEETS, true, 520.0, 200.0);
    assert_eq!(placed.len(), 5);
    assert!(
        placed.iter().any(|p| p.column.top() > 0.0),
        "no second row: {placed:?}"
    );
    for p in &placed {
        assert!(p.column.left() >= 0.0 && p.column.right() <= 520.0, "{p:?}");
        assert!(p.paper.y <= p.column.height() + 0.5, "{p:?}");
    }
    assert!(height > 200.0);
}

#[test]
fn sheets_keep_their_shape_and_their_order_of_size() {
    let (placed, _) = arrange(&SHEETS, false, 2000.0, 250.0);
    for (p, s) in placed.iter().zip(&SHEETS) {
        let want = s.size.0 as f32 / s.size.1 as f32;
        assert!((p.paper.x / p.paper.y - want).abs() < 0.01, "{p:?}");
    }
    assert!(placed[0].paper.x < placed[1].paper.x);
    assert!(arrange(&[], false, 800.0, 200.0).0.is_empty());
}

#[test]
fn odd_sizes_and_empty_lists_do_not_break_it() {
    let sheets = [Sheet {
        name: "Nothing",
        detail: "",
        size: (0, 0),
    }];
    let h = Home {
        sheets: &sheets,
        custom: false,
        shelves: &[],
        extras: &[],
        ..home(&[])
    };
    for size in [vec2(1.0, 1.0), vec2(200.0, 160.0), vec2(3000.0, 2000.0)] {
        let mut state = State {
            shelf: 7,
            ..State::default()
        };
        click(size, pos2(1.0, 1.0), &h, &mut state);
        assert_eq!(state.shelf, 0);
    }
}

#[test]
fn every_language_has_words_of_its_own() {
    assert_eq!(words("es_ES").code, "es");
    assert_eq!(words("pt-PT").code, "pt-br");
    assert_eq!(words("zh_TW").code, "zh-hant");
    assert_eq!(words("sr-Latn-RS").code, "sr-latn");
    assert_eq!(words("xx").code, "en");
    for w in LANGUAGES {
        assert_eq!(words(w.code).code, w.code);
        assert!(!w.question(Kind::Video).is_empty());
        assert!(!w.mine(Kind::Photo).is_empty());
        assert_ne!(w.ages().yesterday, "", "{}", w.code);
        if w.code != "en" {
            assert_ne!(w.ages(), office_home::words("en"), "{}", w.code);
        }
    }
}

#[test]
fn words_can_be_rewritten_for_a_pseudo_locale() {
    let marked = words("en").map(|_| "x");
    assert_eq!(marked.code, "en");
    for kind in [Kind::Animation, Kind::Publication] {
        assert_eq!(marked.question(kind), "x");
        assert_eq!(marked.mine(kind), "x");
    }
    let rest = [
        marked.custom,
        marked.any_size,
        marked.open,
        marked.see_all,
        marked.see_less,
        marked.empty,
    ];
    assert_eq!(rest, ["x"; 6]);
}

#[test]
fn the_spots_name_what_a_click_there_picks() {
    let works = works(&["One", "Two"]);
    let shelves = [Shelf::new(&works)];
    let home = Home {
        words: words("en"),
        kind: Kind::Video,
        sheets: &SHEETS,
        custom: true,
        shelves: &shelves,
        extras: &["Sample film"],
    };
    let mut state = State::default();
    click(SCREEN, pos2(-1.0, -1.0), &home, &mut state);
    let spots = state.spots().to_vec();
    let mut wanted: Vec<Pick> = (0..SHEETS.len()).map(Pick::Sheet).collect();
    wanted.extend([Pick::Custom, Pick::Extra(0), Pick::Open]);
    wanted.extend((0..2).map(|index| Pick::Work { shelf: 0, index }));
    assert_eq!(spots.len(), wanted.len(), "{spots:?}");
    for pick in wanted {
        let (_, rect) = spots
            .iter()
            .find(|(p, _)| *p == pick)
            .unwrap_or_else(|| panic!("no spot for {pick:?}: {spots:?}"));
        assert_eq!(
            click(SCREEN, rect.center(), &home, &mut state),
            Some(pick),
            "a click on the spot of {pick:?}"
        );
    }
}

#[test]
fn a_missing_work_has_no_spot() {
    let list = [
        Work {
            title: "Here",
            detail: "Yesterday",
            ..Work::default()
        },
        Work {
            title: "Gone",
            detail: "Not available",
            missing: true,
            ..Work::default()
        },
    ];
    let shelves = [Shelf::new(&list)];
    let mut state = State::default();
    click(SCREEN, pos2(-1.0, -1.0), &home(&shelves), &mut state);
    let works: Vec<Pick> = state
        .spots()
        .iter()
        .map(|(p, _)| *p)
        .filter(|p| matches!(p, Pick::Work { .. }))
        .collect();
    assert_eq!(works, [Pick::Work { shelf: 0, index: 0 }]);
}

#[test]
fn an_open_context_menu_has_a_spot_per_row() {
    let list = [Work {
        title: "One",
        detail: "Yesterday",
        menu: &["Remove from Recent"],
        ..Work::default()
    }];
    let shelves = [Shelf::new(&list)];
    let home = home(&shelves);
    let mut state = State::default();
    click(SCREEN, pos2(-1.0, -1.0), &home, &mut state);
    let find = |state: &State, wanted: fn(&Pick) -> bool| {
        state
            .spots()
            .iter()
            .find(|(p, _)| wanted(p))
            .map(|(_, r)| r.center())
    };
    let card = find(&state, |p| matches!(p, Pick::Work { .. })).expect("the work has a spot");

    // The menu lives in the context, so the whole gesture runs in one.
    let ctx = egui::Context::default();
    let screen = Rect::from_min_size(pos2(0.0, 0.0), SCREEN);
    let button = |pos, button, pressed| egui::Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let mut time = 0.0;
    let mut frame = |events, state: &mut State| {
        time += 0.1;
        let input = egui::RawInput {
            screen_rect: Some(screen),
            time: Some(time),
            events,
            ..Default::default()
        };
        let mut picked = None;
        let out = ctx.run_ui(input, |ui| {
            if let Some(p) = view(ui, &style(), Accent::Anima, screen, &home, state) {
                picked = Some(p);
            }
        });
        out.drop_without_applying_deltas();
        picked
    };
    let secondary = egui::PointerButton::Secondary;
    frame(vec![], &mut state);
    frame(vec![egui::Event::PointerMoved(card)], &mut state);
    frame(vec![button(card, secondary, true)], &mut state);
    frame(vec![button(card, secondary, false)], &mut state);
    frame(vec![], &mut state);
    frame(vec![], &mut state);
    let row = find(&state, |p| matches!(p, Pick::Menu { .. })).expect("the menu row has a spot");
    let primary = egui::PointerButton::Primary;
    frame(vec![egui::Event::PointerMoved(row)], &mut state);
    frame(vec![button(row, primary, true)], &mut state);
    let picked = frame(vec![button(row, primary, false)], &mut state);
    assert_eq!(
        picked,
        Some(Pick::Menu {
            shelf: 0,
            index: 0,
            item: 0
        })
    );
}

#[test]
fn the_apps_extra_languages_have_words() {
    // What Lienzo and Pluma ship beyond the first tables.
    for code in ["az", "ca", "gu", "hi", "ta", "th", "ur"] {
        assert_eq!(words(code).code, code);
        assert_ne!(words(code).open, words("en").open, "{code}");
        assert_ne!(words(code).ages(), office_home::words("en"), "{code}");
    }
}

#[test]
fn the_trays_buttons_wrap_instead_of_leaving_a_narrow_window() {
    let list = works(&["One"]);
    let shelves = [Shelf::new(&list)];
    let home = Home {
        extras: &[
            "Open the demonstration project",
            "Import footage from a file",
            "New project",
            "New from a template",
            "Learn",
        ],
        ..home(&shelves)
    };
    for width in [1600.0, 900.0, 560.0] {
        let size = vec2(width, 900.0);
        let mut state = State::default();
        click(size, pos2(-1.0, -1.0), &home, &mut state);
        let buttons: Vec<Rect> = state
            .spots()
            .iter()
            .filter(|(p, _)| matches!(p, Pick::Open | Pick::Extra(_)))
            .map(|(_, r)| *r)
            .collect();
        assert_eq!(buttons.len(), 6, "{width}: {:?}", state.spots());
        for (i, a) in buttons.iter().enumerate() {
            assert!(a.left() >= 0.0 && a.right() <= width, "{width}: {a:?}");
            assert!(
                buttons.iter().skip(i + 1).all(|b| !a.intersects(*b)),
                "{width}: {buttons:?}"
            );
        }
        let rows = buttons.iter().any(|r| r.top() > buttons[0].bottom());
        assert_eq!(rows, width < 1600.0, "{width}: {buttons:?}");
    }
}

#[test]
fn many_sheets_stay_in_one_row_with_ones_own_size_first() {
    let many: Vec<Sheet> = (0..14).map(|i| SHEETS[i % SHEETS.len()]).collect();
    let (placed, band) = arrange(&many, true, 900.0, 250.0);
    assert_eq!(placed.len(), 15);
    assert_eq!(placed[0].sheet, None);
    assert!(placed.iter().all(|p| p.column.top() == 0.0), "one row");
    assert!(band <= 250.0 + LABEL);

    let recent = works(&["a"]);
    let shelves = [Shelf::new(&recent)];
    let home = Home {
        sheets: &many,
        ..home(&shelves)
    };
    let mut state = State::default();
    let size = vec2(1000.0, 800.0);
    click(size, pos2(1.0, 1.0), &home, &mut state);
    let spot = |want: Pick| state.spots().iter().find(|(p, _)| *p == want);
    let work = spot(Pick::Work { shelf: 0, index: 0 }).expect("the work is still on screen");
    assert!(work.1.bottom() <= size.y);
    assert!(spot(Pick::Custom).is_some());
    assert!(spot(Pick::Sheet(13)).is_none(), "scrolled out of sight");
    for (_, rect) in state.spots() {
        assert!(rect.right() <= size.x, "{rect:?}");
    }
}

#[test]
fn the_masthead_takes_only_its_own_height_and_its_sheets_can_be_picked() {
    let shelves = [Shelf::new(&[])];
    let home = home(&shelves);
    let ctx = egui::Context::default();
    let mut state = State::default();
    let mut below = 0.0;
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), SCREEN)),
        ..Default::default()
    };
    ctx.run_ui(input, |ui| {
        masthead(ui, &style(), Accent::Anima, &home, &mut state);
        below = ui.cursor().top();
    })
    .drop_without_applying_deltas();
    assert!(below < SCREEN.y * 0.6, "{below}");
    let picks: Vec<Pick> = state.spots().iter().map(|(p, _)| *p).collect();
    for want in [Pick::Sheet(0), Pick::Sheet(3), Pick::Custom] {
        assert!(picks.contains(&want), "{picks:?}");
    }
    assert!(!picks.contains(&Pick::Open), "no tray");
    for (_, rect) in state.spots() {
        assert!(rect.bottom() <= below + 0.5 && rect.right() <= SCREEN.x);
    }
}
