use super::super::write::tests::{app_with_task_file, clean_up};
use super::super::{Focus, View};
use super::*;
use crate::test_utils::press;
use ratatui::layout::Rect;

/// Two items on 10/17 (today); the first has a field and a body
const TEXT: &str = "# Work\n- [ ] Build the refund API owner:Sam !! @2026-10-17\n      Refunds go through the ledger.\n- [ ] Write tests @2026-10-17\n";

/// The title of the detail box's item, `None` while it is closed
fn shown(app: &App) -> Option<String> {
    app.detail().map(|(_, item)| item.title.clone())
}

/// The title of the item chosen under the box
fn chosen(app: &App) -> Option<String> {
    app.chosen_item().map(|item| item.title.clone())
}

/// Moves the keyboard to where an item is chosen
type Reach = fn(&mut App);

#[test]
fn v_opens_the_detail_box_wherever_an_item_is_chosen() {
    let (mut app, path) = app_with_task_file("detail-v", TEXT);
    app.screen = Rect::new(0, 0, 80, 25);
    // Each place an item can be chosen, reached with the keys; `v` opens the box of the item chosen there
    let places: [(&str, Reach); 5] = [
        ("agenda", |_| {}),
        ("day popup", |app| {
            (app.view, app.focus) = (View::Month, Focus::Calendar);
            press(app, KeyCode::Enter);
        }),
        ("tasks page", |app| {
            press(app, KeyCode::Char('3'));
            app.tasks_line = Some(2);
        }),
        ("month grid cell", |app| {
            (app.view, app.focus) = (View::Month, Focus::Calendar);
            press(app, KeyCode::Tab);
        }),
        ("week box", |app| {
            (app.view, app.focus) = (View::Week, Focus::Calendar);
            press(app, KeyCode::Tab);
        }),
    ];
    for (place, reach) in places {
        app.choose(0);
        reach(&mut app);
        let focus = app.focus;
        assert_eq!(
            chosen(&app).as_deref(),
            Some("Build the refund API"),
            "{place}"
        );
        press(&mut app, KeyCode::Char('v'));
        assert_eq!(
            shown(&app).as_deref(),
            Some("Build the refund API"),
            "{place}"
        );
        // Keys go to the box, not to the screen under it: `j` does not choose the next item
        press(&mut app, KeyCode::Char('j'));
        assert_eq!(
            chosen(&app).as_deref(),
            Some("Build the refund API"),
            "{place}"
        );
        assert_eq!(app.focus, focus, "{place}");
        // Esc closes it; the screen under it is as it was
        press(&mut app, KeyCode::Esc);
        assert_eq!(shown(&app), None, "{place}");
        assert_eq!(app.focus, focus, "{place}");
        // `o` closes it and has the main loop open the editor on the item's line (line 2), e.g. `nvim +2`
        press(&mut app, KeyCode::Char('v'));
        press(&mut app, KeyCode::Char('o'));
        assert_eq!(shown(&app), None, "{place}");
        assert!(std::mem::take(&mut app.open_editor), "{place}");
        let command =
            crate::external_editor::command(None, Some("nvim".into()), &path, app.editor_line);
        let args: Vec<_> = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            args,
            ["+2".to_string(), path.display().to_string()],
            "{place}"
        );
        app.editor_line = None;
    }
    clean_up(&path);
}

#[test]
fn q_v_and_enter_close_it_other_keys_do_nothing() {
    let (mut app, path) = app_with_task_file("detail-close", TEXT);
    for key in [KeyCode::Char('q'), KeyCode::Char('v'), KeyCode::Enter] {
        press(&mut app, KeyCode::Char('v'));
        // Keys that would write or move under it do nothing
        for other in [KeyCode::Char(' '), KeyCode::Char('d'), KeyCode::Char('l')] {
            press(&mut app, other);
        }
        assert_eq!(shown(&app).as_deref(), Some("Build the refund API"));
        assert_eq!(std::fs::read_to_string(&path).expect("read"), TEXT);
        press(&mut app, key);
        assert_eq!(shown(&app), None, "{key:?}");
        assert!(app.editor().is_none(), "{key:?}");
    }
    clean_up(&path);
}

