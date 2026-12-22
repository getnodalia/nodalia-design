#![cfg(feature = "engineering")]

use egui::{pos2, vec2, Event, Modifiers, PointerButton, Pos2, RawInput, Rect};
use nodalia_theme::engineering::{self as eng, menu, Look, SplitTool};
use nodalia_theme::{Accent, Mode};

fn frame(ctx: &egui::Context, events: Vec<Event>, mut ui_fn: impl FnMut(&mut egui::Ui)) {
    let input = RawInput {
        events,
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 500.0))),
        ..RawInput::default()
    };
    let mut out = ctx.run_ui(input, |ui| ui_fn(ui));
    out.textures_delta.clear();
}

fn click(at: Pos2) -> Vec<Event> {
    let button = |pressed| Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    vec![Event::PointerMoved(at), button(true), button(false)]
}

fn setup() -> (egui::Context, Look) {
    let ctx = egui::Context::default();
    eng::install_fonts(&ctx);
    (ctx, Look::new(Mode::Light.palette_with(Accent::Forja)))
}

fn tool(text: &str) -> SplitTool<'_> {
    SplitTool {
        icon: "rectangle",
        text,
        menu_label: "More rectangle tools",
        active: false,
    }
}

#[test]
fn a_split_tool_is_a_run_half_over_a_menu_half() {
    let (ctx, look) = setup();
    let mut rects = (Rect::NOTHING, Rect::NOTHING);
    frame(&ctx, vec![], |ui| {
        let out = eng::ribbon_split_tool(ui, &look, &tool("Rectangle"), |_| {});
        rects = (out.run.rect, out.menu.rect);
    });
    let (run, menu) = rects;
    assert_eq!(run.left(), menu.left());
    assert_eq!(run.width(), menu.width());
    assert!((run.bottom() - menu.top()).abs() < 0.5, "the halves touch");
    assert!(
        (run.height() + menu.height() - eng::layout::TOOL.y).abs() < 0.5,
        "together they are one ribbon tool tall"
    );
    assert!(run.height() > menu.height(), "the icon half is the big one");
}

#[test]
fn the_run_half_runs_and_the_menu_half_opens_the_variants() {
    let (ctx, look) = setup();
    let (mut run, mut menu_rect) = (Rect::NOTHING, Rect::NOTHING);
    let draw = |ui: &mut egui::Ui, shown: &std::cell::Cell<u32>| {
        let out = eng::ribbon_split_tool(ui, &look, &tool("Rectangle"), |ui| {
            shown.set(shown.get() + 1);
            menu::item(ui, &look, &menu::Item::new("Polygon"));
        });
        (
            out.run.rect,
            out.menu.rect,
            out.run.clicked(),
            out.menu.clicked(),
        )
    };
    let shown = std::cell::Cell::new(0);
    frame(&ctx, vec![], |ui| {
        let r = draw(ui, &shown);
        run = r.0;
        menu_rect = r.1;
    });
    assert_eq!(
        shown.get(),
        0,
        "variants are not built while the menu is shut"
    );

    let mut hit = (false, false);
    frame(&ctx, click(run.center()), |ui| {
        let r = draw(ui, &shown);
        hit = (r.2, r.3);
    });
    assert_eq!(hit, (true, false), "the icon half runs the tool");
    assert_eq!(shown.get(), 0);

    frame(&ctx, click(menu_rect.center()), |ui| {
        let r = draw(ui, &shown);
        hit = (r.2, r.3);
    });
    assert_eq!(hit, (false, true), "the arrow half does not run it");
    frame(&ctx, vec![], |ui| {
        draw(ui, &shown);
    });
    assert!(
        shown.get() > 0,
        "the variants were built once the menu opened"
    );
}

#[test]
fn a_long_label_widens_the_split_tool_so_neighbours_do_not_overlap() {
    let (ctx, look) = setup();
    let mut widths = (0.0, 0.0);
    frame(&ctx, vec![], |ui| {
        let a = eng::ribbon_split_tool(ui, &look, &tool("Line"), |_| {});
        let b = eng::ribbon_split_tool(ui, &look, &tool("Associative array"), |_| {});
        widths = (a.run.rect.width(), b.run.rect.width());
    });
    assert_eq!(
        widths.0,
        eng::layout::TOOL.x,
        "a short label keeps the standard cell"
    );
    assert!(widths.1 > widths.0, "{} against {}", widths.1, widths.0);
}

#[test]
fn a_small_split_tool_is_a_square_and_a_narrow_arrow() {
    let (ctx, look) = setup();
    let mut rects = (Rect::NOTHING, Rect::NOTHING);
    frame(&ctx, vec![], |ui| {
        let out = eng::ribbon_small_split_tool(ui, &look, &tool("Trim"), |_| {});
        rects = (out.run.rect, out.menu.rect);
    });
    let (run, menu) = rects;
    assert_eq!(run.size(), vec2(24.0, 24.0));
    assert!((run.right() - menu.left()).abs() < 0.5, "side by side");
    assert_eq!(menu.height(), 24.0);
    assert!(menu.width() < run.width());
}

