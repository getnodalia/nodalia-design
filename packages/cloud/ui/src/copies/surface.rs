// SPDX-License-Identifier: MIT
//! Native NodUI surface. No platform window chrome or nested group borders.
use super::*;
use egui::{vec2, Align, Align2, Button, Color32 as C, FontId, Frame, Layout, Rect, RichText, Sense, Stroke};
use nodalia_theme::icons::suite;

fn colors(ui: &Ui) -> (C, C, C, C) {
    if ui.visuals().dark_mode {
        (C::from_rgb(35, 38, 48), C::from_rgb(46, 50, 64), C::from_rgb(58, 64, 98), C::from_rgb(182, 191, 255))
    } else {
        (C::WHITE, C::from_rgb(244, 246, 251), C::from_rgb(230, 235, 255), C::from_rgb(63, 79, 197))
    }
}

fn art(ui: &Ui, rect: Rect, key: &str) {
    if let Some(icon) = suite::get(key) {
        let palette = suite::Colors::new(ui.visuals().dark_mode, colors(ui).3);
        suite::paint(ui.painter(), rect, icon, suite::Finish::Color, &palette);
    }
}

// Nodalia's split n. The lower node expands into a small bank of cloud.
fn mark(ui: &mut Ui, size: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(size, size), Sense::HOVER);
    let at = |x, y| r.min + vec2(x,y) * (size / 48.0);
    let p = ui.painter();
    let ink = if ui.visuals().dark_mode { C::WHITE } else { C::from_rgb(22,28,47) };
    p.rect_filled(Rect::from_min_max(at(2.,2.),at(16.,46.)), 1, ink);
    let mut points = Vec::new();
    for i in 0..=32 {
        let t = std::f32::consts::PI * (1.0 + i as f32 / 32.0);
        points.push(at(23.0 + 14.0*t.cos(),22.0 + 14.0*t.sin()));
    }
    points.push(at(37.,25.));
    p.add(egui::Shape::line(points,Stroke::new(size * 0.29,ink)));
    for (x,y,radius,fill) in [(25.,40.,6.,[81,183,220]),(33.,37.,9.,[98,146,248]),(41.,40.,6.,[143,122,250])] {
        p.circle_filled(at(x,y),size*radius/48., C::from_rgb(fill[0],fill[1],fill[2]));
    }
}

pub(super) fn launch(ui: &mut Ui, title: &str) -> bool {
    ui.horizontal(|ui| {
        mark(ui, 21.);
        ui.add(Button::new(format!("{title} · Nodalia Cloud")).frame(false).truncate()).clicked()
    }).inner
}

fn icon_key(entry: &Entry) -> &'static str {
    if entry.is_dir { return "folder"; }
    match entry.name().rsplit('.').next().unwrap_or_default().to_ascii_lowercase().as_str() {
        "xlsx" | "ods" | "csv" => "table",
        "pptx" | "odp" => "present",
        "png" | "jpeg" | "jpg" | "svg" => "image",
        _ => "file",
    }
}

fn bytes(size: u64) -> String {
    if size < 1000 { format!("{size} B") }
    else if size < 1_000_000 { format!("{} KB", size / 1000) }
    else { format!("{:.1} MB", size as f64 / 1e6) }
}

fn row(ui: &mut Ui, entry: &Entry, active: bool) -> bool {
    let (r, hit) = ui.allocate_exact_size(vec2(ui.available_width(), 45.), Sense::click());
    hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), entry.name()));
    if ui.is_rect_visible(r) {
        let (_, hover, select, accent) = colors(ui);
        let p = ui.painter();
        if active || hit.hovered() || hit.has_focus() {
            p.rect_filled(r, 10, if active { select } else { hover });
        }
        art(ui, Rect::from_center_size(r.left_center()+vec2(25.,0.),vec2(25.,25.)), icon_key(entry));
        let color = if active { accent } else { ui.visuals().text_color() };
        let details = !entry.is_dir && r.width() > 265.;
        let clip = Rect::from_min_max(r.min, r.max - vec2(if details { 92. } else { 12. },0.));
        p.with_clip_rect(clip.intersect(ui.clip_rect())).text(r.left_center()+vec2(48.,0.),Align2::LEFT_CENTER,entry.name(),FontId::proportional(14.),color);
        if details {
            p.text(r.right_center()-vec2(14.,0.),Align2::RIGHT_CENTER,bytes(entry.size),FontId::proportional(12.),ui.visuals().weak_text_color());
        }
    }
    hit.on_hover_text(entry.name()).clicked()
}

