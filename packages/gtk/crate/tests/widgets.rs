//! Builds every widget and checks the layout contracts apps rely on.
//!
//! Needs a display (CI runs it under `xvfb-run`); without one it passes without checking,
//! like the rest of the suite that only parses CSS.

use ndl::gtk;
use ndl::gtk::glib;
use ndl::gtk::prelude::*;
use nodalia_gtk as ndl;

/// One test, not several: GTK must stay on the thread that initialised it.
#[test]
fn widgets() {
    // Draw without GL: one check maps a window, and the CI container has no GL libraries.
    std::env::set_var("GSK_RENDERER", "cairo");
    if gtk::init().is_err() {
        eprintln!("no display: widget checks skipped");
        return;
    }
    every_row_type_can_be_built();
    dialog_takes_its_content_size();
    avatar_takes_its_size();
    sidebar_fills_the_pane();
    toolbar_reports_its_bars();
    navigation_pops_back_to_the_root();
    window_title_stacks_its_subtitle();
    window_controls_are_not_stretched();
    alert_answers_after_its_handle_is_dropped();
    alert_is_centred_over_the_window();
    long_alert_keeps_its_buttons_in_view();
    a_closed_dialog_gives_the_focus_back();
    entry_row_is_an_editable_with_an_apply_button();
    preferences_rows_are_found_by_title();
    expander_row_holds_rows_that_show_when_expanded();
    alert_takes_a_response_from_code();
    navigation_reports_the_visible_page();
    setting_the_same_value_does_not_notify();
    split_view_panes_fill_their_height();
    header_shows_its_page_title();
    #[cfg(feature = "app-icon")]
    the_icon_picker_saves_what_is_chosen();
}

