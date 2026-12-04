use gtk::prelude::*;
use noor_notes::{rich_color::ColorRole, ui::rich_color_palette::RichColorPalette};

#[test]
fn reset_labels_are_visible_and_preserve_selection_for_both_roles() {
    adw::init().unwrap();

    for (role, label, tooltip) in [
        (ColorRole::Foreground, "Automatic", "Automatic text color"),
        (ColorRole::Highlight, "None", "No highlight"),
    ] {
        let palette = RichColorPalette::new(role);
        let window = gtk::Window::builder().child(&palette.widget).build();
        window.present();
        while gtk::glib::MainContext::default().pending() {
            gtk::glib::MainContext::default().iteration(false);
        }

        let content = palette
            .reset
            .child()
            .unwrap()
            .downcast::<gtk::Box>()
            .unwrap();
        assert_eq!(content.orientation(), gtk::Orientation::Horizontal);
        let icon = content
            .first_child()
            .unwrap()
            .downcast::<gtk::Image>()
            .unwrap();
        let text = icon
            .next_sibling()
            .unwrap()
            .downcast::<gtk::Label>()
            .unwrap();
        assert_eq!(icon.icon_name().as_deref(), Some("edit-clear-symbolic"));
        assert_eq!(text.text(), label);
        assert!(icon.is_mapped());
        assert!(text.is_mapped());
        assert_eq!(palette.reset.tooltip_text().as_deref(), Some(tooltip));
        assert!(palette.reset.is_focusable());

        palette.select_preset(None);
        assert!(palette.reset.is_active());
        assert!(
            palette
                .preset_buttons
                .iter()
                .all(|button| !button.is_active())
        );
        palette.select_preset(Some(0));
        assert!(!palette.reset.is_active());
        assert!(palette.preset_buttons[0].is_active());
        palette.clear_selection();
        assert!(!palette.reset.is_active());
        assert!(
            palette
                .preset_buttons
                .iter()
                .all(|button| !button.is_active())
        );
        palette.reset.emit_clicked();
        assert!(palette.reset.is_active());
        palette.reset.emit_clicked();
        assert!(!palette.reset.is_active());
        window.close();
    }
}
