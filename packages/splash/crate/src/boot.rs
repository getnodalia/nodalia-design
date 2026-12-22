// SPDX-License-Identifier: MIT
use std::time::{Duration, Instant};

use crate::home::{relaunch, Home};
use crate::splash::Answer;
use crate::{Loader, Progress, Splash};

/// Frames of the app drawn behind the banner before it gives way. The first ones build shaders,
/// glyphs, layouts and textures, which would otherwise be felt on the first click.
const WARM_FRAMES: u32 = 3;
/// How long the app has to answer after taking over for the launch to count as a good one.
const HEALTHY_AFTER: Duration = Duration::from_secs(5);

type Prepare<T> = Box<dyn FnOnce(&Progress) -> T + Send>;
type Build<T, A> = Box<dyn FnOnce(&egui::Context, T) -> A>;

/// An eframe app that is the loading banner first and `A` afterwards.
///
/// Return it from the `eframe::run_native` creator, which must stay light: eframe shows the window
/// only after the first frame, so everything slow goes into `prepare` (its own thread) or `build`
/// (the UI thread, once the banner is on screen).
pub struct Boot<T, A> {
    stage: Stage<T, A>,
    /// Since when the app runs, until the launch counts as good.
    unproven: Option<(Home, Instant)>,
}

enum Stage<T, A> {
    Loading(Box<Loading<T, A>>),
    Ready(A),
}

struct Loading<T, A> {
    splash: Splash,
    /// Not started yet: the banner is asking how to open.
    waiting: Option<Prepare<T>>,
    loader: Option<Loader<T>>,
    build: Option<Build<T, A>>,
    built: Option<A>,
    warmed: u32,
    failed: Option<String>,
    zoom: f32,
    created: Instant,
}

impl<T: Send + 'static, A> Boot<T, A> {
    /// `splash` is `None` when the person switched the banner off: `prepare` and `build` then run
    /// here, before the first frame. Anything `build` needs from the `CreationContext` (storage,
    /// render state) is cloned into it.
    pub fn start(
        ctx: &egui::Context,
        splash: Option<Splash>,
        prepare: impl FnOnce(&Progress) -> T + Send + 'static,
        build: impl FnOnce(&egui::Context, T) -> A + 'static,
    ) -> Self {
        let stage = match splash {
            None => Stage::Ready(build(ctx, prepare(&Progress::detached()))),
            Some(splash) => {
                let asking = splash.home.as_ref().is_some_and(Home::begin);
                let (waiting, loader): (Option<Prepare<T>>, _) = if asking {
                    (Some(Box::new(prepare)), None)
                } else {
                    (None, Some(Loader::spawn(ctx, prepare)))
                };
                Stage::Loading(Box::new(Loading {
                    splash: hold_for_pictures(splash),
                    waiting,
                    loader,
                    build: Some(Box::new(build)),
                    built: None,
                    warmed: 0,
                    failed: None,
                    zoom: ctx.zoom_factor(),
                    created: Instant::now(),
                }))
            }
        };
        Self {
            stage,
            unproven: None,
        }
    }

    /// The app, once it is running.
    pub fn app(&mut self) -> Option<&mut A> {
        match &mut self.stage {
            Stage::Ready(app) => Some(app),
            Stage::Loading(_) => None,
        }
    }

    /// Builds the app as soon as the banner is on screen and the worker has answered, and hands
    /// over once the banner has been up long enough to read.
    fn advance(&mut self, ctx: &egui::Context) {
        let Stage::Loading(l) = &mut self.stage else {
            return;
        };
        let Some(first_paint) = l.splash.first_paint() else {
            return;
        };
        if l.build.is_some() {
            match l.loader.as_ref().and_then(Loader::poll) {
                Some(Ok(prepared)) => {
                    if let Some(build) = l.build.take() {
                        l.built = Some(build(ctx, prepared));
                    }
                }
                Some(Err(message)) => {
                    l.build = None;
                    l.failed = Some(message);
                }
                None => {}
            }
        }
        // An app that scales its interface while it is built must not make the banner jump.
        l.splash.scale = l.zoom / ctx.zoom_factor().max(0.1);
        if l.warmed < WARM_FRAMES || !l.splash.visible_long_enough() {
            return;
        }
        if let Some(app) = l.built.take() {
            let banner = first_paint.duration_since(l.created);
            if let Some(home) = l.splash.home.take() {
                home.record(l.splash.version(), banner, l.created.elapsed());
                self.unproven = Some((home, Instant::now()));
            }
            if std::env::var_os("NODALIA_SPLASH_TIMING").is_some() {
                eprintln!(
                    "nodalia-splash: first frame {} ms after the window was created, app after {} ms",
                    banner.as_millis(),
                    l.created.elapsed().as_millis()
                );
            }
            self.stage = Stage::Ready(app);
        }
    }
}

