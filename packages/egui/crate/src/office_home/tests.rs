use super::*;
use crate::{Accent, Mode};

const DAY: f64 = 86_400.0;

/// Three real files of today, and one that isn't there, in a folder of their own.
fn files(name: &str) -> (std::path::PathBuf, Vec<String>) {
    let dir = std::env::temp_dir().join(format!("ndl-home-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut paths = vec![dir.join("Gone.docx")];
    for file in ["Annual report.docx", "Letter.docx", "Letter.odt"] {
        let path = dir.join(file);
        std::fs::write(&path, vec![0u8; 48_000]).unwrap();
        paths.push(path);
    }
    let paths = paths.iter().map(|p| p.display().to_string()).collect();
    (dir, paths)
}

struct Page {
    ctx: egui::Context,
    state: State,
    recent: Vec<String>,
    width: f32,
    rtl: bool,
    asked: Vec<(String, bool)>,
}

impl Page {
    fn new(recent: Vec<String>, width: f32) -> Self {
        let mut page = Page {
            ctx: egui::Context::default(),
            state: State::default(),
            recent,
            width,
            rtl: false,
            asked: Vec::new(),
        };
        // The dates and sizes come from a thread.
        for _ in 0..500 {
            page.frame(vec![]);
            let known = |p: &String| page.state.facts.get(p).is_some();
            if page.recent.iter().all(known) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        page
    }

    /// One frame: what was asked for, and every control's name and place.
    fn frame(&mut self, events: Vec<egui::Event>) -> (Option<Act>, Vec<(String, Rect)>) {
        self.asked.clear();
        self.ctx.enable_accesskit();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                pos2(0.0, 0.0),
                vec2(self.width + 80.0, 1400.0),
            )),
            events,
            ..Default::default()
        };
        let look = Look::new(Mode::Light.palette_with(Accent::Letra));
        let draw = |p: &Painter, r: Rect| {
            p.rect_filled(r, 0.0, Color32::GRAY);
        };
        let starts = [
            Start {
                name: "Blank document",
                detail: "",
                draw: None,
            },
            Start {
                name: "Formal letter",
                detail: "Address, date and signature",
                draw: Some(&draw),
            },
        ];
        let home_page = Home {
            starts: &starts,
            recent: &self.recent,
            rtl: self.rtl,
            ..Home::new(words("en"), Shape::Page)
        };
        let (state, asked, width) = (&mut self.state, &mut self.asked, self.width);
        let mut act = None;
        let mut output = self.ctx.run_ui(input, |ui| {
            let at = Rect::from_min_size(pos2(40.0, 20.0), vec2(width, 1300.0));
            ui.scope_builder(UiBuilder::new().max_rect(at), |ui| {
                let shown = home(ui, &look, &home_page, state, &mut |_, path, large| {
                    asked.push((path.to_string(), large));
                    None
                });
                act = act.or(shown.act);
            });
        });
        output.textures_delta.clear();
        let update = output.platform_output.accesskit_update.unwrap();
        let named = update.nodes.iter().filter_map(|(_, node)| {
            let name = node.label().or_else(|| node.value())?.to_string();
            let b = node.bounds()?;
            Some((
                name,
                Rect::from_min_max(
                    pos2(b.x0 as f32, b.y0 as f32),
                    pos2(b.x1 as f32, b.y1 as f32),
                ),
            ))
        });
        (act, named.collect())
    }

    fn place(&mut self, name: &str) -> Rect {
        let (_, named) = self.frame(vec![]);
        // The topmost of that name: the tree's order is not the page's.
        let found = named
            .iter()
            .filter(|(n, _)| n == name)
            .min_by(|a, b| a.1.top().total_cmp(&b.1.top()));
        found
            .unwrap_or_else(|| panic!("no {name:?} in {named:?}"))
            .1
    }

    fn has(&mut self, name: &str) -> bool {
        self.frame(vec![]).1.iter().any(|(n, _)| n == name)
    }

    fn click(&mut self, name: &str) -> Option<Act> {
        let pos = self.place(name).center();
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        self.frame(vec![egui::Event::PointerMoved(pos)]);
        let down = self.frame(vec![button(true)]).0;
        down.or(self.frame(vec![button(false)]).0)
    }
}

