use adw::prelude::*;
use gtk::glib::translate::{ToGlibPtr, from_glib_full};
use noor_notes::appearance::{AppearanceManager, AppearanceStore};
use noor_notes::ui::appearance_settings::AppearanceSettings;

#[test]
fn theme_selectors_have_matching_accessible_labels() {
    adw::init().unwrap();
    let directory = tempfile::tempdir().unwrap();
    let manager = AppearanceManager::new(AppearanceStore::at(
        directory.path().join("appearance.json"),
    ));
    let app = adw::Application::builder()
        .application_id("io.github.saamaamr.NoorNotes.AppearanceAccessibilityTest")
        .build();
    app.register(None::<&gtk::gio::Cancellable>).unwrap();
    let settings = AppearanceSettings::new(&app, manager);
    let rows = settings.choice_rows();
    assert_eq!(rows.len(), 2);

    for (row, expected) in rows.iter().zip(["Snow", "Midnight"]) {
        assert_eq!(row.title(), expected);
        let check = row
            .activatable_widget()
            .expect("theme row must activate its selector")
            .downcast::<gtk::CheckButton>()
            .expect("theme selector must be a check button");
        assert!(gtk::test_accessible_has_property(
            &check,
            gtk::AccessibleProperty::Label,
        ));
        let expected = std::ffi::CString::new(expected).unwrap();
        // GTK's native test API compares the actual accessible property value.
        // gtk-rs does not wrap this variadic function; its returned string is owned.
        let mismatch: Option<gtk::glib::GString> = unsafe {
            from_glib_full(gtk::ffi::gtk_test_accessible_check_property(
                check.upcast_ref::<gtk::Accessible>().to_glib_none().0,
                gtk::ffi::GTK_ACCESSIBLE_PROPERTY_LABEL,
                expected.as_ptr(),
            ))
        };
        assert!(
            mismatch.is_none(),
            "accessible label mismatch: {mismatch:?}"
        );
    }
    settings.window.close();
}
