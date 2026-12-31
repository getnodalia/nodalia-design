// SPDX-License-Identifier: MIT
//! Only linked by the off-screen visual harness. No network, keychain, disk or account lookups.
use super::*;

fn browser(ext: &str) -> Browser {
    let dir = CloudPath::root();
    let mut listing = Vec::new();
    let mut selected = None;
    for (name, size) in [("Diseños",0),("Referencias",0),("Cálculo de cargas.xlsx",384000),("Memoria del ala.docx",930000),
        ("Ala experimental.trama",1200000),("Notas de vuelo.txt",351),("Perfil alar.pdf",2300000),("Revisión de diseño.pptx",4800000),
        ("Larguero.dxf",74000),("Sección de cola.dxf",280000),("Fuselaje.trama",810000),
        ("Resultados del túnel.pdf",1740000),("Anexo de materiales.docx",420000),("Resultados del ensayo.xlsx",1040000),("Plan de pruebas.pptx",2900000),
        ("Informe de vuelo.docx",2340000),("Presupuesto.xlsx",710000),("Propuesta de ala.pptx",6400000),
        ("Datos del vuelo.docx",146000),("Tabla de masas.xlsx",132000),("Túnel de viento.pptx",4830000)] {
        let Ok(path) = dir.join(name) else { continue };
        if size!=0 && selected.is_none() && (if ext.is_empty() { name.ends_with("docx") } else { copies::supported(&path,ext) }) {
            selected=Some(path.clone());
        }
        listing.push(Entry { path, size, is_dir:size==0, modified:None, etag:None });
    }
    listing.sort_by(|a,b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name().cmp(b.name())));
    Browser { visible:true, account:Some(Account::new(nodalia_cloud::Kind::WebDav,"Atlas","https://atlas.example.org/dav","atlas")), dir, listing:Some(listing), selected, ..Default::default() }
}

pub fn preview(ui: &mut Ui, ext: &str) {
    display(ui, ext, !matches!(ext, "pdf" | "dxf"), "es");
}

fn display(ui: &mut Ui, ext: &str, linked: bool, language: &str) {
    let mut b = browser(ext);
    let mut unused = |_:&str,_:&[u8],_:Option<Remote>| Ok(());
    let mut mode: Mode<'_> = if ext.is_empty() { Mode::Browse } else { Mode::Open(&mut unused,linked) };
    b.dialog(ui,ui.scope_id().with("cloud-visual-test"),ext,&words::get(language),&mut mode);
}

// The fixture can be armed only in an explicit test context. It has no global switch
// or environment trigger. The host still has to enter its real Open/Accounts page.
fn key(app: &str, ext: &str) -> egui::Id {
    egui::Id::unique(("nodalia-cloud-visual", app, ext))
}

pub fn install(ctx: &egui::Context, app: &str, ext: &str) {
    ctx.data_mut(|d| d.insert_temp(key(app, ext), false));
}

/// A capture must fail if the application never reached the expected picker.
pub fn rendered(ctx: &egui::Context, app: &str, ext: &str) -> bool {
    ctx.data(|d| d.get_temp::<bool>(key(app, ext)) == Some(true))
}

pub(super) fn show_if_installed(
    ui: &mut Ui, app: &str, ext: &str, language: &str, mode: &Mode<'_>,
) -> bool {
    let id = key(app, ext);
    if matches!(mode, Mode::Save(_)) || ui.ctx().data(|d| d.get_temp::<bool>(id).is_none()) {
        return false;
    }
    let linked = matches!(mode, Mode::Open(_, true));
    surface::launch(ui, words::get(language).files);
    display(ui, ext, linked, language);
    ui.ctx().data_mut(|d| d.insert_temp(id, true));
    true
}
