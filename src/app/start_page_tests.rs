//! The switch that turns the Start page off.

use super::view::doc_tab_menu_items;
use super::{Message, OpenCADStudio};
use crate::io::OpenLoadError;
use crate::ui::kit::menu::Item;
use crate::ui::messages::{
    DocTabMsg, DocumentFileMsg, FileOpenMsg, RecoveryMsg, SaveMsg, StatusBarMsg, TabMsg,
    UnsavedDialogMsg,
};
use crate::ui::window::options::OptionsMsg;
use crate::ui::window::shortcuts::ShortcutMsg;

/// What the page shows: its headline, a button, and the heads of its panels.
const PAGE: [&str; 5] = [
    "Open CAD Studio",
    "New Drawing",
    "Tutorials",
    "Discussions",
    "Supporters",
];

fn turn(app: &mut OpenCADStudio, on: bool) {
    let _ = app.update(Message::Options(OptionsMsg::StartPageChanged(on)));
}

fn on_start(app: &OpenCADStudio) -> bool {
    app.tabs[app.active_tab].is_start
}

/// Which of the page's texts the window shows.
fn shown(app: &OpenCADStudio) -> Vec<&'static str> {
    let _one = crate::headless_ui_lock();
    // A narrower window has no room for all the panels.
    let size = iced::Size::new(2200.0, 900.0);
    let mut ui = iced_test::Simulator::with_size(iced::Settings::default(), size, app.view_main());
    PAGE.into_iter()
        .filter(|text| ui.find(*text).is_ok())
        .collect()
}

#[test]
fn the_page_shows_nothing_while_it_is_off() {
    let mut app = OpenCADStudio::new_for_test();
    assert!(on_start(&app));
    assert_eq!(shown(&app), PAGE);
    turn(&mut app, false);
    assert!(shown(&app).is_empty(), "{:?}", shown(&app));
    turn(&mut app, true);
    assert_eq!(shown(&app), PAGE);
}

#[test]
fn without_the_page_the_program_starts_with_a_new_drawing() {
    let mut app = OpenCADStudio::new_for_test();
    let _ = app.first_drawing(false);
    assert!(on_start(&app), "the page is there");

    turn(&mut app, false);
    let _ = app.first_drawing(false);
    assert!(!on_start(&app));
    assert_eq!(app.tabs.len(), 2);

    // `--new` asks for a drawing also with the page.
    let mut app = OpenCADStudio::new_for_test();
    let _ = app.first_drawing(true);
    assert!(!on_start(&app));
}

#[test]
fn the_list_of_drawings_does_not_offer_a_page_that_is_off() {
    let labels = |app: &OpenCADStudio| -> Vec<String> {
        let items = doc_tab_menu_items(&app.tabs, app.active_tab, false, app.start_page_shown());
        let first = items.first();
        assert!(!matches!(first, Some(Item::Separator)), "a line on top");
        items
            .into_iter()
            .filter_map(|item| match item {
                Item::Action { label, .. } => Some(label),
                _ => None,
            })
            .collect()
    };
    let mut app = OpenCADStudio::new_for_test();
    assert_eq!(labels(&app)[..2], ["Start", "New"]);
    turn(&mut app, false);
    assert_eq!(labels(&app)[0], "New");
    let _ = app.update(Message::Tab(TabMsg::New));
    assert_eq!(labels(&app)[..2], ["Drawing1", "New"]);
}

#[test]
fn ctrl_tab_passes_a_page_that_is_off() {
    let mut app = OpenCADStudio::new_for_test();
    let _ = app.update(Message::Tab(TabMsg::New));
    let _ = app.update(Message::Tab(TabMsg::New));
    let press = |app: &mut OpenCADStudio, keys: &str| {
        let _ = app.update(Message::Shortcut(ShortcutMsg::Pressed(keys.into())));
        app.active_tab
    };
    assert_eq!(app.active_tab, 2);
    assert_eq!(press(&mut app, "CTRL+TAB"), 0, "the page is a stop");

    let _ = app.update(Message::Tab(TabMsg::Switch(2)));
    turn(&mut app, false);
    assert_eq!(press(&mut app, "CTRL+TAB"), 1);
    assert_eq!(press(&mut app, "CTRL+SHIFT+TAB"), 2);
}

#[test]
fn ctrl_tab_with_a_single_drawing_changes_nothing() {
    let mut app = OpenCADStudio::new_for_test();
    turn(&mut app, false);
    let _ = app.first_drawing(false);
    let before = app.drafting_settings.ortho_mode;
    let _ = app.update(Message::StatusBar(StatusBarMsg::ToggleOrtho));
    let _ = app.update(Message::Shortcut(ShortcutMsg::Pressed("CTRL+TAB".into())));
    assert_eq!(app.active_tab, 1);
    assert_eq!(app.drafting_settings.ortho_mode, !before, "Ortho stays set");
}

/// Closes the drawing that shows.
fn close(app: &mut OpenCADStudio) {
    let id = app.tabs[app.active_tab].id;
    let _ = app.update(Message::Tab(TabMsg::Close(id)));
}

