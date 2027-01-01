// SPDX-License-Identifier: MIT
//! Office-only shared link dialog. No local save path is ever assigned to a Microsoft link.
use egui::{Button, Context, Id, RichText, TextEdit, Ui};
use nodalia_microsoft::{Client, Document, Error, Format, Grid, Result, SignIn, Workbook};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc, Arc, Mutex,
};
use std::time::{Duration, Instant};
mod messages;
use messages::Text;

enum Reply {
    Signed(Client),
    Found(Document),
    Copy(String, Vec<u8>),
    Opened(Workbook, Grid),
    Read(Grid),
    Published(Grid),
}
struct Job {
    rx: mpsc::Receiver<Result<Reply>>,
    cancel: Arc<AtomicBool>,
    write: bool,
}
impl Drop for Job {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

struct View {
    book: Workbook,
    grid: Grid,
    sheet: usize,
    anchor: String,
    selection: Option<(String, String)>,
    draft: String,
    updated: Instant,
    paused: bool,
    stale: bool,
    focus_edit: bool,
}

#[derive(Default)]
struct Dialog {
    show: bool,
    link: String,
    client: Option<Client>,
    doc: Option<Document>,
    view: Option<View>,
    pending: Option<Job>,
    note: String,
    retry: Option<(Instant, u64)>,
}

pub(super) fn show(
    ui: &mut Ui,
    app: &str,
    lang: &str,
    ext: &str,
    import: &mut super::Import<'_>,
) -> bool {
    let (Some(format), Some(id)) = (Format::from_extension(ext), SignIn::configured()) else {
        return false;
    };
    let text = Text(lang.split(['-', '_']).next() == Some("es"));
    let key = ui.scope_id().with(("office-microsoft", app, ext));
    let state = ui.ctx().data_mut(|data| {
        data.get_temp_mut_or_insert_with::<Arc<Mutex<Dialog>>>(key, Default::default)
            .clone()
    });
    let Ok(mut dialog) = state.try_lock() else {
        return false;
    };
    if ui
        .button(text.get("Microsoft 365 · Abrir enlace", "Microsoft 365 · Open link"))
        .clicked()
    {
        dialog.show = true
    }
    if !dialog.show {
        return false;
    }
    if dialog.poll(import, text) {
        *dialog = Dialog::default();
        return true;
    }
    dialog.draw(ui, key, id, format, text);
    false
}

impl Dialog {
    fn start(
        &mut self,
        ctx: &Context,
        write: bool,
        work: impl FnOnce(Arc<AtomicBool>) -> Result<Reply> + Send + 'static,
    ) {
        if self.pending.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        self.pending = Some(Job {
            rx,
            cancel: cancel.clone(),
            write,
        });
        self.note.clear();
        let ctx = ctx.clone();
        let _ = std::thread::Builder::new()
            .name("nodalia-microsoft".into())
            .spawn(move || {
                let _ = tx.send(work(cancel));
                ctx.request_repaint();
            });
    }

    fn poll(&mut self, import: &mut super::Import<'_>, t: Text) -> bool {
        let Some(job) = self.pending.as_ref() else {
            return false;
        };
        let answer = match job.rx.try_recv() {
            Ok(answer) => answer,
            Err(mpsc::TryRecvError::Empty) => return false,
            Err(mpsc::TryRecvError::Disconnected) => Err(if job.write {
                Error::Unconfirmed
            } else {
                Error::Offline
            }),
        };
        let writing = job.write;
        self.pending = None;
        match answer {
            Ok(Reply::Signed(c)) => self.client = Some(c),
            Ok(Reply::Found(d)) => {
                self.doc = Some(d);
                self.link.clear();
            }
            Ok(Reply::Copy(name, bytes)) => match import(&name, &bytes, None) {
                Ok(()) => return true,
                Err(e) => self.note = e,
            },
            Ok(Reply::Opened(book, grid)) => {
                self.view = Some(View {
                    book,
                    grid,
                    sheet: 0,
                    anchor: "A1".into(),
                    selection: None,
                    draft: String::new(),
                    updated: Instant::now(),
                    paused: false,
                    stale: false,
                    focus_edit: false,
                })
            }
            Ok(Reply::Read(g) | Reply::Published(g)) => {
                if let Some(view) = &mut self.view {
                    view.sheet = g.sheet();
                    view.anchor = g.anchor().into();
                    view.grid = g;
                    view.updated = Instant::now();
                    view.selection = None;
                    view.draft.clear();
                    view.stale = false;
                    if writing {
                        self.note = t
                            .get("Cambio verificado en Excel.", "Change verified in Excel.")
                            .into();
                    }
                }
            }
            Err(e) => {
                if let Some(v) = &mut self.view {
                    v.paused = true;
                    v.stale = true;
                    v.sheet = v.grid.sheet();
                    v.anchor = v.grid.anchor().into();
                }
                if let Error::Busy(s) = e {
                    self.retry = Some((Instant::now(), s));
                }
                self.note = t.error(e).into();
            }
        }
        false
    }

