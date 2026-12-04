use adw::prelude::*;
use chrono::Utc;
use noor_domain::{Note, NoteState};
use noor_notes::{
    appearance::{AppearanceManager, AppearanceStore, install_global},
    autosave::AutosaveQueue,
    key_store::InMemoryKeyStore,
    library::LibrarySection,
    ui::library_window::MainWindow,
    writing_assistance::{WritingAssistanceRuntime, WritingAssistanceStore},
};
use noor_storage::SqliteNoteRepository;
use noor_windowing::FallbackWindowController;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

#[test]
fn clear_search_recovers_same_section_and_preserves_notes() {
    adw::init().unwrap();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let _guard = runtime.enter();
    let directory = tempfile::tempdir().unwrap();
    install_global(AppearanceManager::new(AppearanceStore::at(
        directory.path().join("appearance.json"),
    )));
    let repository = runtime
        .block_on(SqliteNoteRepository::open(
            &directory.path().join("notes.db"),
        ))
        .unwrap();
    let mut notes = Vec::new();
    for state in [
        NoteState::Active,
        NoteState::Archived,
        NoteState::Trashed {
            deleted_at: Utc::now(),
        },
    ] {
        let mut note = Note::new(Utc::now());
        note.title = "Findable fixture".into();
        note.state = state;
        runtime.block_on(repository.save_note(&note)).unwrap();
        notes.push(note);
    }
    let writing = runtime.block_on(WritingAssistanceRuntime::new(
        repository.clone(),
        WritingAssistanceStore::at(directory.path().join("writing.json")),
        Arc::new(InMemoryKeyStore::default()),
    ));
    let app = adw::Application::builder()
        .application_id("io.github.saamaamr.NoorNotes.ClearSearchTest")
        .flags(gtk::gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(None::<&gtk::gio::Cancellable>).unwrap();
    let main = MainWindow::new(
        &app,
        repository.clone(),
        AutosaveQueue::new(repository.clone(), Duration::from_millis(10)),
        Arc::new(FallbackWindowController),
        writing,
    );
    main.present();
    main.refresh();
    let widgets = descendants(main.window.clone().upcast());
    let search = widgets
        .iter()
        .find_map(|w| w.downcast_ref::<gtk::SearchEntry>())
        .unwrap();
    let bar = widgets
        .iter()
        .find_map(|w| w.downcast_ref::<gtk::SearchBar>())
        .unwrap();
    let sidebar = widgets
        .iter()
        .find(|w| w.has_css_class("nn-sidebar"))
        .unwrap();
    let list = descendants(sidebar.clone())
        .into_iter()
        .find_map(|w| w.downcast::<gtk::ListBox>().ok())
        .unwrap();
    let collection = widgets
        .iter()
        .find_map(|w| w.downcast_ref::<gtk::ListView>())
        .unwrap();
    let buttons: Vec<_> = widgets
        .iter()
        .filter_map(|w| w.downcast_ref::<gtk::Button>())
        .filter(|b| b.label().as_deref() == Some("Clear search"))
        .collect();
    assert_eq!(buttons.len(), 1);
    let clear = buttons[0];
    assert!(clear.is_focusable());
    assert_eq!(clear.accessible_role(), gtk::AccessibleRole::Button);
    let sort = widgets
        .iter()
        .find_map(|w| w.downcast_ref::<gtk::DropDown>())
        .unwrap();
    let original_sort = sort.selected();
    wait_until(|| collection.model().unwrap().n_items() == 1);
    for section in [
        LibrarySection::AllNotes,
        LibrarySection::Archived,
        LibrarySection::Trash,
        LibrarySection::Favorites,
    ] {
        let index = LibrarySection::NAVIGATION
            .iter()
            .position(|s| *s == section)
            .unwrap() as i32;
        let row = list.row_at_index(index).unwrap();
        list.select_row(Some(&row));
        main.focus_search();
        search.set_text("absent-query");
        wait_until(|| clear.is_mapped());
        assert!(clear.grab_focus());
        if section == LibrarySection::Trash {
            // Native button activation is the same action used by Enter/Space.
            assert!(clear.activate());
        } else {
            clear.emit_clicked();
        }
        let expected = if section == LibrarySection::Favorites {
            0
        } else {
            1
        };
        wait_until(|| {
            search.text().is_empty()
                && !clear.is_mapped()
                && collection.model().unwrap().n_items() == expected
        });
        assert!(bar.is_search_mode());
        let focus = gtk::prelude::GtkWindowExt::focus(&main.window).unwrap();
        assert!(focus == *search.upcast_ref::<gtk::Widget>() || focus.is_ancestor(search));
        assert_eq!(list.selected_row(), Some(row));
        assert_eq!(sort.selected(), original_sort);
        search.set_text("Findable");
        wait_until(|| collection.model().unwrap().n_items() == expected);
        if expected == 0 {
            wait_until(|| clear.is_mapped());
        } else {
            assert!(!clear.is_mapped());
        }
        search.set_text("   ");
        wait_until(|| !clear.is_mapped());
    }
    for note in notes {
        let saved = runtime
            .block_on(repository.get_note(note.id))
            .unwrap()
            .unwrap();
        assert_eq!(saved, note);
    }
    main.window.close();
}

fn wait_until(predicate: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        while gtk::glib::MainContext::default().iteration(false) {}
        if predicate() {
            return;
        }
        assert!(Instant::now() < deadline, "GTK state did not settle");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn descendants(root: gtk::Widget) -> Vec<gtk::Widget> {
    let mut widgets = vec![root.clone()];
    let mut child = root.first_child();
    while let Some(current) = child {
        widgets.extend(descendants(current.clone()));
        child = current.next_sibling();
    }
    widgets
}
