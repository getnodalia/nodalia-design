//! The choice of the app's own icon, for an app's Preferences (feature `app-icon`).

use std::path::PathBuf;
use std::rc::Rc;

use gtk::gdk;
use gtk::glib;
use gtk::prelude::*;
use nodalia_app_icon::{preference, show_in_system, texts, AppIcon, Style};

/// The side of each drawing, in points.
const TILE: i32 = 64;

/// The three icons of an app side by side, for a page of its Preferences.
///
/// It reads the choice from `dir`, the app's settings folder, saves it there and shows it in the
/// dock and the app menu as far as the system allows. At every start the app calls
/// [`show_in_system`] with [`preference::style`] of the same folder. With no folder the choice
/// lasts until the app closes. `language` is a code such as `es`.
pub fn app_icon_picker(
    icon: &'static AppIcon,
    dir: Option<PathBuf>,
    language: &str,
) -> gtk::Widget {
    let words = texts(language);
    let options = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    options.set_halign(gtk::Align::Start);
    let note = gtk::Label::builder()
        .xalign(0.0)
        .wrap(true)
        .visible(false)
        .css_classes(["caption"])
        .build();
    let current = preference::style(dir.as_deref());
    describe(&note, &words, current, false);
    let dir = Rc::new(dir);
    let mut first: Option<gtk::ToggleButton> = None;
    for style in Style::ALL {
        let option = option(icon, style, words.style(style));
        option.set_group(first.as_ref());
        option.set_active(style == current);
        // Connected after the first state is set: opening Preferences is not a choice.
        let (dir, note) = (dir.clone(), note.clone());
        option.connect_toggled(move |option| {
            if !option.is_active() {
                return;
            }
            let saved = match dir.as_deref() {
                Some(dir) => preference::set_style(dir, style),
                None => Ok(()),
            };
            let shown = show_in_system(icon, style);
            describe(&note, &words, style, saved.is_err() || shown.is_err());
        });
        options.append(&option);
        first.get_or_insert(option);
    }
    let column = gtk::Box::new(gtk::Orientation::Vertical, 8);
    column.append(&options);
    column.append(&note);
    column.upcast()
}

fn option(icon: &AppIcon, style: Style, name: &str) -> gtk::ToggleButton {
    let picture = gtk::Picture::new();
    // Twice the points, so it is sharp on a dense screen.
    if let Some(pixels) = icon.pixels(style, TILE as usize * 2) {
        let side = pixels.side as i32;
        let bytes = glib::Bytes::from_owned(pixels.rgba);
        let format = gdk::MemoryFormat::R8g8b8a8;
        let texture = gdk::MemoryTexture::new(side, side, format, &bytes, pixels.side * 4);
        picture.set_paintable(Some(&texture));
    }
    picture.set_can_shrink(true);
    picture.set_size_request(TILE, TILE);
    // The ring of the chosen one goes around this box.
    let tile = gtk::Box::new(gtk::Orientation::Vertical, 0);
    tile.add_css_class("ndl-app-icon-tile");
    tile.set_halign(gtk::Align::Center);
    tile.append(&picture);
    let body = gtk::Box::new(gtk::Orientation::Vertical, 6);
    body.append(&tile);
    body.append(&gtk::Label::new(Some(name)));
    let option = gtk::ToggleButton::new();
    option.set_child(Some(&body));
    option.add_css_class("ndl-app-icon");
    option.update_property(&[gtk::accessible::Property::Label(name)]);
    option
}

/// Says when something failed or when the choice does not reach the closed app.
fn describe(note: &gtk::Label, words: &nodalia_app_icon::Texts, style: Style, failed: bool) {
    let partial = cfg!(any(target_os = "macos", windows)) && style != Style::default();
    note.set_label(if failed { words.failed } else { words.closed });
    note.set_visible(failed || partial);
    if failed {
        note.add_css_class("error");
        note.remove_css_class("dim-label");
    } else {
        note.add_css_class("dim-label");
        note.remove_css_class("error");
    }
}
