// SPDX-License-Identifier: MIT
//! A small, opt-in WebDAV browser. The app owns the document codec and its save state.
//! An opened copy never acquires the remote name as a writable local path.
use egui::Ui;
use nodalia_cloud::{copies, Account, CloudPath, Entry, Error, Result};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

mod words;
mod saves;
pub use saves::{Remote, Saves};
use words::Labels;

type Import<'a> = dyn FnMut(&str, &[u8], Option<Remote>) -> std::result::Result<(), String> + 'a;
type Export<'a> = dyn FnMut(&str) -> std::result::Result<Vec<u8>, String> + 'a;

enum Mode<'a> {
    Open(&'a mut Import<'a>, bool),
    Save(&'a mut Export<'a>),
}

enum Request {
    Browse(CloudPath),
    Fetch(CloudPath),
    Create(CloudPath, Vec<u8>),
}

enum Reply {
    Listed(CloudPath, Vec<Entry>),
    Ready(CloudPath, Vec<u8>, Option<String>),
    Saved(CloudPath),
}

fn perform(app: &str, account: Account, request: Request) -> Result<Reply> {
    let backend = copies::connect(app, &account)?;
    match request {
        Request::Browse(dir) => {
            let mut rows = backend.list(&dir)?;
            rows.retain(|entry| entry.path.parent().as_ref() == Some(&dir));
            rows.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name().cmp(b.name())));
            Ok(Reply::Listed(dir, rows))
        }
        Request::Fetch(path) => {
            let (data, tag) = copies::download_version(backend.as_ref(), &path)?;
            Ok(Reply::Ready(path, data, tag))
        }
        Request::Create(path, data) => {
            copies::upload_new(backend.as_ref(), &path, &data)?;
            Ok(Reply::Saved(path))
        }
    }
}

#[derive(Default)]
struct Browser {
    account: Option<Account>,
    checked: Option<Instant>,
    dir: CloudPath,
    listing: Option<Vec<Entry>>,
    name: String,
    note: String,
    ready: Option<(CloudPath, Vec<u8>, Option<String>)>,
    pending: Option<mpsc::Receiver<Result<Reply>>>,
}

impl Browser {
    fn start(&mut self, ui: &Ui, app: &'static str, request: Request) {
        let Some(account) = self.account.clone() else { return };
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        self.note.clear();
        let ctx = ui.ctx().clone();
        let _ = std::thread::Builder::new().name("nodalia-copy".into()).spawn(move || {
            let _ = tx.send(perform(app, account, request));
            ctx.request_repaint();
        });
        ui.ctx().request_repaint();
    }