    fn draw(&mut self, ui: &Ui, key: Id, id: String, fmt: Format, t: Text) {
        let dirty = self.view.as_ref().is_some_and(|v| v.selection.is_some());
        let writing = self.pending.as_ref().is_some_and(|p| p.write);
        let mut close = false;
        let modal = egui::Modal::new(key.with("dialog"))
            .frame(super::surface::frame(ui))
            .show(ui.ctx(), |ui| {
                let room = ui.ctx().content_rect().size();
                ui.set_width(
                    (room.x - 80.).clamp(210., if self.view.is_some() { 760. } else { 480. }),
                );
                ui.set_max_height((room.y - 76.).max(96.));
                egui::ScrollArea::vertical()
                    .max_height((room.y - 76.).max(96.))
                    .show(ui, |ui| {
                        ui.heading("Microsoft 365");
                        ui.weak(t.get(
                            "OneDrive   /   SharePoint    ·    Piloto",
                            "OneDrive   /   SharePoint    ·    Pilot",
                        ));
                        ui.add_space(10.);
                        if let Some(d) = &self.doc {
                            ui.strong(d.name());
                        }
                        if let Some((at, delay)) = self.retry {
                            let seconds = delay.saturating_sub(at.elapsed().as_secs());
                            if seconds == 0 {
                                self.retry = None
                            } else {
                                ui.label(format!(
                                    "{} {seconds} s",
                                    t.get("Vuelve a intentarlo en", "Retry in")
                                ));
                                ui.ctx().request_repaint_after(Duration::from_secs(1));
                            }
                        }
                        if !self.note.is_empty() {
                            ui.add_space(6.);
                            ui.label(&self.note);
                        }
                        ui.add_enabled_ui(self.pending.is_none() && self.retry.is_none(), |ui| {
                            if self.view.is_some() {
                                self.workbook(ui, t);
                            } else {
                                self.files(ui, t, id, fmt);
                            }
                        });
                        if self.pending.is_some() {
                            ui.horizontal_wrapped(|ui| {
                                ui.spinner();
                                ui.label(if self.client.is_none() {
                                    t.get(
                                        "Completa el acceso en el navegador.",
                                        "Finish signing in in your browser.",
                                    )
                                } else if writing {
                                    t.get("Comprobando y publicando…", "Checking and publishing…")
                                } else {
                                    t.get("Consultando Microsoft…", "Contacting Microsoft…")
                                });
                            });
                            ui.ctx().request_repaint_after(Duration::from_millis(180));
                        }
                        ui.separator();
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add_enabled(
                                    !writing && !dirty,
                                    Button::new(t.get("Cerrar", "Close")),
                                )
                                .clicked()
                            {
                                close = true;
                            }
                            if self.client.is_some() && self.pending.is_none() && !dirty {
                                if self.doc.is_some()
                                    && ui.button(t.get("Otro enlace", "Another link")).clicked()
                                {
                                    self.view = None;
                                    self.doc = None;
                                    self.note.clear();
                                }
                                if ui.button(t.get("Desconectar", "Disconnect")).clicked() {
                                    close = true;
                                }
                            }
                        });
                    });
            });
        if !dirty
            && !writing
            && !self.pending.as_ref().is_some_and(|p| p.write)
            && !self.view.as_ref().is_some_and(|v| v.selection.is_some())
            && (close || modal.should_close())
        {
            *self = Self::default();
        }
    }

    fn files(&mut self, ui: &mut Ui, t: Text, id: String, fmt: Format) {
        let Some(client) = self.client.clone() else {
            ui.label(t.get("Abre un archivo compartido sin moverlo a Nodalia Cloud. Microsoft pide permiso de lectura y escritura para resolver enlaces. No se solicita acceso al correo.",
                "Open a shared file without moving it into Nodalia Cloud. Microsoft requires file read and write permission to resolve links. Mail access is not requested."));
            ui.add_space(8.);
            if ui
                .button(
                    RichText::new(t.get("Iniciar sesión con Microsoft", "Sign in with Microsoft"))
                        .strong()
                        .color(ui.visuals().hyperlink_color),
                )
                .clicked()
            {
                match SignIn::begin(id) {
                    Ok(flow) => {
                        ui.ctx()
                            .open_url(egui::OpenUrl::new_tab(flow.browser_url()));
                        self.start(ui.ctx(), false, move |flag| {
                            flow.finish(|| flag.load(Ordering::Relaxed))
                                .map(Reply::Signed)
                        });
                    }
                    Err(e) => self.note = t.error(e).into(),
                }
            }
            return;
        };
        if let Some(doc) = self.doc.clone() {
            ui.label(t.get("Abre una copia independiente. Al guardarla, el archivo compartido se mantiene intacto.","Open a separate copy. Saving it leaves the shared file intact."));
            if ui.button(t.get("Abrir una copia", "Open a copy")).clicked() {
                self.start(ui.ctx(), false, move |_| {
                    Ok(Reply::Copy(doc.name().into(), doc.snapshot()?))
                });
            } else if doc.supports_workbook() {
                ui.separator();
                ui.label(t.get("Para cuentas educativas y de empresa. Las celdas que publiques cambiarán en el original.","For work and school accounts. Published cells change the original workbook."));
                if ui
                    .button(t.get("Trabajar en la hoja compartida", "Work in the shared sheet"))
                    .clicked()
                {
                    self.start(ui.ctx(), false, move |_| {
                        let book = doc.workbook()?;
                        let grid = book.read(0, "A1")?;
                        Ok(Reply::Opened(book, grid))
                    });
                }
            }
        } else {
            let label = ui.label(t.get("Enlace compartido", "Sharing link"));
            let edit = ui
                .add(
                    TextEdit::singleline(&mut self.link)
                        .password(true)
                        .hint_text("https://…")
                        .char_limit(8192)
                        .desired_width(f32::INFINITY),
                )
                .labelled_by(label.id);
            let submit = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if ui
                .add_enabled(
                    !self.link.trim().is_empty(),
                    Button::new(t.get("Comprobar enlace", "Check link")),
                )
                .clicked()
                || submit
            {
                let link = self.link.clone();
                self.start(ui.ctx(), false, move |_| {
                    client.resolve(&link, fmt).map(Reply::Found)
                });
            }
        }
    }
    fn workbook(&mut self, ui: &mut Ui, t: Text) {
        let Some(v) = &mut self.view else { return };
        let dirty = v.selection.is_some();
        let mut read = false;
        let mut publish = None;
        if !dirty {
            ui.horizontal_wrapped(|ui| {
                egui::ComboBox::from_id_salt("microsoft-sheet")
                    .selected_text(v.book.sheets().get(v.sheet).map_or("", |s| s.name()))
                    .show_ui(ui, |ui| {
                        for (i, s) in v.book.sheets().iter().enumerate() {
                            if ui.selectable_value(&mut v.sheet, i, s.name()).changed() {
                                read = true;
                                v.anchor = "A1".into();
                            }
                        }
                    });
                let label = ui.label(t.get("Desde", "From"));
                let field = ui
                    .add(
                        TextEdit::singleline(&mut v.anchor)
                            .desired_width(80.)
                            .char_limit(10),
                    )
                    .labelled_by(label.id);
                read |= ui.button(t.get("Actualizar", "Refresh")).clicked()
                    || (field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                ui.toggle_value(&mut v.paused, t.get("Pausar", "Pause"));
            });
        }
        let refreshing = !dirty
            && !v.paused
            && !v.stale
            && self.pending.is_none()
            && self.retry.is_none()
            && v.anchor == v.grid.anchor();
        if refreshing {
            let until = Duration::from_secs(12).saturating_sub(v.updated.elapsed());
            if until.is_zero() {
                read = true
            } else {
                ui.ctx().request_repaint_after(until)
            }
        }
        let status = if v.stale {
            t.get(
                "Datos sin verificar. Actualiza antes de continuar.",
                "Unverified data. Refresh before continuing.",
            )
        } else if refreshing {
            t.get("Actualización cada 12 s", "Refresh every 12 s")
        } else {
            t.get("Actualización en pausa", "Refresh paused")
        };
        ui.weak(status);
        if let Some((address, original)) = &v.selection {
            ui.separator();
            let name = v.book.sheets().get(v.grid.sheet()).map_or("", |s| s.name());
            let label = ui.label(format!(
                "{name}   /   {}     ·     {}  {}",
                address,
                t.get("Valor anterior", "Previous value"),
                original
            ));
            let field = ui
                .add(
                    TextEdit::singleline(&mut v.draft)
                        .desired_width(f32::INFINITY)
                        .char_limit(1024),
                )
                .labelled_by(label.id);
            if std::mem::take(&mut v.focus_edit) {
                field.request_focus();
                field.scroll_to_me(Some(egui::Align::Center));
            }
            ui.weak(t.get("Publicar modifica el original. Evita editar la misma celda que otra persona a la vez. Usa punto decimal.",
                "This changes the original cell. Avoid simultaneous edits to this cell. Use a decimal point."));
            let mut discard = false;
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(
                        !v.stale && &v.draft != original,
                        Button::new(
                            RichText::new(t.get("Publicar celda", "Publish cell"))
                                .strong()
                                .color(ui.visuals().hyperlink_color),
                        ),
                    )
                    .clicked()
                {
                    match v.grid.edit(address, &v.draft) {
                        Ok(edit) => publish = Some(edit),
                        Err(e) => self.note = t.error(e).into(),
                    }
                }
                if ui.button(t.get("Copiar valor", "Copy value")).clicked() {
                    ui.ctx().copy_text(v.draft.clone());
                }
                discard = ui
                    .button(t.get("Descartar edición", "Discard edit"))
                    .clicked();
            });
            if discard {
                v.selection = None;
                v.draft.clear();
                read = v.stale;
                self.note.clear();
            }
        } else {
            ui.weak(t.get(
                "Elige una celda para editarla. Las fórmulas se conservan en modo de lectura.",
                "Select a cell to edit it. Formulas stay read-only.",
            ));
        }
        let mut selected = None;
        // Fit six columns in a desktop window and keep them legible when scrolling on smaller screens.
        let col_width = ((ui.available_width() - 64.) / 6.).clamp(100., 128.);
        ui.add_space(6.);
        ui.add_enabled_ui(!v.stale && !read, |ui| {
            egui::ScrollArea::horizontal()
                .id_salt("microsoft-grid")
                .show(ui, |ui| {
                    egui::Grid::new("microsoft-values")
                        .striped(true)
                        .spacing([3., 2.])
                        .show(ui, |ui| {
                            ui.weak("");
                            if let Some(first) = v.grid.rows().first() {
                                for cell in first {
                                    let col = cell
                                        .address()
                                        .trim_end_matches(|c: char| c.is_ascii_digit());
                                    ui.add_sized(
                                        [col_width, 22.],
                                        egui::Label::new(RichText::new(col).strong())
                                            .halign(egui::Align::Center),
                                    );
                                }
                                ui.end_row();
                            }
                            for row in v.grid.rows() {
                                if let Some(first) = row.first() {
                                    ui.weak(
                                        first
                                            .address()
                                            .trim_start_matches(|c: char| c.is_ascii_alphabetic()),
                                    );
                                }
                                for cell in row {
                                    let active = v
                                        .selection
                                        .as_ref()
                                        .is_some_and(|(a, _)| a == cell.address());
                                    let button = Button::new(cell.display())
                                        .selected(active)
                                        .truncate()
                                        .frame(active)
                                        .sense(if dirty {
                                            egui::Sense::hover()
                                        } else {
                                            egui::Sense::click()
                                        });
                                    let click =
                                        ui.add_sized([col_width, 23.], button).on_hover_text(
                                            format!("{} · {}", cell.address(), cell.display()),
                                        );
                                    if !dirty && click.clicked() {
                                        if cell.editable() {
                                            selected = Some((cell.address().to_owned(), cell.raw()))
                                        } else {
                                            self.note = t
                                                .get(
                                                    "Esta celda se muestra en modo de lectura.",
                                                    "This cell is read-only.",
                                                )
                                                .into()
                                        }
                                    }
                                }
                                ui.end_row();
                            }
                        });
                });
        });
        if let Some((a, before)) = selected {
            v.draft = before.clone();
            v.focus_edit = true;
            v.selection = Some((a, before));
            self.note.clear();
        }
        if let Some(edit) = publish {
            self.start(ui.ctx(), true, move |_| {
                edit.publish().map(Reply::Published)
            });
        } else if read && self.pending.is_none() && self.retry.is_none() {
            let (book, sheet, anchor) = (v.book.clone(), v.sheet, v.anchor.clone());
            self.start(ui.ctx(), false, move |_| {
                book.read(sheet, &anchor).map(Reply::Read)
            });
        }
    }
}

