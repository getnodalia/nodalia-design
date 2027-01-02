// SPDX-License-Identifier: MIT
//! Office-only shared link dialog. No local save path is ever assigned to a Microsoft link.
use egui::{Button, Context, Id, RichText, TextEdit, Ui};
use nodalia_microsoft::{Client, Document, Error, Format, Result, SignIn, Workbook};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc, Arc, Mutex,
};
use std::time::{Duration, Instant};
mod messages;
use messages::Text;

pub(super) fn message(err: Error, spanish: bool) -> &'static str {
    Text(spanish).error(err)
}

enum Reply {
    Signed(Client),
    Found(Document),
    Copy(String, Vec<u8>),
    Opened(String, Vec<u8>, Workbook),
}
struct Job {
    rx: mpsc::Receiver<Result<Reply>>,
    cancel: Arc<AtomicBool>,
}
impl Drop for Job {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

type Import<'a> = dyn FnMut(&str, &[u8], Option<Workbook>) -> std::result::Result<(), String> + 'a;

#[derive(Default)]
struct Dialog {
    show: bool,
    link: String,
    client: Option<Client>,
    doc: Option<Document>,
    choose_another: bool,
    pending: Option<Job>,
    note: String,
    retry: Option<(Instant, u64)>,
}

pub(super) fn show(
    ui: &mut Ui,
    app: &str,
    lang: &str,
    ext: &str,
    native: bool,
    label: Option<&str>,
    import: &mut Import<'_>,
) -> bool {
    let Some(format) = Format::from_extension(ext) else {
        return false;
    };
    let Some(id) = SignIn::configured() else {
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
    let label = label
        .unwrap_or_else(|| text.get("Microsoft 365 · Abrir enlace", "Microsoft 365 · Open link"));
    if ui.button(label).clicked() {
        dialog.show = true
    }
    if !dialog.show {
        return false;
    }
    if dialog.poll(import, text) {
        *dialog = Dialog::default();
        return true;
    }
    dialog.draw(ui, key, id, format, text, native);
    false
}

impl Dialog {
    fn start(
        &mut self,
        ctx: &Context,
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
        });
        self.note.clear();
        self.choose_another = false;
        let ctx = ctx.clone();
        let _ = std::thread::Builder::new()
            .name("nodalia-microsoft".into())
            .spawn(move || {
                let _ = tx.send(work(cancel));
                ctx.request_repaint();
            });
    }

