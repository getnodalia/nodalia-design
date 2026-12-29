// SPDX-License-Identifier: MIT
//! Native, opt-in account controls shared by Nodalia desktop applications.
//! No connection or keychain access on load. The caller owns the surrounding preferences page.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo, clippy::unimplemented, clippy::unreachable)]

use egui::Ui;
use nodalia_cloud::account::AppChoice;
use nodalia_cloud::pairing::{origin, Pairing};
use nodalia_cloud::{Accounts, Error, Result};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

mod labels;
pub mod copies;
use labels::Words;

enum Step {
    Started(Pairing),
    Checked(Pairing),
    Saved,
    Cancelled,
}

struct Panel {
    address: String,
    grant: Option<Pairing>,
    task: Option<mpsc::Receiver<Result<Step>>>,
    message: Option<String>,
    list: Accounts,
    choice: AppChoice,
    refreshed: std::time::Instant,
}

impl Panel {
    fn new(app: &str) -> Self {
        Self {
            address: "https://cuenta.getnodalia.com".into(),
            grant: None,
            task: None,
            message: None,
            list: Accounts::load(),
            choice: AppChoice::load(app),
            refreshed: std::time::Instant::now(),
        }
    }

    fn launch(&mut self, ui: &Ui, work: impl FnOnce() -> Result<Step> + Send + 'static) {
        let (tx, rx) = mpsc::channel();
        let ctx = ui.ctx().clone();
        self.task = Some(rx);
        self.message = None;
        let _ = std::thread::Builder::new().name("nodalia-account".into()).spawn(move || {
            let _ = tx.send(work());
            ctx.request_repaint();
        });
        ui.ctx().request_repaint();
    }

    fn poll(&mut self, app: &str, w: &Words) -> bool {
        let Some(rx) = &self.task else { return false };
        let outcome = match rx.try_recv() {
            Ok(answer) => answer,
            Err(mpsc::TryRecvError::Empty) => return false,
            Err(mpsc::TryRecvError::Disconnected) => Err(Error::Offline(String::new())),
        };
        self.task = None;
        match outcome {
            Ok(Step::Started(grant)) => self.grant = Some(grant),
            Ok(Step::Checked(grant)) => {
                if grant.approved().is_none() {
                    self.message = Some(w.prompt.into());
                }
                self.grant = Some(grant);
            }
            Ok(Step::Saved) => {
                self.list = Accounts::load();
                self.choice = AppChoice::load(app);
                self.message = Some(w.success.into());
                return true;
            }
            Ok(Step::Cancelled) => self.message = None,
            Err(error) => {
                self.message = Some(w.failure.replace("{detail}", &error.to_string()));
            }
        }
        false
    }

