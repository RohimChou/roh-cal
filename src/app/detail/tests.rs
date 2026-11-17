use super::super::write::tests::{app_with_task_file, clean_up};
use super::super::{Focus, TaskRow, TextSpot, View};
use super::*;
use crate::test_utils::{mouse, press};
use ratatui::crossterm::event::{MouseButton, MouseEventKind};
use ratatui::layout::{Position, Rect};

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

/// Draws `app` on `app.screen`, as the main loop does before taking a click (mouse positions are worked out
/// from what was last drawn)
fn draw(app: &mut App) {
    let screen = app.screen;
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(
        screen.width,
        screen.height,
    ))
    .expect("terminal");
    terminal.draw(|frame| ui::render(frame, app)).expect("draw");
}

/// The first (`column`, `row`) on `app.screen` where `hit` says yes, reading left to right, top to bottom
fn spot(app: &App, hit: impl Fn(u16, u16) -> bool) -> (u16, u16) {
    let screen = app.screen;
    (screen.top()..screen.bottom())
        .flat_map(|row| (screen.left()..screen.right()).map(move |column| (column, row)))
        .find(|&(column, row)| hit(column, row))
        .expect("on screen")
}

/// A right click at (`column`, `row`)
fn right_click(app: &mut App, (column, row): (u16, u16)) {
    mouse(app, MouseEventKind::Down(MouseButton::Right), column, row);
}

#[test]
fn a_right_click_on_an_item_chooses_it_and_opens_its_box() {
    let (mut app, path) = app_with_task_file("detail-right-click", TEXT);
    app.screen = Rect::new(0, 0, 80, 40);
    // The agenda: the second item
    draw(&mut app);
    let at = spot(&app, |column, row| {
        ui::click_at(&app, column, row) == Some(ui::Click::Item(1))
    });
    right_click(&mut app, at);
    assert_eq!(shown(&app).as_deref(), Some("Write tests"));
    assert_eq!(
        (app.focus, chosen(&app).as_deref()),
        (Focus::Agenda, Some("Write tests"))
    );
    press(&mut app, KeyCode::Esc);
    // A month grid cell and a week box: the item there; the keyboard moves into the cell
    for view in [View::Month, View::Week] {
        (app.view, app.focus) = (view, Focus::Calendar);
        draw(&mut app);
        let at = spot(&app, |column, row| {
            matches!(
                ui::click_at(&app, column, row),
                Some(ui::Click::CellItem { index: 1, .. })
            )
        });
        right_click(&mut app, at);
        assert_eq!(shown(&app).as_deref(), Some("Write tests"), "{view:?}");
        assert_eq!(app.focus, Focus::Cell, "{view:?}");
        press(&mut app, KeyCode::Esc);
    }
    // The tasks page: an item's row (not its `▸`); a heading's row opens nothing
    press(&mut app, KeyCode::Char('3'));
    draw(&mut app);
    let row_of = |app: &App, wanted: &str| {
        app.tasks_rows().iter().position(|row| match row {
            TaskRow::Item { index, .. } => app.items[*index].title == wanted,
            TaskRow::Heading { .. } => wanted.is_empty(),
        })
    };
    let (tests, heading) = (row_of(&app, "Write tests"), row_of(&app, ""));
    let at = spot(&app, |column, row| {
        ui::click_at(&app, column, row)
            == tests.map(|row| ui::Click::TaskRow {
                row,
                on_marker: false,
            })
    });
    right_click(&mut app, at);
    assert_eq!(shown(&app).as_deref(), Some("Write tests"));
    press(&mut app, KeyCode::Esc);
    draw(&mut app);
    let at = spot(&app, |column, row| {
        ui::click_at(&app, column, row)
            == heading.map(|row| ui::Click::TaskRow {
                row,
                on_marker: false,
            })
    });
    right_click(&mut app, at);
    assert_eq!(shown(&app), None);
    clean_up(&path);
}

#[test]
fn in_the_day_popup_a_right_click_opens_an_item_and_does_nothing_outside() {
    let (mut app, path) = app_with_task_file("detail-right-click-popup", TEXT);
    app.screen = Rect::new(0, 0, 80, 40);
    (app.view, app.focus) = (View::Month, Focus::Calendar);
    press(&mut app, KeyCode::Enter);
    draw(&mut app);
    // Outside the popup: the popup stays open and nothing under it is chosen
    let outside = spot(&app, |column, row| {
        !ui::day_area(&app).contains(Position::new(column, row))
            && matches!(
                ui::click_at(&app, column, row),
                Some(ui::Click::CellItem { .. })
            )
    });
    right_click(&mut app, outside);
    assert_eq!((app.focus, shown(&app)), (Focus::Day, None));
    assert_eq!(app.day_index, 0);
    // On its second item: chosen, and its box opens
    let at = spot(&app, |column, row| {
        ui::day_item_at(&app, column, row) == Some(1)
    });
    right_click(&mut app, at);
    assert_eq!(shown(&app).as_deref(), Some("Write tests"));
    assert_eq!((app.focus, app.day_index), (Focus::Day, 1));
    clean_up(&path);
}