fn primary(ui: &mut Ui, title: &str) -> bool {
    ui.add_sized([ui.available_width(),36.], Button::new(RichText::new(title).color(C::WHITE).strong())
        .fill(C::from_rgb(67,83,205)).stroke(Stroke::NONE).corner_radius(10)).clicked()
}

impl Browser {
    fn actions(&mut self, ui: &mut Ui, w: &Labels, mode: &mut Mode<'_>, ext: &str, wide: bool) -> Option<Request> {
        let entry = self.listing.as_ref()?.iter().find(|e| self.selected.as_ref()==Some(&e.path));
        if let Some(file) = entry {
            if wide {
                ui.add_space(13.);
                let (r, _) = ui.allocate_exact_size(vec2(78.,78.), Sense::HOVER);
                art(ui,r,icon_key(file));
                ui.add_space(7.);
            }
            ui.add(egui::Label::new(RichText::new(file.name()).strong()).truncate()).on_hover_text(file.name());
            if !file.is_dir {
                let kind = file.name().rsplit_once('.').map(|(_,k)| k).unwrap_or_default();
                ui.weak(format!("{}  ·  {}",kind.chars().take(10).collect::<String>().to_uppercase(),bytes(file.size)));
            }
            ui.add_space(8.);
        } else if wide {
            let (r, _) = ui.allocate_exact_size(vec2(65.,65.), Sense::HOVER);
            art(ui,r,if matches!(mode,Mode::Save(_)) { "upload" } else { "folder" });
            ui.strong(w.files);
            ui.add_space(8.);
        }
        if let Some(dir) = entry.filter(|item| item.is_dir) {
            if primary(ui,w.enter) { return Some(Request::Browse(dir.path.clone())); }
        } else if let Mode::Save(export) = mode {
            let field = ui.label(w.name);
            ui.add(egui::TextEdit::singleline(&mut self.name).char_limit(255).desired_width(ui.available_width())).labelled_by(field.id);
            let path = copies::destination(&self.dir,&self.name,ext);
            if ui.add_enabled_ui(path.is_ok(), |ui| primary(ui,w.save)).inner {
                if let Ok(path) = path {
                    if self.listing.as_ref()?.iter().any(|e| e.path == path) {
                        self.note = w.conflict.into();
                    } else {
                        match export(path.name()) {
                            Ok(data) => return Some(Request::Create(path,data)),
                            Err(e) => self.note = e,
                        }
                    }
                }
            }
        } else if let Some(file) = entry {
            if file.size > copies::MAX_BYTES as u64 {
                ui.weak("64 MB max.");
                return None;
            }
            let edit = matches!(mode,Mode::Open(_,true));
            if edit && primary(ui,w.edit) {
                self.edit = true;
                return Some(Request::Fetch(file.path.clone()));
            }
            let title = if matches!(mode,Mode::Browse) { w.download } else { w.open };
            if if edit { ui.add(Button::new(title).frame(false)).clicked() } else { primary(ui,title) } {
                self.edit = false;
                return Some(Request::Fetch(file.path.clone()));
            }
        }
        None
    }

