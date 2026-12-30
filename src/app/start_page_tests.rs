//! The switch that turns the Start page off.

use super::view::doc_tab_menu_items;
use super::{Message, OpenCADStudio};
use crate::ui::kit::menu::Item;
use crate::ui::messages::{StatusBarMsg, TabMsg};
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

#[test]
fn closing_the_last_drawing_leaves_an_empty_window() {
    let mut app = OpenCADStudio::new_for_test();
    turn(&mut app, false);
    let _ = app.first_drawing(false);
    let id = app.tabs[app.active_tab].id;
    let _ = app.update(Message::Tab(TabMsg::Close(id)));
    assert!(on_start(&app));
    assert!(shown(&app).is_empty(), "{:?}", shown(&app));
}