#[test]
fn a_group_caption_with_an_arrow_opens_the_more_panel() {
    let (ctx, look) = setup();
    let shown = std::cell::Cell::new(0);
    let mut caption = Rect::NOTHING;
    let mut clicked = false;
    let draw = |ui: &mut egui::Ui, caption: &mut Rect, clicked: &mut bool| {
        ui.horizontal(|ui| {
            let out = eng::ribbon_group_more(
                ui,
                &look,
                "Draw",
                "More drawing tools",
                |ui| {
                    eng::ribbon_tool(ui, &look, "line", "Line", false);
                },
                |ui| {
                    shown.set(shown.get() + 1);
                    menu::item(ui, &look, &menu::Item::new("Ray"));
                },
            );
            *caption = out.caption.rect;
            *clicked = out.caption.clicked();
        });
    };
    frame(&ctx, vec![], |ui| draw(ui, &mut caption, &mut clicked));
    assert!(caption.width() > 0.0 && caption.height() > 0.0);
    assert_eq!(shown.get(), 0, "the panel is not built while shut");
    frame(&ctx, click(caption.center()), |ui| {
        draw(ui, &mut caption, &mut clicked)
    });
    assert!(clicked);
    frame(&ctx, vec![], |ui| draw(ui, &mut caption, &mut clicked));
    assert!(shown.get() > 0, "the panel opened");
}

#[test]
fn the_group_caption_sits_under_the_tools_and_keeps_the_group_as_wide_as_ribbon_group() {
    let (ctx, look) = setup();
    let mut spans = (0.0, 0.0);
    frame(&ctx, vec![], |ui| {
        ui.horizontal(|ui| {
            let before = ui.cursor().left();
            eng::ribbon_group(ui, &look, "Draw", |ui| {
                eng::ribbon_tool(ui, &look, "line", "Line", false);
            });
            let plain = ui.cursor().left() - before;
            let before = ui.cursor().left();
            eng::ribbon_group_more(
                ui,
                &look,
                "Draw",
                "More",
                |ui| {
                    eng::ribbon_tool(ui, &look, "line", "Line", false);
                },
                |_| {},
            );
            spans = (plain, ui.cursor().left() - before);
        });
    });
    assert!(
        (spans.0 - spans.1).abs() < 16.0,
        "the arrow costs at most its own width: {spans:?}"
    );
}

/// How many shapes in the frame are inked in `ink`, the stroke or the vertices of a fill.
fn inked(out: &egui::FullOutput, ink: egui::Color32) -> usize {
    out.shapes
        .iter()
        .filter(|s| match &s.shape {
            egui::Shape::Path(p) => p.stroke.color == egui::epaint::ColorMode::Solid(ink),
            egui::Shape::LineSegment { stroke, .. } => stroke.color == ink,
            egui::Shape::Circle(c) => c.fill == ink,
            egui::Shape::Mesh(m) => m.vertices.iter().any(|v| v.color == ink),
            _ => false,
        })
        .count()
}

fn drawn(look: &Look, mut ui_fn: impl FnMut(&mut egui::Ui, &Look)) -> egui::FullOutput {
    let ctx = egui::Context::default();
    eng::install_fonts(&ctx);
    let mut out = ctx.run_ui(RawInput::default(), |ui| ui_fn(ui, look));
    out.textures_delta.clear();
    out
}

#[test]
fn a_drafting_look_colours_every_kind_of_tool_and_a_plain_one_does_not() {
    let (_, look) = setup();
    let cad = look.clone().with_drafting();
    // What the person picks is blue, a colour no flat icon has.
    let pick = eng::drafting_roles(&cad).get(nodalia_theme::icons::drafting::Role::Pick);
    type Draw = fn(&mut egui::Ui, &Look);
    let kinds: [(&str, Draw); 4] = [
        ("tool", |ui, l| {
            eng::ribbon_tool(ui, l, "rectangle", "Rectangle", false);
        }),
        ("split tool", |ui, l| {
            eng::ribbon_split_tool(ui, l, &tool("Rectangle"), |_| {});
        }),
        ("small split tool", |ui, l| {
            eng::ribbon_small_split_tool(ui, l, &tool("Rectangle"), |_| {});
        }),
        ("menu row", |ui, l| {
            menu::item(ui, l, &menu::Item::new("Rectangle").icon("rectangle"));
        }),
    ];
    for (kind, draw) in kinds {
        assert!(inked(&drawn(&cad, draw), pick) > 0, "{kind}");
        assert_eq!(inked(&drawn(&look, draw), pick), 0, "{kind}");
    }
}

#[test]
fn a_drafting_look_keeps_the_flat_icon_of_a_tool_the_set_does_not_have() {
    let (_, look) = setup();
    let cad = look.clone().with_drafting();
    assert!(nodalia_theme::icons::drafting::get("folder").is_none());
    let count = |look: &Look| {
        drawn(look, |ui, l| {
            eng::ribbon_tool(ui, l, "folder", "Open", false);
        })
        .shapes
        .len()
    };
    assert_eq!(count(&cad), count(&look));
    assert!(count(&cad) > 1);
}

#[test]
fn the_layout_of_the_ribbon_does_not_depend_on_the_icons() {
    let (_, look) = setup();
    let cad = look.clone().with_drafting();
    let size = |look: &Look| {
        let mut size = egui::Vec2::ZERO;
        drawn(look, |ui, l| {
            size = eng::ribbon_tool(ui, l, "rectangle", "Rectangle", false)
                .rect
                .size();
        });
        size
    };
    assert_eq!(size(&look), size(&cad));
}