    fn poll(&mut self, w: &Labels) {
        let Some(rx) = &self.pending else { return };
        let result = match rx.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => Err(Error::Offline(String::new())),
            Ok(result) => result,
        };
        self.pending = None;
        match result {
            Ok(Reply::Listed(dir, rows)) => {
                self.dir = dir;
                self.listing = Some(rows);
            }
            Ok(Reply::Ready(path, data, tag)) => self.ready = Some((path, data, tag)),
            Ok(Reply::Saved(path)) => {
                self.note = format!("{} · {path}", w.saved);
                self.name.clear();
            }
            Err(Error::Conflict) => self.note = w.conflict.into(),
            Err(e) => self.note = e.to_string(),
        }
    }

    fn show(&mut self, ui: &mut Ui, app: &'static str, ext: &str, w: &Labels, mode: Mode<'_>) -> bool {
        self.poll(w);
        let Some(account) = &self.account else { return false };
        ui.weak(format!("{} · {}", account.name, account.address));
        ui.label(self.dir.to_string());
        if self.pending.is_some() {
            ui.spinner();
            ui.ctx().request_repaint_after(Duration::from_millis(250));
            return false;
        }
        if !self.note.is_empty() {
            ui.label(&self.note);
        }
        if let Some((path, data, tag)) = &self.ready {
            ui.label(path.name());
            let edit = matches!(&mode, Mode::Open(_, true)) && tag.is_some() && ui.button(w.edit).clicked();
            if edit || ui.button(w.open).clicked() {
                if copies::selected(app).as_ref() != Some(account) {
                    *self = Self::default();
                    return false;
                }
                if let Mode::Open(import, _) = mode {
                    let remote = tag.as_ref().filter(|_| edit).map(|mark| Remote {
                        path: path.clone(), account: account.clone(), tag: mark.clone(),
                    });
                    let result = import(path.name(), data, remote);
                    self.ready = None;
                    self.listing = None;
                    match result {
                        Ok(()) => return true,
                        Err(error) => self.note = error,
                    }
                }
            } else if ui.button(w.cancel).clicked() {
                self.ready = None;
            }
            return false;
        }
        let mut next = None;
        ui.horizontal_wrapped(|ui| {
            if let Some(parent) = self.dir.parent() {
                if ui.button("↑ ..").clicked() {
                    next = Some(Request::Browse(parent));
                }
            }
            if ui.button(w.refresh).clicked() {
                next = Some(Request::Browse(self.dir.clone()));
            }
        });
        let Some(entries) = &self.listing else {
            if self.note.is_empty() || next.is_some() {
                self.start(ui, app, Request::Browse(self.dir.clone()));
            }
            return false;
        };
        let saving = matches!(&mode, Mode::Save(_));
        let mut found = false;
        egui::ScrollArea::vertical().max_height(170.0).show(ui, |ui| {
            for entry in entries {
                if entry.is_dir {
                    found = true;
                    if ui.link(format!("{}/", entry.name())).clicked() {
                        next = Some(Request::Browse(entry.path.clone()));
                    }
                } else if copies::supported(&entry.path, ext) {
                    found = true;
                    if saving {
                        ui.weak(entry.name());
                    } else if ui.add_enabled(entry.size <= copies::MAX_BYTES as u64, egui::Button::new(entry.name())).clicked() {
                        next = Some(Request::Fetch(entry.path.clone()));
                    }
                }
            }
            if !found {
                ui.weak(w.empty);
            }
        });
        if let Mode::Save(export) = mode {
            let field = ui.label(format!("{} (.{ext})", w.name));
            ui.add(egui::TextEdit::singleline(&mut self.name).char_limit(255)).labelled_by(field.id);
            let path = copies::destination(&self.dir, &self.name, ext);
            if ui.add_enabled(path.is_ok(), egui::Button::new(w.save)).clicked() {
                if let Ok(path) = path {
                    if entries.iter().any(|entry| entry.path == path) {
                        self.note = w.conflict.into();
                    } else {
                        match export(path.name()) {
                            Ok(data) => next = Some(Request::Create(path, data)),
                            Err(error) => self.note = error,
                        }
                    }
                    ui.ctx().request_repaint();
                }
            }
        }
        ui.weak(format!(".{ext} · 64 MB"));
        if let Some(action) = next {
            self.start(ui, app, action);
        }
        false
    }
}

fn panel(ui: &mut Ui, app: &'static str, lang: &str, ext: &str, mode: Mode<'_>) -> bool {
    let saving = matches!(&mode, Mode::Save(_));
    let id = ui.id().with(("cloud-copies", app, saving));
    let state = ui.ctx().data_mut(|data| {
        data.get_temp_mut_or_insert_with::<Arc<Mutex<Browser>>>(id, || {
            Arc::new(Mutex::new(Browser::default()))
        }).clone()
    });
    let Ok(mut browser) = state.try_lock() else { return false };
    if browser.checked.is_none_or(|t| t.elapsed() >= Duration::from_secs(2)) {
        let account = copies::selected(app);
        if account != browser.account {
            *browser = Browser { account, ..Browser::default() };
        }
        browser.checked = Some(Instant::now());
    }
    let Some(account) = &browser.account else { return false };
    let w = words::get(lang);
    let heading = if saving { w.save } else { w.open };
    egui::CollapsingHeader::new(format!("{heading} · Nodalia Cloud"))
        .id_salt(id.with(&account.id))
        .show(ui, |ui| browser.show(ui, app, ext, &w, mode))
        .body_returned
        .unwrap_or(false)
}

pub fn open_copy(
    ui: &mut Ui,
    app: &'static str,
    lang: &str,
    ext: &str,
    mut import: impl FnMut(&str, &[u8]) -> std::result::Result<(), String>,
) -> bool {
    panel(ui, app, lang, ext, Mode::Open(&mut |name, bytes, _| import(name, bytes), false))
}

pub fn open_document(
    ui: &mut Ui,
    app: &'static str,
    lang: &str,
    ext: &str,
    mut import: impl FnMut(&str, &[u8], Option<Remote>) -> std::result::Result<(), String>,
) -> bool {
    panel(ui, app, lang, ext, Mode::Open(&mut import, true))
}

pub fn save_copy(
    ui: &mut Ui,
    app: &'static str,
    lang: &str,
    ext: &str,
    mut export: impl FnMut(&str) -> std::result::Result<Vec<u8>, String>,
) {
    panel(ui, app, lang, ext, Mode::Save(&mut export));
}