/// The ways the last drawing closes.
const CLOSINGS: [(&str, fn(&mut OpenCADStudio)); 4] = [
    ("closed", close),
    ("closed after a cancelled save", |app| {
        let i = app.active_tab;
        app.tabs[i].dirty = true;
        close(app);
        let _ = app.update(Message::UnsavedDialog(UnsavedDialogMsg::Save));
        let _ = app.update(Message::Save(SaveMsg::DialogCancel));
        assert!(app.pending.pending_close.is_some(), "noted for later");
        app.tabs[i].dirty = false;
        close(app);
    }),
    ("closed with all", |app| {
        let _ = app.update(Message::DocTab(DocTabMsg::CloseAll));
    }),
    ("closed without saving", |app| {
        let i = app.active_tab;
        app.tabs[i].dirty = true;
        close(app);
        assert_eq!(app.active_tab, i, "first the question");
        let _ = app.update(Message::UnsavedDialog(UnsavedDialogMsg::Discard));
    }),
];

#[test]
fn closing_the_last_drawing_opens_a_new_one() {
    for (way, close_last) in CLOSINGS {
        let mut app = OpenCADStudio::new_for_test();
        let _ = app.first_drawing(true);
        close_last(&mut app);
        assert!(on_start(&app), "{way}: the page is there");
        assert_eq!(app.tabs.len(), 1, "{way}");

        turn(&mut app, false);
        let _ = app.first_drawing(false);
        let last = app.tabs[1].id;
        let _ = app.update(Message::Tab(TabMsg::New));
        close(&mut app);
        assert_eq!(app.tabs.len(), 2, "{way}: one is left");
        assert_eq!(app.tabs[app.active_tab].id, last, "{way}");

        let _ = app.update(Message::StatusBar(StatusBarMsg::ToggleOrtho));
        let ortho = app.drafting_settings.ortho_mode;
        close_last(&mut app);
        assert!(!on_start(&app), "{way}: an empty window");
        assert_eq!(app.tabs.len(), 2, "{way}");
        assert_ne!(app.tabs[app.active_tab].id, last, "{way}");
        let kept = app.drafting_settings.ortho_mode;
        assert_eq!(kept, ortho, "{way}: Ortho stays set");
    }
}

#[test]
fn a_drawing_in_its_own_window_does_not_fill_the_main_one() {
    let mut app = OpenCADStudio::new_for_test();
    app.windows.main_window = Some(iced::window::Id::unique());
    turn(&mut app, false);
    let _ = app.first_drawing(false);
    let main = app.tabs[1].id;
    let _ = app.update(Message::Tab(TabMsg::New));
    let own = app.tabs[2].id;
    let _ = app.update(Message::Tab(TabMsg::Detach(own)));
    let _ = app.update(Message::Tab(TabMsg::Close(main)));
    let shown = &app.tabs[app.main_window_tab_index()];
    assert!(!shown.is_start, "an empty window");
    assert!(shown.id != own && app.tabs.len() == 3);
}

#[test]
fn turning_the_page_off_shows_a_drawing() {
    let options = |app: &mut OpenCADStudio, end: OptionsMsg| {
        let _ = app.update(Message::Options(OptionsMsg::Open));
        turn(app, false);
        let _ = app.update(Message::Options(end));
    };
    let mut app = OpenCADStudio::new_for_test();
    options(&mut app, OptionsMsg::Close);
    assert!(app.start_page_shown(), "Cancel takes it back");
    assert!(on_start(&app));
    options(&mut app, OptionsMsg::Ok);
    assert!(!on_start(&app), "an empty window");
    assert_eq!(app.tabs.len(), 2);

    // An open drawing comes to the front instead.
    let mut app = OpenCADStudio::new_for_test();
    let _ = app.first_drawing(true);
    let id = app.tabs[1].id;
    let _ = app.update(Message::Tab(TabMsg::Switch(0)));
    options(&mut app, OptionsMsg::Ok);
    assert_eq!(app.tabs[app.active_tab].id, id);
    assert_eq!(app.tabs.len(), 2);
}

#[test]
fn a_drawing_that_stays_open_brings_no_new_one() {
    let mut app = OpenCADStudio::new_for_test();
    turn(&mut app, false);
    let _ = app.first_drawing(false);
    let id = app.tabs[1].id;
    app.tabs[1].dirty = true;
    close(&mut app);
    let _ = app.update(Message::UnsavedDialog(UnsavedDialogMsg::Cancel));
    assert_eq!(app.tabs.len(), 2);
    assert_eq!(app.tabs[app.active_tab].id, id);
}

#[test]
fn a_file_on_its_way_needs_no_new_drawing() {
    // With SDI the file closes the drawing itself.
    for sdi in [false, true] {
        let mut app = OpenCADStudio::new_for_test();
        turn(&mut app, false);
        let _ = app.first_drawing(false);
        app.sdi = sdi;
        open(&mut app, if sdi { "sdi.dwg" } else { "slow.dwg" });
        if !sdi {
            close(&mut app);
        }
        assert_eq!(app.tabs.len(), 1, "SDI {sdi}: the file is on its way");
        fail(&mut app, false);
        let _ = app.update(Message::Recovery(RecoveryMsg::Close));
        assert_eq!(app.tabs.len(), 2, "SDI {sdi}: an empty window");
    }
}

