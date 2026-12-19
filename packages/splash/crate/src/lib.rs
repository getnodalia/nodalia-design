// SPDX-License-Identifier: MIT
//! The loading banner every Nodalia egui app shows at launch, like the splash of other
//! professional suites: the window appears at once with the app's portrait, name and a progress
//! line while the heavy work (settings, fonts, recent files, caches) runs on a worker thread, so
//! launching feels instant without giving up any loading.
//!
//! Three pieces, all free of any toolkit beyond egui:
//!
//! * [`preference`]: the "Show the loading banner" switch every app offers in Preferences. It is
//!   a marker file in the app's settings folder, so `main` can read it before the window exists.
//! * [`Loader`]: runs the preparation on a thread, reports [`Progress`] and hands the result back
//!   on the UI thread. A panic in the worker comes back as an error, never a crash.
//! * [`Splash`]: draws the banner over the window until the loader is done.
//!
//! ```no_run
//! # fn demo(ctx: &egui::Context, ui: &mut egui::Ui) {
//! use nodalia_splash::{Colors, Loader, Splash};
//!
//! let loader = Loader::spawn(ctx, |progress| {
//!     progress.step(0.3, "Reading settings");
//!     // ...heavy work that does not need the UI thread...
//!     progress.step(0.9, "Preparing the workspace");
//!     42
//! });
//! let mut splash = Splash::new("Forja", "1.0.0", Colors::dark([192, 106, 79]));
//! // every frame, until the loader answers:
//! splash.ui(ui, &loader.progress());
//! if let Some(Ok(value)) = loader.poll() {
//!     let _ = value;
//! }
//! # }
//! ```

mod loader;
pub mod preference;
mod splash;

pub use loader::{Loader, Progress};
pub use splash::{Colors, Splash, CARD_RADIUS, MIN_VISIBLE};