#[test]
fn the_large_document_is_the_newest_one_still_there() {
    let (dir, recent) = files("hero");
    let w = words("en");
    let mut page = Page::new(recent.clone(), 1000.0);
    assert_eq!(
        page.click(w.open),
        Some(Act::Open(1)),
        "the gone one is skipped"
    );
    assert_eq!(page.click(w.copy), Some(Act::OpenCopy(1)));
    assert_eq!(page.click(w.templates), Some(Act::Templates));
    assert_eq!(page.click("Blank document"), Some(Act::Start(0)));
    assert_eq!(page.click("Formal letter"), Some(Act::Start(1)));
    page.frame(vec![]);
    let large: Vec<&String> = page.asked.iter().filter(|a| a.1).map(|a| &a.0).collect();
    assert_eq!(large, [&recent[1]]);
    let small: Vec<&String> = page.asked.iter().filter(|a| !a.1).map(|a| &a.0).collect();
    assert_eq!(
        small,
        [&recent[2], &recent[3]],
        "nor a picture of a file that is gone"
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn rows_open_and_their_cross_removes() {
    let (dir, recent) = files("rows");
    let mut page = Page::new(recent, 1000.0);
    assert!(!page.has("Annual report.docx"), "it is the large one");
    assert_eq!(page.click("Letter.odt"), Some(Act::Open(3)));
    assert_eq!(page.click("Gone.docx"), Some(Act::Open(0)));
    assert_eq!(page.click(words("en").remove), Some(Act::Remove(0)));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_search_and_the_period_narrow_the_list() {
    let (dir, recent) = files("search");
    let mut page = Page::new(recent, 1000.0);
    page.state.query = "  LETTER ".into();
    assert!(page.has("Letter.docx") && page.has("Letter.odt") && !page.has("Gone.docx"));
    page.state.query = "annual".into();
    assert!(
        page.has("Annual report.docx"),
        "a search finds the large one too"
    );
    page.state.query.clear();
    page.click(words("en").week);
    assert_eq!(page.state.period, Period::Week);
    assert!(page.has("Letter.docx") && !page.has("Gone.docx"));

    // Changed long ago: neither this week nor this month.
    let w = words("en");
    let home = Home {
        recent: &page.recent,
        ..Home::new(w, Shape::Page)
    };
    let count = |period, days: f64| {
        let state = State {
            period,
            ..page.state.clone()
        };
        rows(&home, &state, now() + days * DAY).len()
    };
    assert_eq!(count(Period::Week, 8.0), 0);
    assert_eq!(count(Period::Month, 8.0), 3);
    assert_eq!(count(Period::Month, 31.0), 0);
    assert_eq!(count(Period::All, 31.0), 4);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn names_drop_the_extension_unless_two_would_read_the_same() {
    let (dir, recent) = files("names");
    let page = Page::new(recent, 1000.0);
    let home = Home {
        recent: &page.recent,
        ..Home::new(words("en"), Shape::Page)
    };
    let rows = rows(&home, &page.state, now());
    let titles: Vec<&str> = rows.iter().map(|r| r.title.as_str()).collect();
    assert_eq!(
        titles,
        ["Gone", "Annual report", "Letter.docx", "Letter.odt"]
    );
    assert_eq!(
        (rows[0].when.as_str(), rows[0].gone),
        (words("en").missing, true)
    );
    assert_eq!(
        (rows[1].when.as_str(), rows[1].size.as_str()),
        ("Just now", "48 KB")
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn everything_stays_inside_the_page_at_any_width_and_direction() {
    let (dir, recent) = files("widths");
    for rtl in [false, true] {
        for width in [300.0, 480.0, 640.0, 860.0, 1500.0] {
            let mut page = Page::new(recent.clone(), width);
            page.rtl = rtl;
            let (_, named) = page.frame(vec![]);
            // The remove buttons live in the page's margin.
            let inside = Rect::from_x_y_ranges(40.0 - REMOVE..=40.0 + width + REMOVE, 0.0..=1400.0);
            for (name, at) in &named {
                assert!(
                    inside.contains_rect(*at),
                    "{name} at {at:?}, {width} wide, rtl {rtl}"
                );
            }
            assert!(named.iter().any(|(n, _)| n == words("en").open));
        }
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn each_part_starts_below_the_one_before() {
    let (dir, recent) = files("order");
    let w = words("en");
    for width in [480.0, 640.0, 860.0, 1500.0] {
        let mut page = Page::new(recent.clone(), width);
        // The page starts 20 points down.
        let tall = if width < TWO_COLUMNS {
            HERO_NARROW
        } else {
            HERO
        };
        let hero = 20.0 + tall;
        assert!(page.place(w.copy).bottom() < hero, "{width} wide");
        let chips = page.place(w.all);
        assert!(chips.top() >= hero + 20.0, "{chips:?}, {width} wide");
        let row = page
            .frame(vec![])
            .1
            .into_iter()
            .filter(|(n, _)| n.starts_with("Letter"))
            .map(|(_, r)| r.top())
            .fold(f32::MAX, f32::min);
        let search = page.place(w.search).bottom();
        assert!(row >= search.max(chips.bottom()) + 20.0, "{width} wide");
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn right_to_left_mirrors_the_page() {
    let (dir, recent) = files("mirror");
    let mut page = Page::new(recent, 1000.0);
    let ltr = page.place("Blank document");
    page.rtl = true;
    let rtl = page.place("Blank document");
    let middle = 40.0 + 500.0;
    assert!((ltr.center().x - middle + rtl.center().x - middle).abs() < 0.5);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn with_no_recent_files_the_ways_to_start_take_the_page() {
    let mut page = Page::new(vec![], 1000.0);
    assert!(!page.has(words("en").open));
    assert!(!page.has(words("en").week), "nothing to filter");
    assert_eq!(page.click("Formal letter"), Some(Act::Start(1)));
}

#[test]
fn a_folder_reads_as_the_person_knows_it() {
    assert_eq!(
        folder_words("/home/ana/Documents/Letters", "/home/ana"),
        "Documents / Letters"
    );
    assert_eq!(folder_words("/home/ana", "/home/ana"), "ana");
    assert_eq!(
        folder_words("/home/anabel/Work", "/home/ana"),
        "/home/anabel/Work"
    );
    assert_eq!(folder_words("/mnt/disk", ""), "/mnt/disk");
    assert_eq!(
        folder_words(r"C:\Users\ana\Documents", r"C:\Users\ana"),
        "Documents"
    );
    assert_eq!(stem("Report.final.docx"), "Report.final");
    assert_eq!(stem(".profile"), ".profile");
    assert_eq!(stem("Meeting 3. Notes"), "Meeting 3. Notes");
}

#[test]
fn ages_and_sizes_in_words() {
    let w = words("es");
    for (seconds, text) in [
        (-5.0, w.now.to_string()),
        (f64::NAN, w.now.to_string()),
        (12.0 * 60.0, "hace 12 min".into()),
        (1.5 * DAY, w.yesterday.to_string()),
        (3.0 * DAY, "hace 3 días".into()),
        (15.0 * DAY, "hace 2 semanas".into()),
        (800.0 * DAY, "hace 2 años".into()),
    ] {
        assert_eq!(age(w, seconds), text, "{seconds}");
    }
    assert_eq!(size_text(999, ','), "999 B");
    assert_eq!(size_text(48_200, ','), "48 KB");
    assert_eq!(size_text(1_240_000, ','), "1,2 MB");
    assert_eq!(size_text(u64::MAX, '.'), "18446744 TB");
    assert_eq!(upper_first("ándale"), "Ándale");
    assert_eq!(upper_first("გუშინ"), "გუშინ");
    assert_eq!(lower_first("Hace 2 días"), "hace 2 días");
}

#[test]
fn every_language_has_every_word() {
    assert_eq!(
        words("xx").recent,
        "Recent",
        "an unknown language reads English"
    );
    for (code, w) in LANGUAGES {
        assert!(
            words(code).recent == w.recent && words(code).open == w.open,
            "{code}"
        );
        assert!(w.edited.contains("{when}"), "{code}");
        for counted in [w.minutes, w.hours, w.days, w.weeks, w.months, w.years] {
            assert!(counted.contains("{n}"), "{code}: {counted}");
        }
        for text in [
            w.resume,
            w.open,
            w.copy,
            w.new,
            w.templates,
            w.recent,
            w.all,
            w.week,
            w.month,
            w.search,
            w.name,
            w.folder,
            w.modified,
            w.size,
            w.missing,
            w.remove,
            w.none,
            w.no_match,
            w.now,
            w.yesterday,
            w.blank,
            w.letter,
            w.report,
            w.resume_doc,
            w.budget,
            w.sales,
            w.planner,
            w.savings,
            w.pitch,
            w.lesson,
            w.briefing,
            w.field_notes,
        ] {
            assert!(!text.trim().is_empty(), "{code}");
        }
    }
}