// In-memory handoff, without a keychain, browser or tenant.
#[cfg(test)]
mod tests {
    use super::*;
    fn pending(answer: Result<Reply>) -> Dialog {
        let (tx, rx) = mpsc::channel();
        assert!(tx.send(answer).is_ok());
        Dialog {
            show: true,
            pending: Some(Job {
                rx,
                write: false,
                cancel: Arc::new(AtomicBool::new(false)),
            }),
            ..Default::default()
        }
    }

    #[test]
    fn snapshot_import_has_no_remote_save_binding() {
        for name in ["Team.docx", "Team.xlsx", "Team.pptx"] {
            let mut d = pending(Ok(Reply::Copy(name.into(), vec![1, 2])));
            let mut calls = 0;
            assert!(d.poll(
                &mut |file, bytes, remote| {
                    calls += 1;
                    assert_eq!(file, name);
                    assert_eq!(bytes, &[1, 2]);
                    assert!(remote.is_none());
                    Ok(())
                },
                Text(true)
            ));
            assert_eq!(calls, 1);
            assert!(d.pending.is_none());
        }
    }

    #[test]
    fn import_error_stays_in_the_dialog() {
        let mut d = pending(Ok(Reply::Copy("Team.docx".into(), vec![])));
        assert!(!d.poll(
            &mut |_, _, _| Err("Unsupported document".into()),
            Text(false)
        ));
        assert!(d.show);
        assert_eq!(d.note, "Unsupported document");
    }

    #[test]
    fn throttle_does_not_retry_or_import() {
        let mut d = pending(Err(Error::Busy(90)));
        let mut seen = false;
        assert!(!d.poll(
            &mut |_, _, _| {
                seen = true;
                Ok(())
            },
            Text(true)
        ));
        assert!(!seen);
        assert!(matches!(d.retry, Some((_, 90))));
        assert!(d.pending.is_none());
    }
    #[test]
    fn closing_a_sign_in_drops_its_grant() {
        let dialog = pending(Err(Error::Cancelled));
        let flag = dialog.pending.as_ref().map(|j| j.cancel.clone());
        drop(dialog);
        assert!(flag.is_some_and(|f| f.load(Ordering::Relaxed)));
    }
}
