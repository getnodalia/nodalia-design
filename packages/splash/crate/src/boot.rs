// SPDX-License-Identifier: MIT
use std::time::{Duration, Instant};

use crate::{Loader, Progress, Splash};

type Build<T, A> = Box<dyn FnOnce(&egui::Context, T) -> A>;

/// An eframe app that is the loading banner first and `A` afterwards.
///
/// Return it from the `eframe::run_native` creator, which must stay light: eframe shows the window
/// only after the first frame, so everything slow goes into `prepare` (its own thread) or `build`
/// (the UI thread, once the banner is on screen).
pub struct Boot<T, A> {
    stage: Stage<T, A>,
}

enum Stage<T, A> {
    Loading(Box<Loading<T, A>>),
    Ready(A),
}

struct Loading<T, A> {
    splash: Splash,
    loader: Loader<T>,
    build: Option<Build<T, A>>,
    built: Option<A>,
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
            Some(splash) => Stage::Loading(Box::new(Loading {
                splash: hold_for_pictures(splash),
                loader: Loader::spawn(ctx, prepare),
                build: Some(Box::new(build)),
                built: None,
                failed: None,
                zoom: ctx.zoom_factor(),
                created: Instant::now(),
            })),
        };
        Self { stage }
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
            match l.loader.poll() {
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
        // An app that scales its interface while it is built would make the banner jump.
        let rescaled = (ctx.zoom_factor() - l.zoom).abs() > f32::EPSILON;
        if !(rescaled || l.splash.visible_long_enough()) {
            return;
        }
        if let Some(app) = l.built.take() {
            if std::env::var_os("NODALIA_SPLASH_TIMING").is_some() {
                eprintln!(
                    "nodalia-splash: first frame {} ms after the window was created, app after {} ms",
                    first_paint.duration_since(l.created).as_millis(),
                    l.created.elapsed().as_millis()
                );
            }
            self.stage = Stage::Ready(app);
        }
    }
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
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        match &mut self.stage {
            Stage::Ready(app) => app.ui(ui, frame),
            Stage::Loading(l) => {
                let progress = l.loader.progress();
                if let Some(message) = &l.failed {
                    progress.step(0.0, message);
                }
                l.splash.ui(ui, &progress);
            }
        }
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        if let Stage::Ready(app) = &mut self.stage {
            app.raw_input_hook(ctx, raw_input);
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if let Some(app) = self.running() {
            app.save(storage);
        }
    }

    #[cfg(feature = "glow")]
    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        if let Some(app) = self.running() {
            app.on_exit(gl);
        }
    }

    #[cfg(not(feature = "glow"))]
    fn on_exit(&mut self) {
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
#[allow(clippy::unwrap_used)]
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
}
