// SPDX-License-Identifier: MIT
//! Per-window bindings keyed by the engine's stable document identifier.
use super::{copies, Account, CloudPath, Error, Result};
use std::collections::BTreeMap;
use std::sync::mpsc;
use std::time::Duration;

#[derive(Clone)]
pub struct Remote {
    pub(super) account: Account,
    pub(super) path: CloudPath,
    pub(super) tag: String,
}

struct Binding {
    remote: Remote,
    pending: Option<(u64, mpsc::Receiver<Result<String>>)>,
    queued: Option<(u64, Vec<u8>)>,
}

#[derive(Default)]
pub struct Saves(BTreeMap<u64, Binding>);

impl Binding {
    fn send(&mut self, ctx: &egui::Context, app: &'static str, rev: u64, data: Vec<u8>) {
        if self.pending.is_some() {
            self.queued = Some((rev, data));
            return;
        }
        let remote = self.remote.clone();
        let (tx, rx) = mpsc::channel();
        self.pending = Some((rev, rx));
        let ctx = ctx.clone();
        ctx.request_repaint();
        let _ = std::thread::Builder::new().name("nodalia-save".into()).spawn(move || {
            let result = copies::connect(app, &remote.account).and_then(|backend| {
                copies::update(backend.as_ref(), &remote.path, &remote.tag, &data)
            });
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }
}

impl Saves {
    /// For hosts which already route menu commands and shortcuts to one save handler.
    pub fn is_bound(&self, id: u64) -> bool {
        self.0.contains_key(&id)
    }

    pub fn bind(&mut self, id: u64, remote: Remote) {
        self.0.insert(id, Binding { remote, pending: None, queued: None });
    }

    pub fn retain(&mut self, mut open: impl FnMut(u64) -> bool) {
        self.0.retain(|id, _| open(*id));
    }

    /// Take only plain Save, leaving Save As, local files and unrelated tabs alone.
    pub fn shortcut(&self, ctx: &egui::Context, id: u64) -> Option<String> {
        let binding = self.0.get(&id)?;
        let pressed = ctx.input_mut(|input| {
            let m = input.modifiers;
            !m.alt && !m.shift && (m.command || m.ctrl)
                && input.consume_key(m, egui::Key::S)
        });
        pressed.then(|| binding.remote.path.name().to_owned())
    }

    pub fn save(&mut self, ctx: &egui::Context, app: &'static str, id: u64, rev: u64, bytes: Vec<u8>) {
        if let Some(binding) = self.0.get_mut(&id) {
            binding.send(ctx, app, rev, bytes);
        }
    }

    /// Return the exact acknowledged revision. Never advance on a failed or stale write.
    pub fn poll(&mut self, ctx: &egui::Context, app: &'static str, id: u64, lang: &str) -> Option<(Option<u64>, String)> {
        let binding = self.0.get_mut(&id)?;
        let (rev, rx) = binding.pending.as_ref()?;
        let rev = *rev;
        let result = match rx.try_recv() {
            Err(mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(250));
                return None;
            }
            Err(mpsc::TryRecvError::Disconnected) => Err(Error::Offline(String::new())),
            Ok(result) => result,
        };
        binding.pending = None;
        let queued = binding.queued.take();
        let (saved, message) = match result {
            Ok(tag) => {
                binding.remote.tag = tag;
                if let Some((rev, data)) = queued {
                    binding.send(ctx, app, rev, data);
                    return None;
                }
                (Some(rev), if lang == "es" { "Guardado" } else { "Saved" }.to_owned())
            }
            Err(Error::Conflict) => (None, super::words::get(lang).conflict.to_owned()),
            Err(e) => (None, e.to_string()),
        };
        Some((saved, format!("Nodalia Cloud · {} · {message}", binding.remote.path.name())))
    }
}