impl<T, A: eframe::App> Loading<T, A> {
    /// One frame of the banner, with the app's first frames drawn under it once it is built.
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame)
    where
        T: Send + 'static,
    {
        if self.waiting.is_some() {
            if let Some(answer) = self.splash.ask(ui) {
                self.answered(ui.ctx(), answer);
            }
            return;
        }
        let progress = self
            .loader
            .as_ref()
            .map_or_else(Progress::detached, Loader::progress);
        if let Some(message) = &self.failed {
            progress.step(0.0, message);
        }
        match &mut self.built {
            Some(app) if self.warmed < WARM_FRAMES => {
                self.warmed += 1;
                progress.step(progress.get().0.max(0.9), self.splash.texts.preparing);
                app.logic(ui.ctx(), frame);
                app.ui(ui, frame);
                // Above whatever the app opens on its own: windows, menus and tooltips.
                let id = egui::Id::unique("nodalia-splash-cover");
                let layer = egui::LayerId::new(egui::Order::Debug, id);
                let whole = ui.ctx().viewport_rect();
                let over = egui::UiBuilder::new().layer_id(layer).max_rect(whole);
                let mut cover = egui::Ui::new(ui.ctx().clone(), id, over);
                self.splash.ui(&mut cover, &progress);
            }
            _ => self.splash.ui(ui, &progress),
        }
    }

    fn answered(&mut self, ctx: &egui::Context, answer: Answer)
    where
        T: Send + 'static,
    {
        if answer == Answer::Defaults {
            let reset = self.splash.home.as_ref().map(Home::reset_settings);
            // The settings are read before the window exists, so the defaults need a fresh start.
            if matches!(reset, Some(Ok(()))) && relaunch().is_ok() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
        }
        if let Some(prepare) = self.waiting.take() {
            self.loader = Some(Loader::spawn(ctx, prepare));
        }
    }

    /// Whether this frame's clicks and keys would land on the app behind the banner.
    fn warming(&self) -> bool {
        self.built.is_some() && self.warmed < WARM_FRAMES
    }
}

/// Whether an input event comes from the person, as opposed to the window or the system.
fn is_personal(event: &egui::Event) -> bool {
    use egui::Event as E;
    !matches!(event, E::WindowFocused(_) | E::PointerGone)
}

/// `NODALIA_SPLASH_HOLD_MS=3000` keeps the banner up, for taking its picture.
fn hold_for_pictures(splash: Splash) -> Splash {
    match std::env::var("NODALIA_SPLASH_HOLD_MS").map(|ms| ms.parse::<u64>()) {
        Ok(Ok(ms)) => splash.with_min_visible(Duration::from_millis(ms.min(60_000))),
        _ => splash,
    }
}

