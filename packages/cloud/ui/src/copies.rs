// SPDX-License-Identifier: MIT
//! A small, opt-in WebDAV browser. The app owns the document codec and its save state.
//! An opened copy never acquires the remote name as a writable local path.
use egui::Ui;
use nodalia_cloud::{copies, Account, CloudPath, Entry, Error, Result};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

mod words;
mod microsoft;
mod brand;
mod surface;
#[cfg(feature="visual-fixtures")]
pub mod fixture;
mod saves;
pub use saves::{Remote, Saves};
use words::Labels;

type Import<'a> = dyn FnMut(&str, &[u8], Option<Remote>) -> std::result::Result<(), String> + 'a;
type Export<'a> = dyn FnMut(&str) -> std::result::Result<Vec<u8>, String> + 'a;

enum Mode<'a> {
    Browse,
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
    Downloaded(CloudPath),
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
    visible: bool,
    query: String,
    edit: bool,
    selected: Option<CloudPath>,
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
                if dir != self.dir { self.query.clear(); }
                self.selected=None;
                self.dir = dir;
                self.listing = Some(rows);
            }
            Ok(Reply::Ready(path, data, tag)) => self.ready = Some((path, data, tag)),
            Ok(Reply::Downloaded(path)) => self.note=format!("{} · {path}",w.saved),
            Ok(Reply::Saved(path)) => {
                self.note = format!("{} · {path}", w.saved);
                self.name.clear();
            }
            Err(Error::Conflict) => self.note = w.conflict.into(),
            Err(e) => self.note = e.to_string(),
        }
    }

    fn dialog(&mut self, ui:&Ui, id:egui::Id, ext:&str, w:&Labels, mode:&mut Mode<'_>) -> Option<Request> {
        let dialog=egui::Modal::new(id.with("selector")).frame(surface::frame(ui))
            .backdrop_color(egui::Color32::from_black_alpha(65)).show(ui.ctx(),|ui| {
                // Nested scrolling keeps actions reachable at high zoom or in a short window.
                let room = (ui.ctx().content_rect().height() - 62.).max(96.);
                ui.set_width((ui.ctx().content_rect().width() - 78.).clamp(220.,800.));
                // A modal starts with the default window height even on a large screen.
                ui.set_max_height(room);
                egui::ScrollArea::vertical().max_height(room).auto_shrink([false,true])
                    .show(ui, |ui| {
                        ui.add_enabled_ui(self.pending.is_none(), |ui| self.surface(ui,ext,w,mode)).inner
                    }).inner
            });
        if dialog.should_close() && self.pending.is_none() { self.visible=false; }
        dialog.inner
    }

    fn finish(&mut self, app:&str, mode:&mut Mode<'_>, w:&Labels) -> bool {
        let Some((path,data,tag))=self.ready.take() else { return false };
        let Some(account)=self.account.clone() else { return false };
        if copies::selected(app).as_ref()!=Some(&account) {
            *self=Self::default();
            return false;
        }
        if let Mode::Open(import,_) = mode {
            let remote=if self.edit {
                let Some(tag)=tag else { self.note=w.no_version.into(); return false };
                Some(Remote { path:path.clone(),account,tag })
            } else { None };
            match import(path.name(), &data, remote) {
                Ok(()) => { self.visible=false; return true; }
                Err(error) => self.note=error,
            }
        } else if matches!(mode,Mode::Browse) {
            // The server does not supply a local path. Never overwrite an existing destination.
            if let Some(target)=rfd::FileDialog::new().set_title(w.download).save_file() {
                if copies::selected(app).as_ref()!=Some(&account) {
                    *self=Self::default();
                    return false;
                }
                let (tx,rx)=mpsc::channel();
                self.pending=Some(rx);
                let _ = std::thread::Builder::new().name("nodalia-download".into()).spawn(move || {
                    use std::io::Write;
                    let result=std::fs::OpenOptions::new().write(true).create_new(true).open(target)
                        .and_then(|mut file| file.write_all(&data))
                        .map(|_| Reply::Downloaded(path))
                        .map_err(|e| Error::Invalid(e.to_string()));
                    let _=tx.send(result);
                });
            }
        }
        false
    }
}

fn panel(ui: &mut Ui, app: &'static str, lang: &str, ext: &str, mut mode: Mode<'_>) -> bool {
    #[cfg(feature = "visual-fixtures")]
    if fixture::show_if_installed(ui, app, ext, lang, &mode) {
        return false;
    }
    let saving = matches!(&mode, Mode::Save(_));
    let id = ui.scope_id().with(("cloud-copies", app, ext, saving));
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
    if browser.account.is_none() { return false; }
    let w = words::get(lang);
    let heading = if saving { w.save } else { w.files };
    if surface::launch(ui,heading) && !browser.visible {
        browser.visible=true;
        let dir=browser.dir.clone();
        browser.start(ui,app,Request::Browse(dir));
    }
    if !browser.visible { return false; }
    browser.poll(&w);
    if browser.finish(app,&mut mode,&w) { return true; }
    if !browser.visible { return false; }
    let next=browser.dialog(ui,id,ext,&w,&mut mode);
    if !browser.visible {
        browser.listing=None;
        browser.selected=None;
        browser.query.clear();
        browser.name.clear();
        browser.note.clear();
    } else if let Some(request)=next {
        browser.start(ui,app,request);
    }
    if browser.pending.is_some() {
        ui.ctx().request_repaint_after(Duration::from_millis(120));
    }
    false
}

pub fn browse(ui:&mut Ui,app:&'static str,language:&str) {
    panel(ui,app,language,"",Mode::Browse);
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
    import: impl FnMut(&str, &[u8], Option<Remote>) -> std::result::Result<(), String>,
) -> bool {
    open_document_with_label(ui, app, lang, ext, None, import)
}

/// Pass the host's translated action when it has its own language catalog.
pub fn open_document_with_label(
    ui: &mut Ui,
    app: &'static str,
    lang: &str,
    ext: &str,
    microsoft_label: Option<&str>,
    mut import: impl FnMut(&str, &[u8], Option<Remote>) -> std::result::Result<(), String>,
) -> bool {
    if microsoft::show(ui, app, lang, ext, false, microsoft_label, &mut |name, data, _| import(name, data, None)) {
        return true;
    }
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


/// Native Excel host. Keep Microsoft sessions and WebDAV destinations disjoint.
pub mod excel {
    pub use nodalia_microsoft::{Error, Grid, Workbook};
    pub enum Source {
        Copy,
        WebDav(super::Remote),
        Microsoft(Workbook),
    }
    pub fn open(
        ui:&mut egui::Ui, app:&'static str, lang:&str,
        mut import:impl FnMut(&str,&[u8],Source)->std::result::Result<(),String>,
    )->bool{
        if super::microsoft::show(ui,app,lang,"xlsx",true,None,&mut |name,data,book|{
            import(name,data,book.map_or(Source::Copy,Source::Microsoft))
        }) {return true;}
        super::panel(ui,app,lang,"xlsx",super::Mode::Open(&mut |name,data,remote|{
            import(name,data,remote.map_or(Source::Copy,Source::WebDav))
        },true))
    }
    pub fn message(err:Error,spanish:bool)->&'static str {super::microsoft::message(err,spanish)}
}
