// SPDX-License-Identifier: MIT
//! Only linked by the off-screen visual harness. No network, keychain, disk or account lookups.
use super::*;

pub fn preview(ui: &mut Ui, ext: &str) {
    let dir = CloudPath::root();
    let mut listing = Vec::new();
    let mut selected = None;
    for (name, size) in [("Diseños",0),("Referencias",0),("Cálculo de cargas.xlsx",384000),("Memoria del ala.docx",930000),
        ("Notas de vuelo.txt",351),("Perfil alar.pdf",2300000),("Revisión de diseño.pptx",4800000),
        ("Anexo de materiales.docx",420000),("Resultados del ensayo.xlsx",1040000),("Plan de pruebas.pptx",2900000),
        ("Informe de vuelo.docx",2340000),("Presupuesto.xlsx",710000),("Propuesta de ala.pptx",6400000),
        ("Datos del vuelo.docx",146000),("Tabla de masas.xlsx",132000),("Túnel de viento.pptx",4830000)] {
        let Ok(path) = dir.join(name) else { continue };
        if size!=0 && selected.is_none() && (if ext.is_empty() { name.ends_with("docx") } else { copies::supported(&path,ext) }) {
            selected=Some(path.clone());
        }
        listing.push(Entry { path, size, is_dir:size==0, modified:None, etag:None });
    }
    let mut b=Browser { visible:true, account:Some(Account::new(nodalia_cloud::Kind::WebDav,"Atlas","https://atlas.example.org/dav","atlas")), dir, listing:Some(listing), selected, ..Default::default() };
    let mut unused = |_:&str,_:&[u8],_:Option<Remote>| Ok(());
    let mut mode: Mode<'_> = if ext.is_empty() { Mode::Browse } else { Mode::Open(&mut unused,true) };
    b.dialog(ui,egui::Id::new("visual-test"),ext,&words::get("es"),&mut mode);
}