impl<T: Send + 'static, A: eframe::App> eframe::App for Boot<T, A> {
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.advance(ctx);
        if let Stage::Ready(app) = &mut self.stage {
            app.logic(ctx, frame);
        }
        if let Some((home, since)) = &self.unproven {
            match HEALTHY_AFTER.checked_sub(since.elapsed()) {
                Some(left) if !left.is_zero() => ctx.request_repaint_after(left),
                _ => {
                    home.finished();
                    self.unproven = None;
                }
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        match &mut self.stage {
            Stage::Ready(app) => app.ui(ui, frame),
            Stage::Loading(l) => l.ui(ui, frame),
        }
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        match &mut self.stage {
            Stage::Ready(app) => app.raw_input_hook(ctx, raw_input),
            Stage::Loading(l) if l.warming() => raw_input.events.retain(|e| !is_personal(e)),
            Stage::Loading(_) => {}
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if let Some(app) = self.running() {
            app.save(storage);
        }
    }

    #[cfg(feature = "glow")]
    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        self.closed();
        if let Some(app) = self.running() {
            app.on_exit(gl);
        }
    }

    #[cfg(not(feature = "glow"))]
    fn on_exit(&mut self) {
        self.closed();
        if let Some(app) = self.running() {
            app.on_exit();
        }
    }

    fn auto_save_interval(&self) -> Duration {
        match &self.stage {
            Stage::Ready(app) => app.auto_save_interval(),
            Stage::Loading(_) => Duration::from_secs(30),
        }
    }

    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        match &self.stage {
            Stage::Ready(app) => app.clear_color(visuals),
            Stage::Loading(l) => l.splash.colors().window.to_normalized_gamma_f32(),
        }
    }

    fn persist_egui_memory(&self) -> bool {
        match &self.stage {
            Stage::Ready(app) => app.persist_egui_memory(),
            Stage::Loading(_) => false,
        }
    }
}

impl<T, A> Boot<T, A> {
    /// Closing the window, also during the banner, is not a failed launch.
    fn closed(&mut self) {
        if let Some((home, _)) = self.unproven.take() {
            home.finished();
        }
        if let Stage::Loading(l) = &self.stage {
            let open_question = l.waiting.is_some();
            if let (Some(home), None, false) = (&l.splash.home, &l.failed, open_question) {
                home.finished();
            }
        }
    }

    /// The app, also when it is built but still behind the banner, so closing the window then
    /// saves what it opened.
    fn running(&mut self) -> Option<&mut A> {
        match &mut self.stage {
            Stage::Ready(app) => Some(app),
            Stage::Loading(l) => l.built.as_mut(),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::unreachable)]
mod tests {
    use super::*;
    use crate::Colors;
    use eframe::App as _;

    struct Real(u32);
    impl eframe::App for Real {
        fn ui(&mut self, _ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
            self.0 += 1;
        }
    }

    fn frame(ctx: &egui::Context, boot: &mut Boot<u32, Real>) {
        let mut f = eframe::Frame::_new_kittest();
        boot.logic(ctx, &mut f);
        ctx.run_ui(egui::RawInput::default(), |ui| boot.ui(ui, &mut f))
            .textures_delta
            .clear();
    }

    fn splash(min: Duration) -> Splash {
        Splash::new("A", "1", Colors::dark([1, 2, 3])).with_min_visible(min)
    }

    #[test]
    fn without_a_banner_the_app_is_there_from_the_start() {
        let ctx = egui::Context::default();
        let mut boot = Boot::start(&ctx, None, |_| 7, |_, n| Real(n));
        assert_eq!(boot.app().unwrap().0, 7);
        frame(&ctx, &mut boot);
        assert_eq!(boot.app().unwrap().0, 8);
    }