#[test]
fn a_session_without_a_window_gets_no_drawing_by_itself() {
    let mut app = OpenCADStudio::new_for_test();
    app.lifecycle.headless = true;
    turn(&mut app, false);
    let _ = app.update(Message::Tab(TabMsg::New));
    close(&mut app);
    assert_eq!(app.tabs.len(), 1, "closed");
    open(&mut app, "headless.txt");
    assert_eq!(app.tabs.len(), 1, "not opened");
}

/// A file that holds no drawing.
fn file(name: &str) -> std::path::PathBuf {
    let name = format!("ocs_start_page_{}_{name}", std::process::id());
    let path = std::env::temp_dir().join(name);
    std::fs::write(&path, b"x").unwrap();
    path
}

/// Hands the program such a file, as a double-click does. Its read is a task
/// that the tests do not run.
fn open(app: &mut OpenCADStudio, name: &str) {
    let path = file(name);
    let _ = app.update(Message::FileOpen(FileOpenMsg::OpenExternal(path.clone())));
    let _ = std::fs::remove_file(&path);
}

/// Ends the read of that file with an error.
fn fail(app: &mut OpenCADStudio, recovery_available: bool) {
    let id = app.file_jobs.opening.as_ref().expect("a file opens").id;
    let error = OpenLoadError {
        recovery_available,
        ..OpenLoadError::from("boom")
    };
    let _ = app.update(Message::DocumentFile(DocumentFileMsg::FileOpened(
        id,
        Err(error),
    )));
}

/// The ways an open ends without a drawing.
const FAILURES: [(&str, fn(&mut OpenCADStudio)); 5] = [
    ("damaged", |app| {
        open(app, "damaged.dwg");
        fail(app, false);
        let _ = app.update(Message::Recovery(RecoveryMsg::Close));
    }),
    ("recovery declined", |app| {
        open(app, "declined.dwg");
        fail(app, true);
        let _ = app.update(Message::CloseModal);
    }),
    ("cancelled", |app| {
        open(app, "cancelled.dwg");
        let _ = app.update(Message::FileOpen(FileOpenMsg::OpenCancel));
    }),
    ("not a drawing", |app| open(app, "notes.txt")),
    ("no such file", |app| {
        let path = std::env::temp_dir().join("ocs_start_page_no_such_file.dwg");
        let _ = app.update(Message::FileOpen(FileOpenMsg::OpenExternal(path)));
    }),
];

#[test]
fn a_file_that_does_not_open_leaves_a_new_drawing() {
    for (way, fail_to_open) in FAILURES {
        let mut app = OpenCADStudio::new_for_test();
        fail_to_open(&mut app);
        assert!(on_start(&app), "{way}: the page is there");
        assert_eq!(app.tabs.len(), 1, "{way}");

        turn(&mut app, false);
        fail_to_open(&mut app);
        assert!(!on_start(&app), "{way}: an empty window");
        assert_eq!(app.tabs.len(), 2, "{way}");

        fail_to_open(&mut app);
        assert_eq!(app.tabs.len(), 2, "{way}: beside an open drawing");
    }
}

#[test]
fn a_startup_dialog_does_not_stop_that_drawing() {
    let mut app = OpenCADStudio::new_for_test();
    turn(&mut app, false);
    app.queue_startup_prompts();
    assert!(app.active_modal.is_some());
    open(&mut app, "dialog.txt");
    assert!(!on_start(&app));
}

#[test]
fn the_next_file_takes_the_place_of_that_drawing() {
    let mut app = OpenCADStudio::new_for_test();
    turn(&mut app, false);
    open(&mut app, "refused.txt");
    assert_eq!(app.tabs.len(), 2);

    let path = file("whole.dwg");
    let _ = app.update(Message::FileOpen(FileOpenMsg::OpenExternal(path.clone())));
    let id = app.file_jobs.opening.as_ref().expect("a file opens").id;
    let drawing = document::Document::from(document::CadDocument::default());
    let caches = crate::scene::build_derived_caches_with_progress(&drawing, &|_| {}, None);
    let opened = Box::new(("whole.dwg".into(), path.clone(), drawing, caches, None));
    let _ = app.update(Message::DocumentFile(DocumentFileMsg::FileOpened(
        id,
        Ok(opened),
    )));
    assert_eq!(app.tabs.len(), 2, "no blank drawing beside it");
    assert_eq!(app.tabs[1].current_path.as_deref(), Some(path.as_path()));
    drop(app);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn a_file_that_waits_opens_instead_of_a_new_drawing() {
    let mut app = OpenCADStudio::new_for_test();
    turn(&mut app, false);
    open(&mut app, "first.dwg");
    open(&mut app, "second.dwg");
    assert_eq!(app.pending.pending_opens.len(), 1);
    fail(&mut app, false);
    let _ = app.update(Message::Recovery(RecoveryMsg::Close));
    assert!(app.pending.pending_opens.is_empty());
    assert_eq!(app.tabs.len(), 1, "the second file is on its way");
}
