use adw::prelude::*;
use noor_notes::ui::find_replace_panel::FindReplacePanel;
use std::{cell::Cell, rc::Rc};

#[test]
fn replacement_enter_replaces_once_without_moving_focus_or_replacing_all() {
    adw::init().unwrap();
    let panel = FindReplacePanel::new();
    let window = gtk::Window::builder().child(&panel.widget).build();
    panel.widget.set_visible(true);
    // A default Replace All button must not be activated by replacement Enter.
    window.set_default_widget(Some(&panel.replace_all));
    let replaces = Rc::new(Cell::new(0));
    let replace_alls = Rc::new(Cell::new(0));
    panel.replace.connect_clicked({
        let replaces = replaces.clone();
        move |_| replaces.set(replaces.get() + 1)
    });
    panel.replace_all.connect_clicked({
        let replace_alls = replace_alls.clone();
        move |_| replace_alls.set(replace_alls.get() + 1)
    });
    window.present();
    assert!(panel.replace_entry.grab_focus());
    while gtk::glib::MainContext::default().iteration(false) {}
    let focus = gtk::prelude::GtkWindowExt::focus(&window).unwrap();
    assert!(
        focus == *panel.replace_entry.upcast_ref::<gtk::Widget>()
            || focus.is_ancestor(&panel.replace_entry)
    );

    for (index, replacement) in ["replacement", ""].into_iter().enumerate() {
        panel.replace_entry.set_text(replacement);
        // GTK's native Entry activation is the action bound to Enter.
        panel.replace_entry.emit_activate();
        while gtk::glib::MainContext::default().iteration(false) {}
        assert_eq!(replaces.get(), index + 1);
        assert_eq!(replace_alls.get(), 0);
        assert_eq!(
            gtk::prelude::GtkWindowExt::focus(&window),
            Some(focus.clone())
        );
        assert_eq!(panel.replace_entry.text(), replacement);
    }
    window.close();
}