    #[test]
    fn the_banner_is_drawn_first_and_then_gives_way() {
        let ctx = egui::Context::default();
        let mut boot = Boot::start(&ctx, Some(splash(Duration::ZERO)), |_| 7, |_, n| Real(n));
        std::thread::sleep(Duration::from_millis(50));
        frame(&ctx, &mut boot);
        assert!(boot.app().is_none(), "the first frame is the banner");
        for _ in 0..200 {
            frame(&ctx, &mut boot);
            if boot.app().is_some() {
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(boot.app().is_some());
    }

    #[test]
    fn the_app_is_built_behind_a_banner_that_must_stay() {
        let ctx = egui::Context::default();
        let hold = Some(splash(Duration::from_secs(3600)));
        let mut boot = Boot::start(&ctx, hold, |_| 7, |_, n| Real(n));
        for _ in 0..200 {
            frame(&ctx, &mut boot);
            if boot.running().is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(boot.running().is_some(), "built already");
        assert!(boot.app().is_none(), "but not shown yet");
    }

    #[test]
    fn a_failed_preparation_keeps_the_banner() {
        let ctx = egui::Context::default();
        #[allow(clippy::panic)]
        let mut boot: Boot<u32, Real> = Boot::start(
            &ctx,
            Some(splash(Duration::ZERO)),
            |_| panic!("boom"),
            |_, n| Real(n),
        );
        for _ in 0..40 {
            frame(&ctx, &mut boot);
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(boot.app().is_none());
    }

    fn until_built(ctx: &egui::Context, boot: &mut Boot<u32, Real>) {
        for _ in 0..200 {
            frame(ctx, boot);
            if boot.running().is_some() {
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn the_first_frames_of_the_app_are_drawn_behind_the_banner() {
        let ctx = egui::Context::default();
        let hold = Some(splash(Duration::from_secs(3600)));
        let mut boot = Boot::start(&ctx, hold, |_| 0, |_, n| Real(n));
        until_built(&ctx, &mut boot);
        for _ in 0..10 {
            frame(&ctx, &mut boot);
        }
        assert!(boot.app().is_none());
        assert_eq!(boot.running().unwrap().0, WARM_FRAMES, "warm, then idle");
    }

    #[test]
    fn input_does_not_reach_the_app_behind_the_banner() {
        let ctx = egui::Context::default();
        let hold = Some(splash(Duration::from_secs(3600)));
        let mut boot = Boot::start(&ctx, hold, |_| 0, |_, n| Real(n));
        until_built(&ctx, &mut boot);
        let events = vec![
            egui::Event::Text("a".into()),
            egui::Event::PointerMoved(egui::pos2(1.0, 1.0)),
            egui::Event::WindowFocused(true),
        ];
        let mut input = egui::RawInput {
            events,
            ..Default::default()
        };
        boot.raw_input_hook(&ctx, &mut input);
        assert_eq!(input.events, [egui::Event::WindowFocused(true)]);
    }

    fn failing_home(name: &str) -> std::path::PathBuf {
        let dir = crate::home::tests::scratch(name);
        std::fs::write(dir.join("prefs.json"), "{}").unwrap();
        std::fs::write(dir.join("start-pending"), "2").unwrap();
        dir
    }

    #[test]
    fn after_two_failed_launches_it_asks_before_preparing_anything() {
        let dir = failing_home("boot-asks");
        let ctx = egui::Context::default();
        let banner = splash(Duration::ZERO).with_home(Some(dir.clone()), &["prefs.json"], "en");
        let mut boot = Boot::start(&ctx, Some(banner), |_| 7, |_, n| Real(n));
        for _ in 0..20 {
            frame(&ctx, &mut boot);
        }
        assert!(boot.running().is_none(), "nothing is prepared yet");
        let Stage::Loading(l) = &mut boot.stage else {
            unreachable!()
        };
        l.answered(&ctx, Answer::Normally);
        until_built(&ctx, &mut boot);
        let drawn = boot.running().unwrap().0;
        assert!(
            (7..=7 + WARM_FRAMES).contains(&drawn),
            "prepared once: {drawn}"
        );
        assert!(dir.join("prefs.json").exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn closing_in_good_order_clears_the_count_and_leaves_the_time() {
        let dir = failing_home("boot-closes");
        std::fs::write(dir.join("start-pending"), "0").unwrap();
        let ctx = egui::Context::default();
        let mut banner = splash(Duration::ZERO).with_home(Some(dir.clone()), &["prefs.json"], "en");
        banner = banner.with_min_visible(Duration::ZERO);
        let mut boot = Boot::start(&ctx, Some(banner), |_| 7, |_, n| Real(n));
        until_built(&ctx, &mut boot);
        for _ in 0..10 {
            frame(&ctx, &mut boot);
        }
        assert!(boot.app().is_some());
        assert!(dir.join("start-pending").exists(), "not proven yet");
        boot.closed();
        assert!(!dir.join("start-pending").exists());
        assert_eq!(crate::start_times(&dir).len(), 1);
        let _ = std::fs::remove_dir_all(dir);
    }
}