    pub(super) fn surface(&mut self, ui: &mut Ui, ext: &str, w: &Labels, mode: &mut Mode<'_>) -> Option<Request> {
        let area = ui.ctx().content_rect().size();
        let width = (area.x - 78.).clamp(220.,800.);
        let height = (area.y - 234.).clamp(132.,365.);
        let wide = width >= 580.;
        let (_, soft, _, accent) = colors(ui);
        ui.set_width(width);
        ui.spacing_mut().item_spacing = vec2(9.,6.);
        ui.horizontal(|ui| {
            mark(ui,29.);
            ui.label(RichText::new("Nodalia").strong().size(21.));
            ui.label(RichText::new("Cloud").color(accent).size(21.));
            ui.with_layout(Layout::right_to_left(Align::Center),|ui| {
                if ui.add(Button::new(w.cancel).frame(false)).clicked() { self.visible=false; }
                if wide {
                    if let Some(a) = &self.account {
                        ui.add(egui::Label::new(RichText::new(&a.name).strong()).truncate()).on_hover_text(&a.address);
                    }
                }
            });
        });
        ui.add_space(11.);
        let mut next = None;
        ui.horizontal_wrapped(|ui| {
            if ui.add(Button::new(RichText::new(w.files).size(16.).strong()).frame(false)).clicked() {
                next = Some(Request::Browse(CloudPath::root()));
            }
            if let Some(parent) = self.dir.parent() {
                if !parent.is_root() && ui.add(Button::new("…").frame(false)).on_hover_text(parent.to_string()).clicked() {
                    next=Some(Request::Browse(parent));
                }
                ui.weak("/");
                ui.add(egui::Label::new(RichText::new(self.dir.name()).color(accent).strong()).truncate());
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(Button::new(w.refresh).frame(false)).clicked() { next=Some(Request::Browse(self.dir.clone())); }
            });
        });
        ui.add_space(4.);
        let list_width = if wide { width-240. } else { width };
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(vec2(list_width,height), Layout::top_down(Align::Min), |ui| {
                ui.set_width(list_width);
                Frame::NONE.fill(soft).corner_radius(11).inner_margin(9).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (r,_) = ui.allocate_exact_size(vec2(19.,19.),Sense::HOVER);
                        art(ui,r,"search");
                        if ui.add(egui::TextEdit::singleline(&mut self.query).char_limit(200).frame(Frame::NONE)
                            .hint_text(w.search).desired_width(ui.available_width())).accessible_name(w.search).changed() { self.selected=None; }
                    });
                });
                let q = self.query.trim().to_lowercase();
                let mut found = false;
                ui.spacing_mut().item_spacing.y=2.;
                egui::ScrollArea::vertical().max_height(height-51.).auto_shrink([false,false]).show(ui,|ui| {
                    if let Some(entries) = &self.listing {
                        for file in entries {
                            if !file.is_dir && !ext.is_empty() && !copies::supported(&file.path,ext) { continue; }
                            if !q.is_empty() && !file.name().to_lowercase().contains(&q) { continue; }
                            found=true;
                            if row(ui,file,self.selected.as_ref()==Some(&file.path)) {
                                if file.is_dir { next=Some(Request::Browse(file.path.clone())); }
                                else { self.selected=Some(file.path.clone()); }
                            }
                        }
                        if !found { ui.weak(w.empty); }
                    }
                });
            });
            if wide {
                ui.add_space(1.);
                Frame::NONE.fill(soft).corner_radius(15).inner_margin(15).show(ui,|ui| {
                    ui.set_width(190.);
                    ui.set_min_height(height-30.);
                    ui.vertical_centered(|ui| {
                        ui.add_space(6.);
                        if let Some(req)=self.actions(ui,w,mode,ext,true) { next=Some(req); }
                    });
                });
            }
        });
        if !wide {
            if let Some(req)=self.actions(ui,w,mode,ext,false) { next=Some(req); }
        }
        ui.add_space(4.);
        ui.horizontal_wrapped(|ui| {
            if self.pending.is_some() { ui.spinner(); }
            if !self.note.is_empty() { ui.label(&self.note); }
            else if let Some(a) = &self.account {
                let (r,_) = ui.allocate_exact_size(vec2(16.,16.),Sense::HOVER);
                art(ui,r,"lock");
                ui.add(egui::Label::new(RichText::new(&a.address).weak().size(12.)).truncate()).on_hover_text(&a.address);
            }
            if wide {
                ui.with_layout(Layout::right_to_left(Align::Center),|ui| {
                    ui.weak(if ext.is_empty() { "64 MB".into() } else { format!("{}  ·  64 MB",ext.to_uppercase()) });
                });
            }
        });
        next
    }
}

pub(super) fn frame(ui:&Ui) -> Frame {
    Frame::popup(ui.style()).stroke(Stroke::NONE).corner_radius(20).fill(colors(ui).0).inner_margin(22)
}