    fn custom_choice(&mut self, ui: &mut Ui, app: &str, w: &Words) {
        let mut choice = self.choice.clone();
        let text = match self.list.resolve(&choice) {
            Some(account) if choice == AppChoice::Shared => format!("{} · {}", w.shared, account.name),
            Some(account) => account.name.clone(),
            None => w.offline.to_string(),
        };
        egui::ComboBox::from_id_salt(("cloud-account", app))
            .selected_text(text)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut choice, AppChoice::None, w.offline);
                ui.selectable_value(&mut choice, AppChoice::Shared, w.shared);
                for account in &self.list.accounts {
                    let title = format!("{} · {}", account.name, account.address);
                    ui.selectable_value(&mut choice, AppChoice::Account(account.id.clone()), title);
                }
            });
        if choice != self.choice {
            match choice.save(app) {
                Ok(()) => self.choice = choice,
                Err(error) => self.message = Some(w.failure.replace("{detail}", &error.to_string())),
            }
        }
    }

    fn show(&mut self, ui: &mut Ui, app: &'static str, w: &Words) -> bool {
        let saved = self.poll(app, w);
        if self.task.is_some() {
            ui.spinner();
            ui.ctx().request_repaint_after(Duration::from_millis(250));
            return saved;
        }
        // Pick up removals and default changes made in other running apps.
        if self.refreshed.elapsed() >= Duration::from_secs(2) {
            self.list = Accounts::load();
            self.choice = AppChoice::load(app);
            self.refreshed = std::time::Instant::now();
        }
        if app != "launcher" {
            self.custom_choice(ui, app, w);
        }
        if let Some(account) = self.list.resolve(&self.choice) {
            if account.user.starts_with("d_") && account.address.ends_with("/dav") {
                if let Ok(base) = origin(&account.address) {
                    ui.horizontal_wrapped(|ui| {
                        destination(ui, w.files, &format!("{base}/cuenta/#archivos"));
                        ui.weak(base);
                    });
                }
            }
        }
        if let Some(grant) = &self.grant {
            let approved = grant.approved().is_some();
            let expired = grant.expired();
            if expired {
                ui.label(w.expired);
            } else if let Some(name) = grant.approved() {
                ui.label(format!("{} · {name}", self.address));
            } else {
                ui.label(w.prompt);
                ui.monospace(grant.code());
                destination(ui, w.open, &grant.url());
                ui.ctx().request_repaint_after(Duration::from_secs(1));
            }
            let mut go = false;
            let mut cancel = false;
            ui.horizontal_wrapped(|ui| {
                if !expired {
                    go = ui.button(if approved { w.save } else { w.next }).clicked();
                }
                cancel = ui.button(w.cancel).clicked();
            });
            if go || cancel {
                if let Some(mut pending) = self.grant.take() {
                    self.launch(ui, move || {
                        if cancel {
                            let _ = pending.cancel();
                            return Ok(Step::Cancelled);
                        }
                        if approved {
                            pending.finish()?;
                            Ok(Step::Saved)
                        } else {
                            pending.check()?;
                            Ok(Step::Checked(pending))
                        }
                    });
                }
            }
        } else {
            let label = ui.label(w.server);
            ui.add(egui::TextEdit::singleline(&mut self.address).char_limit(320))
                .labelled_by(label.id);
            let base = origin(&self.address);
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(base.is_ok(), egui::Button::new(w.sign_in)).clicked() {
                    let address = self.address.clone();
                    self.launch(ui, move || Pairing::begin(&address, app).map(Step::Started));
                }
                if let Ok(base) = &base {
                    destination(ui, w.create, &format!("{base}/cuenta/#crear"));
                }
            });
        }
        if let Some(message) = &self.message {
            ui.label(message);
        }
        saved
    }
}

// Plain HTTP is only accepted for loopback. Keep that URL selectable for manual opening.
fn destination(ui: &mut Ui, label: &str, url: &str) {
    if url.starts_with("https://") {
        ui.hyperlink_to(label, url);
    } else {
        ui.label(label);
        ui.monospace(url);
    }
}

/// Show the same collapsed panel in each app. Returns true after an account is linked.
pub fn preferences(ui: &mut Ui, app: &'static str, language: &str) -> bool {
    preferences_with_catalog(ui, app, language, |source| source)
}

/// The host may have its own terminology, translation packs or pseudo-locale.
/// Keep the suite translation if its catalog does not have this heading.
pub fn preferences_with_catalog(
    ui: &mut Ui,
    app: &'static str,
    language: &str,
    translate: fn(&'static str) -> &'static str,
) -> bool {
    let mut changed = false;
    let words = labels::with_catalog(language, translate);
    let source = "Account · Nodalia Cloud";
    let translated = translate(source);
    let title = if translated == source {
        format!("{} · Nodalia Cloud", words.account)
    } else {
        translated.to_string()
    };
    copies::browse(ui,app,language);
    ui.collapsing(title, |ui| {
        let id = ui.scope_id().with(("account", app));
        let handle = ui.ctx().data_mut(|data| {
            data.get_temp_mut_or_insert_with::<Arc<Mutex<Panel>>>(id, || {
                Arc::new(Mutex::new(Panel::new(app)))
            }).clone()
        });
        if let Ok(mut panel) = handle.try_lock() {
            changed = panel.show(ui, app, &words);
        };
    });
    changed
}