#[test]
fn j_and_k_scroll_it_down_to_its_last_line() {
    // 40 × 13: the box is 36 wide (30 for the text) and 9 tall (5 lines show); the text is the title,
    // when, a blank line, the field, a blank line and 6 body lines = 11 lines, so it scrolls 6
    let text = "- [ ] Pack owner:Sam @2026-10-17\n  one\n  two\n  three\n  four\n  five\n  six\n";
    let (mut app, path) = app_with_task_file("detail-scroll", text);
    app.screen = Rect::new(0, 0, 40, 13);
    press(&mut app, KeyCode::Char('v'));
    let scroll = |app: &App| app.detail().map(|(detail, _)| detail.scroll);
    press(&mut app, KeyCode::Char('k'));
    assert_eq!(scroll(&app), Some(0));
    for _ in 0..10 {
        press(&mut app, KeyCode::Char('j'));
    }
    assert_eq!(scroll(&app), Some(6));
    press(&mut app, KeyCode::Up);
    assert_eq!(scroll(&app), Some(5));
    press(&mut app, KeyCode::Down);
    assert_eq!(scroll(&app), Some(6));
    clean_up(&path);
}

#[test]
fn e_closes_it_and_edits_the_same_item() {
    let (mut app, path) = app_with_task_file("detail-e", TEXT);
    press(&mut app, KeyCode::Char('v'));
    press(&mut app, KeyCode::Char('e'));
    assert_eq!(shown(&app), None);
    // The editor holds its line (today is selected, so without its date); the chosen item is the same
    assert_eq!(
        app.editor().map(|editor| editor.input.value()),
        Some("- [ ] Build the refund API owner:Sam !!")
    );
    assert_eq!(chosen(&app).as_deref(), Some("Build the refund API"));
    clean_up(&path);
}

#[test]
fn a_change_made_elsewhere_follows_the_item_or_closes_the_box() {
    let (mut app, path) = app_with_task_file("detail-reload", TEXT);
    // `refresh_tasks` reads the file when its modified time is not the one it saw: forget that time after
    // each write
    let write = |text: &str| std::fs::write(&path, text).expect("write");
    press(&mut app, KeyCode::Char('v'));
    // A line added above it, and its body changed (two places at once): the same item, with the new body
    let text = "# Work\n- [ ] Call the bank @2026-10-18\n- [ ] Build the refund API owner:Sam !! @2026-10-17\n      Refunds go through the ledger.\n      ref: mail from Sarah\n- [ ] Write tests @2026-10-17\n";
    write(text);
    app.tasks_modified = None;
    app.refresh_tasks();
    let (detail, item) = app.detail().expect("still open");
    assert_eq!(
        (detail.line, item.title.as_str()),
        (3, "Build the refund API")
    );
    assert_eq!(item.body.len(), 2);
    // One line removed above it: followed by its line number
    let text = text.replace("- [ ] Call the bank @2026-10-18\n", "");
    write(&text);
    app.tasks_modified = None;
    app.refresh_tasks();
    assert_eq!(app.detail().map(|(detail, _)| detail.line), Some(2));
    // Another item reading exactly the same added below: still this one (its line is followed)
    let text = format!("{text}- [ ] Build the refund API owner:Sam !! @2026-10-17\n");
    write(&text);
    app.tasks_modified = None;
    app.refresh_tasks();
    assert_eq!(app.detail().map(|(detail, _)| detail.line), Some(2));
    // Changed in two places, so its line cannot be followed, and two items read the same: it closes
    // rather than guess
    let twice = format!("- Standup @2026-10-17\n{text}");
    write(&twice.replace("ref: mail from Sarah", "ref: mail from Kim"));
    app.tasks_modified = None;
    app.refresh_tasks();
    assert_eq!(shown(&app), None);
    // Its own line changed elsewhere (the owner): it closes rather than show what may be another item
    write(&text);
    app.tasks_modified = None;
    app.refresh_tasks();
    press(&mut app, KeyCode::Char('v'));
    assert_eq!(app.detail().map(|(detail, _)| detail.line), Some(2));
    write(&text.replace("owner:Sam", "owner:Kim"));
    app.tasks_modified = None;
    app.refresh_tasks();
    assert_eq!(shown(&app), None);
    // Deleted elsewhere: closes, and keys go to the screen again
    press(&mut app, KeyCode::Char('v'));
    assert!(shown(&app).is_some());
    write("# Work\n- [ ] Write tests @2026-10-17\n");
    app.tasks_modified = None;
    app.refresh_tasks();
    assert_eq!(shown(&app), None);
    assert!(matches!(app.mode, Mode::Normal));
    clean_up(&path);
}