/// One of the three is always chosen, a click saves it, and opening Preferences saves nothing.
#[cfg(feature = "app-icon")]
fn the_icon_picker_saves_what_is_chosen() {
    use ndl::nodalia_app_icon::{apps::VINILO, preference, Style};

    let dir = std::env::temp_dir().join(format!("ndl-app-icon-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    // The person's desktop entries stay out of the test.
    std::env::set_var("XDG_DATA_HOME", dir.join("data"));
    let picker = || {
        let picker = ndl::app_icon_picker(&VINILO, Some(dir.clone()), "es");
        let options: Vec<gtk::ToggleButton> = descendants(&picker);
        assert_eq!(options.len(), 3);
        options
    };
    let options = picker();
    assert!(options[0].is_active());
    assert!(!dir.join(preference::FILE).exists());
    options[2].emit_clicked();
    assert!(!options[0].is_active() && options[2].is_active());
    assert_eq!(preference::style(Some(&dir)), Style::Piece);
    // The chosen one cannot be switched off, only replaced.
    options[2].emit_clicked();
    assert!(options[2].is_active());
    let options = picker();
    assert!(options[2].is_active());
    options[0].emit_clicked();
    assert_eq!(preference::style(Some(&dir)), Style::Face);
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(feature = "app-icon")]
fn descendants<T: IsA<gtk::Widget>>(widget: &gtk::Widget) -> Vec<T> {
    let mut found = Vec::new();
    let mut child = widget.first_child();
    while let Some(current) = child {
        found.extend(current.clone().downcast::<T>().ok());
        found.extend(descendants(&current));
        child = current.next_sibling();
    }
    found
}

fn find_buttons(widget: &gtk::Widget, found: &mut Vec<gtk::Button>) {
    let mut child = widget.first_child();
    while let Some(current) = child {
        if let Ok(button) = current.clone().downcast::<gtk::Button>() {
            found.push(button);
        }
        find_buttons(&current, found);
        child = current.next_sibling();
    }
}

/// Apps present an alert and drop it; its buttons still have to answer. They did nothing
/// when the alert lived only in the caller's local.
fn alert_answers_after_its_handle_is_dropped() {
    let window = ndl::Window::new();
    window.set_content(Some(&gtk::Label::new(Some("content"))));
    let answered = std::rc::Rc::new(std::cell::RefCell::new(None::<String>));
    let dialog = {
        let alert = ndl::AlertDialog::new(Some("Update"), Some("Body"));
        alert.add_response("later", "Later");
        alert.add_response("install", "Install");
        let seen = answered.clone();
        alert.connect_response(None, move |_, id| {
            seen.replace(Some(id.to_owned()));
        });
        alert.present(Some(&window));
        alert.dialog().clone()
    };
    let mut buttons = Vec::new();
    find_buttons(dialog.upcast_ref(), &mut buttons);
    assert_eq!(buttons.len(), 2);
    buttons[1].emit_clicked();
    assert_eq!(answered.borrow().as_deref(), Some("install"));
    assert!(dialog.parent().is_none(), "the alert closes once answered");
}

/// The alert floats in the middle of the window, not over its header bar.
fn alert_is_centred_over_the_window() {
    let window = ndl::Window::new();
    window.set_content(Some(&gtk::Label::new(Some("content"))));
    let alert = ndl::AlertDialog::new(Some("Update"), Some("Body"));
    alert.add_response("later", "Later");
    alert.present(Some(&window));
    let dialog = alert.dialog().clone();
    let Some(host) = dialog.parent() else {
        panic!("presented on the window's dialog layer");
    };
    host.measure(gtk::Orientation::Vertical, 800);
    host.allocate(800, 600, -1, None);
    let height = dialog.height();
    assert!(height > 0 && height < 600);
    let Some(bounds) = dialog.compute_bounds(&host) else {
        panic!("the dialog has bounds in its host");
    };
    let top = bounds.y() as i32;
    let bottom = 600 - (top + height);
    assert!((top - bottom).abs() <= 2, "top {top}, bottom {bottom}");
    alert.dialog().force_close();
}

/// A body far taller than the window scrolls; the buttons stay inside the window. Vinilo 0.2.3
/// put its whole release notes in the body and the buttons ended up below the screen.
fn long_alert_keeps_its_buttons_in_view() {
    let window = ndl::Window::new();
    window.set_content(Some(&gtk::Label::new(Some("content"))));
    let body = "A line of release notes that wraps over the dialog. ".repeat(200);
    let alert = ndl::AlertDialog::new(Some("Update"), Some(&body));
    alert.add_response("later", "Later");
    alert.add_response("install", "Install");
    alert.present(Some(&window));
    let dialog = alert.dialog().clone();
    let Some(host) = dialog.parent() else {
        panic!("presented on the window's dialog layer");
    };
    host.measure(gtk::Orientation::Vertical, 800);
    host.allocate(800, 600, -1, None);
    let mut buttons = Vec::new();
    find_buttons(dialog.upcast_ref(), &mut buttons);
    assert_eq!(buttons.len(), 2);
    for button in buttons {
        let Some(bounds) = button.compute_bounds(&host) else {
            panic!("the button has bounds in its host");
        };
        assert!(button.height() > 0, "the button is drawn");
        let bottom = bounds.y() + bounds.height();
        assert!(
            bounds.y() >= 0.0 && bottom <= 600.0,
            "button at {}..{bottom}",
            bounds.y()
        );
    }
    alert.dialog().force_close();
}

/// Closing a dialog puts the focus back where it was. It was left nowhere, so what was typed next
/// went to whichever button got it, and a space pressed it.
fn a_closed_dialog_gives_the_focus_back() {
    let window = ndl::Window::new();
    let other = gtk::Button::with_label("first");
    let entry = gtk::Entry::new();
    let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
    content.append(&other);
    content.append(&entry);
    window.set_content(Some(&content));
    window.present();
    let context = glib::MainContext::default();
    while context.iteration(false) {}
    assert!(entry.grab_focus());
    let inside_entry = || {
        gtk::prelude::GtkWindowExt::focus(&window)
            .is_some_and(|w| w == *entry.upcast_ref::<gtk::Widget>() || w.is_ancestor(&entry))
    };
    assert!(inside_entry());

    let dialog = ndl::Dialog::new();
    dialog.set_child(Some(&gtk::Button::with_label("OK")));
    dialog.present(Some(&window));
    assert!(!inside_entry(), "the dialog has the focus while it is up");
    dialog.close();
    assert!(inside_entry(), "and gives it back");
    window.destroy();
}

/// A header taller than the window controls centres them: stretched, the circles became pills.
fn window_controls_are_not_stretched() {
    let header = ndl::HeaderBar::new();
    let tall = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    tall.set_size_request(10, 60);
    header.pack_start(&tall);
    header.measure(gtk::Orientation::Vertical, 400);
    header.allocate(400, 80, -1, None);
    let mut controls = Vec::new();
    collect_window_controls(header.upcast_ref(), &mut controls);
    assert_eq!(controls.len(), 2);
    for control in controls {
        assert_eq!(control.valign(), gtk::Align::Center);
        assert!(
            control.height() < 60,
            "window controls stretched to {}",
            control.height()
        );
    }
}

fn collect_window_controls(widget: &gtk::Widget, found: &mut Vec<gtk::WindowControls>) {
    let mut child = widget.first_child();
    while let Some(current) = child {
        if let Ok(controls) = current.clone().downcast::<gtk::WindowControls>() {
            found.push(controls);
        }
        collect_window_controls(&current, found);
        child = current.next_sibling();
    }
}

/// A title and subtitle read top to bottom, never "Cola1 canción" on one line.
fn window_title_stacks_its_subtitle() {
    let title = ndl::WindowTitle::new("Cola", "1 canción");
    let one = ndl::WindowTitle::new("Cola", "");
    assert!(
        natural(&title, gtk::Orientation::Vertical) > natural(&one, gtk::Orientation::Vertical)
    );
}

/// Each row type registers its own `activated` signal; a shared one panicked on the second.
fn every_row_type_can_be_built() {
    let _ = ndl::ActionRow::new();
    let _ = ndl::SwitchRow::new();
    let _ = ndl::ComboRow::new();
    let _ = ndl::ButtonRow::new();
    let _ = glib::Object::new::<ndl::EntryRow>();
    let _ = glib::Object::new::<ndl::PasswordEntryRow>();
    let _ = glib::Object::new::<ndl::SpinRow>();
}

fn natural(widget: &impl IsA<gtk::Widget>, orientation: gtk::Orientation) -> i32 {
    widget.as_ref().measure(orientation, -1).1
}

fn dialog_takes_its_content_size() {
    let dialog = ndl::Dialog::builder()
        .child(&gtk::Label::new(Some("x")))
        .content_width(420)
        .content_height(300)
        .build();
    assert_eq!(natural(&dialog, gtk::Orientation::Horizontal), 420);
    assert_eq!(natural(&dialog, gtk::Orientation::Vertical), 300);
}

fn avatar_takes_its_size() {
    let avatar = ndl::Avatar::new(32, Some("Ada Lovelace"), true);
    assert_eq!(natural(&avatar, gtk::Orientation::Horizontal), 32);
    avatar.set_size(64);
    assert_eq!(natural(&avatar, gtk::Orientation::Horizontal), 64);
    assert_eq!(avatar.text().as_deref(), Some("Ada Lovelace"));
}

/// A scroller in the sidebar must get the pane's height, not its own natural height of ~0.
fn sidebar_fills_the_pane() {
    let scroller = gtk::ScrolledWindow::new();
    let split = ndl::OverlaySplitView::new();
    split.set_sidebar(Some(&scroller));
    split.set_content(Some(&gtk::Label::new(Some("content"))));
    split.measure(gtk::Orientation::Horizontal, -1);
    split.allocate(800, 600, -1, None);
    assert_eq!(scroller.height(), 600);
}

fn toolbar_reports_its_bars() {
    let view = ndl::ToolbarView::new();
    let bar = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    bar.set_size_request(-1, 40);
    view.add_top_bar(&bar);
    view.set_content(Some(&gtk::Label::new(Some("content"))));
    view.measure(gtk::Orientation::Vertical, 400);
    view.allocate(400, 300, -1, None);
    assert_eq!(bar.height(), 40);
    // Reported from an idle, after allocation.
    let context = glib::MainContext::default();
    while context.iteration(false) {}
    assert_eq!(view.top_bar_height(), 40);
}

fn navigation_pops_back_to_the_root() {
    let nav = ndl::NavigationView::new();
    nav.add(&ndl::NavigationPage::new(&gtk::Label::new(None), "root"));
    nav.push(&ndl::NavigationPage::new(&gtk::Label::new(None), "detail"));
    assert!(nav.pop());
    assert!(!nav.pop());
}

fn entry_row_is_an_editable_with_an_apply_button() {
    use std::cell::Cell;
    use std::rc::Rc;
    let row = ndl::EntryRow::new();
    let changed = Rc::new(Cell::new(0));
    let c = changed.clone();
    row.connect_changed(move |_| c.set(c.get() + 1));
    row.set_text("hello");
    assert_eq!(row.text(), "hello");
    assert_eq!(changed.get(), 1, "one edit, one changed");
    assert!(row.is::<gtk::Editable>());

    row.set_show_apply_button(true);
    let applied = Rc::new(Cell::new(false));
    let a = applied.clone();
    row.connect_apply(move |_| a.set(true));
    row.set_text("hello again");
    let mut buttons = Vec::new();
    find_buttons(row.upcast_ref(), &mut buttons);
    let apply = buttons
        .into_iter()
        .find(|b| b.is_visible())
        .expect("the apply button shows once the text changes");
    apply.emit_clicked();
    assert!(applied.get());
    assert!(!apply.is_visible());

    let password = ndl::PasswordEntryRow::new();
    password.set_text("secret");
    assert_eq!(password.text(), "secret");
}

fn preferences_rows_are_found_by_title() {
    let row = ndl::PreferencesRow::new();
    row.set_title("Theme");
    assert_eq!(ndl::row_title(row.upcast_ref()).as_deref(), Some("Theme"));
    let action = ndl::ActionRow::builder().title("Name").build();
    assert_eq!(ndl::row_title(action.upcast_ref()).as_deref(), Some("Name"));
    assert_eq!(ndl::row_title(gtk::Label::new(None).upcast_ref()), None);
}

fn expander_row_holds_rows_that_show_when_expanded() {
    let expander = ndl::ExpanderRow::new();
    expander.set_title("More");
    let inner = ndl::ActionRow::builder().title("Inside").build();
    expander.add_row(&inner);
    assert!(!expander.is_expanded());
    expander.set_expanded(true);
    assert!(expander.is_expanded());
    expander.set_enable_expansion(false);
    assert!(
        !expander.is_expanded(),
        "turning expansion off folds the row"
    );
}

fn alert_takes_a_response_from_code() {
    use std::cell::RefCell;
    use std::rc::Rc;
    let alert = ndl::AlertDialog::new(Some("Delete?"), None);
    alert.add_responses(&[("cancel", "Cancel"), ("delete", "Delete")]);
    assert!(alert.has_response("delete"));
    assert!(!alert.has_response("keep"));
    let got = Rc::new(RefCell::new(String::new()));
    let g = got.clone();
    alert.connect_response(None, move |_, id| {
        g.replace(id.to_owned());
    });
    alert.response("delete");
    assert_eq!(*got.borrow(), "delete");
    alert.close();
    assert_eq!(
        *got.borrow(),
        "close",
        "closing answers with the close response"
    );
}

fn navigation_reports_the_visible_page() {
    use std::cell::Cell;
    use std::rc::Rc;
    let view = ndl::NavigationView::new();
    let seen = Rc::new(Cell::new(0));
    let s = seen.clone();
    view.connect_visible_page_notify(move |_| s.set(s.get() + 1));
    view.add(&ndl::NavigationPage::new(&gtk::Label::new(None), "Root"));
    view.push(&ndl::NavigationPage::new(&gtk::Label::new(None), "Second"));
    let after_push = seen.get();
    assert!(after_push >= 1);
    view.pop();
    assert!(seen.get() > after_push);
}

/// A view that writes a value on every update and listens for changes (relm4's `#[watch]` beside
/// `connect_*_notify`) loops forever if writing the same value notifies again.
fn setting_the_same_value_does_not_notify() {
    use std::cell::Cell;
    use std::rc::Rc;
    fn count(object: &impl IsA<glib::Object>, property: &str) -> Rc<Cell<u32>> {
        let n = Rc::new(Cell::new(0));
        let c = n.clone();
        object.connect_notify_local(Some(property), move |_, _| c.set(c.get() + 1));
        n
    }
    let switch = ndl::SwitchRow::new();
    let n = count(&switch, "active");
    switch.set_active(true);
    switch.set_active(true);
    assert_eq!(n.get(), 1, "SwitchRow active");
    let combo = ndl::ComboRow::new();
    let n = count(&combo, "selected");
    combo.set_selected(0);
    assert_eq!(n.get(), 0, "ComboRow selected");
    let expander = ndl::ExpanderRow::new();
    let n = count(&expander, "expanded");
    expander.set_expanded(true);
    expander.set_expanded(true);
    assert_eq!(n.get(), 1, "ExpanderRow expanded");
    let split = ndl::OverlaySplitView::new();
    let n = count(&split, "show-sidebar");
    let shown = split.shows_sidebar();
    split.set_show_sidebar(shown);
    split.set_show_sidebar(!shown);
    assert_eq!(n.get(), 1, "OverlaySplitView show-sidebar");
    let sheet = ndl::BottomSheet::new();
    let n = count(&sheet, "reveal-bottom-bar");
    let shown = sheet.reveal_bottom_bar();
    sheet.set_reveal_bottom_bar(shown);
    assert_eq!(n.get(), 0, "BottomSheet reveal-bottom-bar");
}

/// A pane's page fills the pane's height even when it does not ask to expand, so a scroller in it
/// shows everything that fits instead of its natural height.
fn split_view_panes_fill_their_height() {
    let split = ndl::NavigationSplitView::new();
    let sidebar = gtk::Label::new(Some("sidebar"));
    let content = gtk::Label::new(Some("content"));
    split.set_sidebar(Some(&sidebar));
    split.set_content(Some(&content));
    split.measure(gtk::Orientation::Horizontal, -1);
    split.size_allocate(&gtk::Allocation::new(0, 0, 800, 600), -1);
    assert_eq!(sidebar.height(), 600, "sidebar");
    assert_eq!(content.height(), 600, "content");
}

/// A header inside a navigation page shows the page's title, and follows it, rather than the
/// window's: Buzón's settings showed "Settings" over every category.
fn header_shows_its_page_title() {
    let header = ndl::HeaderBar::new();
    let toolbar = ndl::ToolbarView::new();
    toolbar.add_top_bar(&header);
    toolbar.set_content(Some(&gtk::Label::new(Some("body"))));
    let page = ndl::NavigationPage::new(&toolbar, "System");
    let window = ndl::Window::new();
    window.set_title(Some("Settings"));
    window.set_content(Some(&page));
    let shown = || {
        header
            .title_widget()
            .and_downcast::<gtk::Label>()
            .map(|l| l.label().to_string())
    };
    assert_eq!(shown().as_deref(), Some("System"));
    page.set_title("Privacy");
    assert_eq!(shown().as_deref(), Some("Privacy"));
}