    fn poll(&mut self, import: &mut Import<'_>, t: Text) -> bool {
        let Some(job) = self.pending.as_ref() else {
            return false;
        };
        let answer = match job.rx.try_recv() {
            Ok(answer) => answer,
            Err(mpsc::TryRecvError::Empty) => return false,
            Err(mpsc::TryRecvError::Disconnected) => Err(Error::Offline),
        };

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
            Ok(Reply::Opened(name, bytes, book)) => match import(&name, &bytes, Some(book)) {
                Ok(()) => return true,
                Err(message) => self.note = message,
            },
            Err(e) => {
                if let Error::Busy(s) = e {
                    self.retry = Some((Instant::now(), s));
                }
                self.choose_another = matches!(e, Error::AdminConsent | Error::ConsentDenied);
                self.note = t.error(e).into();
            }
        }
        false
    }

    // Entra can stop at an approval page without returning to localhost. The
    // user can end that pending sign-in without waiting for the listener timeout.
    fn stop_for_approval(&mut self, t: Text) {
        if self.client.is_none() && self.pending.take().is_some() {
            self.choose_another = true;
            self.note = t.error(Error::AdminConsent).into();
        }
    }

    fn draw(&mut self, ui: &Ui, key: Id, id: String, fmt: Format, t: Text, native: bool) {
        let mut close = false;
        let modal = egui::Modal::new(key.with("dialog"))
            .frame(super::surface::frame(ui))
            .show(ui.ctx(), |ui| {
                let room = ui.ctx().content_rect().size();
                ui.set_width((room.x - 80.).clamp(210., 500.));
                ui.set_max_height((room.y - 76.).max(96.));
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.heading("Microsoft 365");
                    ui.weak(t.get(
                        "OneDrive   /   SharePoint   ·   Piloto",
                        "OneDrive   /   SharePoint   ·   Pilot",
                    ));
                    ui.add_space(10.);
                    if let Some(doc) = &self.doc {
                        ui.strong(doc.name());
                    }
                    if let Some((at, delay)) = self.retry {
                        let seconds = delay.saturating_sub(at.elapsed().as_secs());
                        if seconds == 0 {
                            self.retry = None;
                        } else {
                            ui.label(format!(
                                "{} {seconds} s",
                                t.get("Vuelve a intentarlo en", "Retry in")
                            ));
                            ui.ctx().request_repaint_after(Duration::from_secs(1));
                        }
                    }
                    ui.add_enabled_ui(self.pending.is_none() && self.retry.is_none(), |ui| {
                        self.files(ui, t, id, fmt, native);
                    });
                    if !self.note.is_empty() {
                        ui.label(&self.note);
                    }
                    if self.pending.is_some() {
                        ui.horizontal_wrapped(|ui| {
                            ui.spinner();
                            ui.label(if self.client.is_none() {
                                t.get(
                                    "Completa el acceso en el navegador.",
                                    "Finish signing in in your browser.",
                                )
                            } else {
                                t.get("Consultando Microsoft…", "Contacting Microsoft…")
                            });
                        });
                        if self.client.is_none()
                            && ui
                                .link(t.get(
                                    "Microsoft me pide aprobación de un administrador",
                                    "Microsoft is asking for admin approval",
                                ))
                                .clicked()
                        {
                            self.stop_for_approval(t);
                        }
                        ui.ctx().request_repaint_after(Duration::from_millis(180));
                    }
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        close = ui.button(t.get("Cerrar", "Close")).clicked();
                        if self.pending.is_none() && self.client.is_some() {
                            if self.doc.is_some()
                                && ui.button(t.get("Otro enlace", "Another link")).clicked()
                            {
                                self.doc = None;
                                self.note.clear();
                            }
                            if ui
                                .button(t.get("Cambiar cuenta", "Switch account"))
                                .clicked()
                            {
                                self.doc = None;
                                self.client = None;
                                self.note.clear();
                                self.link.clear();
                            }
                        }
                    });
                });
            });
        if close || modal.should_close() {
            *self = Self::default();
        }
    }

    fn files(&mut self, ui: &mut Ui, t: Text, id: String, fmt: Format, native: bool) {
        let Some(client) = self.client.clone() else {
            ui.label(t.get(
                "Usa la cuenta que recibió el enlace. El archivo se abre directamente desde OneDrive o SharePoint.",
                "Use the account that received the link. The file opens directly from OneDrive or SharePoint.",
            ));
            ui.add_space(6.);
            ui.weak(t.get(
                "El permiso de Microsoft permite leer, crear, modificar y borrar archivos de tu cuenta. Abarca más que el documento elegido. No se solicita acceso al correo.",
                "Microsoft's permission allows reading, creating, editing and deleting files in your account. It extends beyond the selected document. No mail access is requested.",
            ));
            ui.add_space(8.);
            let action = if self.choose_another {
                t.get("Elegir otra cuenta", "Choose another account")
            } else {
                t.get("Iniciar sesión con Microsoft", "Sign in with Microsoft")
            };
            if ui
                .button(
                    RichText::new(action)
                        .strong()
                        .color(ui.visuals().hyperlink_color),
                )
                .clicked()
            {
                match SignIn::begin(id) {
                    Ok(flow) => {
                        ui.ctx()
                            .open_url(egui::OpenUrl::new_tab(flow.browser_url()));
                        self.start(ui.ctx(), move |flag| {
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
            if native && !doc.supports_workbook() {
                ui.label(t.get(
                    "Este libro está en OneDrive personal. Para guardar cambios en el original desde Celdas se necesita un XLSX de OneDrive de trabajo o estudios o de SharePoint.",
                    "This workbook is on personal OneDrive. Saving to the original from Celdas requires an XLSX in OneDrive for work or school or in SharePoint.",
                ));
            }
            if native && doc.supports_workbook() {
                ui.label(t.get("Se abrirá el XLSX completo en Celdas. Los cambios de valores se guardarán en el original compartido. Usa un libro de prueba.","Open the full XLSX in Celdas. Value changes will be saved to the shared original. Use a test workbook."));
                if ui
                    .button(
                        RichText::new(t.get(
                            "Editar en Celdas con autoguardado",
                            "Edit in Celdas with AutoSave",
                        ))
                        .strong()
                        .color(ui.visuals().hyperlink_color),
                    )
                    .clicked()
                {
                    self.start(ui.ctx(), move |cancel| {
                        let data = doc.snapshot()?;
                        if cancel.load(Ordering::Relaxed) {
                            return Err(Error::Cancelled);
                        }
                        let book = doc.workbook()?;
                        Ok(Reply::Opened(doc.name().into(), data, book))
                    });
                    return;
                }
                ui.separator();
            }
            ui.label(t.get(
                "Una copia independiente conserva intacto el original.",
                "An independent copy leaves the original intact.",
            ));
            if ui.button(t.get("Abrir una copia", "Open a copy")).clicked() {
                self.start(ui.ctx(), move |_| {
                    Ok(Reply::Copy(doc.name().into(), doc.snapshot()?))
                });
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
                self.start(ui.ctx(), move |_| {
                    client.resolve(&link, fmt).map(Reply::Found)
                });
            }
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

    #[test]
    fn approval_page_without_callback_cancels_the_listener_and_reopens_account_choice() {
        let mut dialog = pending(Err(Error::Cancelled));
        let flag = dialog.pending.as_ref().map(|j| j.cancel.clone());
        dialog.stop_for_approval(Text(true));
        assert!(flag.is_some_and(|f| f.load(Ordering::Relaxed)));
        assert!(dialog.pending.is_none() && dialog.client.is_none() && dialog.show);
        assert!(dialog.choose_another);
        assert_eq!(dialog.note, Text(true).error(Error::AdminConsent));
        assert!(!dialog.poll(&mut |_, _, _| Err("unexpected".into()), Text(true)));
    }

    #[test]
    fn denied_sign_in_never_imports_or_retries_and_can_use_a_different_account() {
        for error in [Error::AdminConsent, Error::ConsentDenied] {
            for text in [Text(true), Text(false)] {
                let mut dialog = pending(Err(error));
                let mut imported = false;
                assert!(!dialog.poll(
                    &mut |_, _, _| {
                        imported = true;
                        Ok(())
                    },
                    text
                ));
                assert!(!imported);
                assert!(dialog.pending.is_none() && dialog.retry.is_none());
                assert!(dialog.client.is_none() && dialog.doc.is_none());
                assert!(dialog.show && dialog.choose_another);
                assert_eq!(dialog.note, text.error(error));
                assert_ne!(dialog.note, text.error(Error::Permission));
            }
        }
    }

    #[test]
    fn host_can_localize_the_open_link_action() {
        let ctx = Context::default();
        let label = "Microsoft 365 · Ouvrir le lien";
        let mut frame = ctx.run_ui(egui::RawInput::default(), |ui| {
            assert!(!show(
                ui,
                "letra",
                "fr",
                "docx",
                false,
                Some(label),
                &mut |_, _, _| Ok(())
            ));
        });
        frame.textures_delta.clear();
        let painted: Vec<_> = frame
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => Some(t.galley.text()),
                _ => None,
            })
            .collect();
        assert_eq!(painted.contains(&label), SignIn::configured().is_some());
        assert!(!painted.contains(&"Microsoft 365 · Open link"));
    }
}