#[test]
fn the_wheel_scrolls_the_box_and_a_click_outside_closes_it() {
    // 40 × 13 as in `j_and_k_scroll_it_down_to_its_last_line`: the box is x 2-37, y 2-10; it scrolls 6
    let text = "- [ ] Pack owner:Sam @2026-10-17\n  one\n  two\n  three\n  four\n  five\n  six\n";
    let (mut app, path) = app_with_task_file("detail-mouse", text);
    app.screen = Rect::new(0, 0, 40, 13);
    let selected = app.selected;
    press(&mut app, KeyCode::Char('v'));
    let scroll = |app: &App| app.detail().map(|(detail, _)| detail.scroll);
    // The wheel scrolls the box (wherever the mouse is), not the calendar under it
    for _ in 0..8 {
        mouse(&mut app, MouseEventKind::ScrollDown, 20, 6);
    }
    assert_eq!(scroll(&app), Some(6));
    mouse(&mut app, MouseEventKind::ScrollUp, 0, 0);
    assert_eq!((scroll(&app), app.selected), (Some(5), selected));
    // Clicks inside it (its border too) and right clicks anywhere do nothing
    for (button, column, row) in [
        (MouseButton::Left, 20, 6),
        (MouseButton::Left, 2, 2),
        (MouseButton::Left, 37, 10),
        (MouseButton::Right, 0, 12),
    ] {
        mouse(&mut app, MouseEventKind::Down(button), column, row);
        assert!(shown(&app).is_some(), "{button:?} {column} {row}");
    }
    // A left click outside closes it and does nothing else
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), 1, 6);
    assert_eq!((shown(&app), app.selected), (None, selected));
    clean_up(&path);
}

#[test]
fn opening_the_box_drops_text_dragged_over_in_the_popup() {
    let (mut app, path) = app_with_task_file("detail-drag", TEXT);
    app.screen = Rect::new(0, 0, 80, 40);
    (app.view, app.focus) = (View::Month, Focus::Calendar);
    press(&mut app, KeyCode::Enter);
    draw(&mut app);
    // Drag over the start of the first title and let go: that text is copied
    let at = |char| {
        spot(&app, |column, row| {
            ui::day_text_at(&app, column, row, false) == Some(TextSpot { item: 0, char })
        })
    };
    let ((column, row), (end, _)) = (at(0), at(4));
    mouse(
        &mut app,
        MouseEventKind::Down(MouseButton::Left),
        column,
        row,
    );
    mouse(&mut app, MouseEventKind::Drag(MouseButton::Left), end, row);
    mouse(&mut app, MouseEventKind::Up(MouseButton::Left), end, row);
    assert_eq!(app.to_copy.take().as_deref(), Some("Build"));
    // A right click opens that item's box: the marked text is let go of
    right_click(&mut app, (column, row));
    assert_eq!(shown(&app).as_deref(), Some("Build the refund API"));
    assert_eq!(app.day_selection(), None);
    // Closing the box with a click outside copies nothing again when the button comes up over the popup
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), 0, 39);
    mouse(&mut app, MouseEventKind::Up(MouseButton::Left), 0, 39);
    assert_eq!((shown(&app), app.to_copy.take()), (None, None));
    clean_up(&path);
}

#[test]
fn scrolling_after_the_screen_grew_starts_from_what_is_shown() {
    // 40 × 13 scrolls 6 (see `j_and_k_scroll_it_down_to_its_last_line`); at 40 × 16 the box is 12 tall
    // (8 lines show), so the 11 lines scroll 3 at most
    let text = "- [ ] Pack owner:Sam @2026-10-17\n  one\n  two\n  three\n  four\n  five\n  six\n";
    let (mut app, path) = app_with_task_file("detail-resize", text);
    app.screen = Rect::new(0, 0, 40, 13);
    press(&mut app, KeyCode::Char('v'));
    for _ in 0..10 {
        press(&mut app, KeyCode::Char('j'));
    }
    app.screen = Rect::new(0, 0, 40, 16);
    // The box now shows the text scrolled 3; `k` moves it one line up from there
    press(&mut app, KeyCode::Char('k'));
    assert_eq!(app.detail().map(|(detail, _)| detail.scroll), Some(2));
    clean_up(&path);
}

#[test]
fn in_the_day_popup_a_right_click_on_a_side_menu_calendar_still_shows_only_it() {
    // 140 wide: the side menu is on screen, left of the month grid and the popup
    let (mut app, path) = app_with_task_file("detail-right-click-calendar", TEXT);
    app.screen = Rect::new(0, 0, 140, 40);
    (app.view, app.focus) = (View::Month, Focus::Calendar);
    press(&mut app, KeyCode::Enter);
    draw(&mut app);
    let calendar = spot(&app, |column, row| {
        matches!(ui::click_at(&app, column, row), Some(ui::Click::Group(_)))
    });
    // As without the popup: the keyboard moves to that calendar in the side menu (which closes the popup)
    right_click(&mut app, calendar);
    assert_eq!((app.focus, shown(&app)), (Focus::Side, None));
    clean_up(&path);
}
