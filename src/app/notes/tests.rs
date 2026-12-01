use super::*;
use crate::app::View;
use crate::test_utils::press;
use crate::texts::Lang;
use jiff::civil::date;
use ratatui::layout::Rect;
use std::fs::{self, File};

/// A key press with no modifiers
fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::from(code)
}

/// Types `text` into `notes` at time `now`, one key per character (`\n` = Enter)
fn type_into(notes: &mut Notes, text: &str, now: Instant) {
    for character in text.chars() {
        let code = match character {
            '\n' => KeyCode::Enter,
            other => KeyCode::Char(other),
        };
        notes.type_key(key(code), now);
    }
}

/// `notes.md` in an empty temp folder named after the test
fn notes_path(name: &str) -> PathBuf {
    let dir = files::test_dir(name);
    fs::create_dir_all(&dir).expect("make the temp folder");
    dir.join("notes.md")
}

/// Moves `path`'s modification time a minute back, so a write right after it surely gets another one
fn age(path: &Path) {
    let earlier = SystemTime::now() - Duration::from_secs(60);
    File::options()
        .write(true)
        .open(path)
        .and_then(|file| file.set_modified(earlier))
        .expect("set the modification time");
}

#[test]
fn notes_are_saved_a_second_after_typing_stops() {
    // No file yet: empty notes, nothing on disk; the file is written once something is typed and a second
    // has passed since the last key, not before
    let path = notes_path("notes-save");
    let (mut notes, error) = Notes::open(path.clone());
    assert_eq!(error, None);
    assert_eq!(notes.text(), "");
    assert!(!notes.on_disk() && !notes.unsaved());
    let start = Instant::now();
    type_into(&mut notes, "Call Sam\n中文 ok", start);
    assert_eq!(notes.text(), "Call Sam\n中文 ok");
    assert!(notes.unsaved());
    assert_eq!(notes.save_due(), Some(start + SAVE_AFTER));
    // Moving the cursor is not a change: the save stays due a second after the last typed character
    notes.type_key(key(KeyCode::Left), start + Duration::from_millis(500));
    assert_eq!(notes.save_due(), Some(start + SAVE_AFTER));
    notes.save().expect("save");
    assert_eq!(
        fs::read_to_string(&path).expect("read"),
        "Call Sam\n中文 ok"
    );
    assert!(notes.on_disk() && !notes.unsaved());
    // Typed, then undone back to what is in the file: nothing to write, but nothing waits either
    age(&path);
    type_into(&mut notes, "x", start);
    notes.type_key(
        KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL),
        start,
    );
    assert_eq!(notes.text(), "Call Sam\n中文 ok");
    notes.save().expect("save");
    assert!(!notes.unsaved());
    // Not written: the file keeps the earlier time it was given
    let on_disk = fs::metadata(&path).and_then(|meta| meta.modified()).ok();
    assert!(on_disk < notes.modified);
}

#[test]
fn a_notes_file_comes_back_exactly_as_it_was() {
    // A file ending in a newline: its last line is empty, so saving it again keeps the newline; the cursor
    // starts at the top
    let path = notes_path("notes-round-trip");
    fs::write(&path, "first\n\nthird\n").expect("write");
    let (mut notes, _) = Notes::open(path.clone());
    assert_eq!(notes.text(), "first\n\nthird\n");
    assert_eq!(notes.text_area.cursor(), DataCursor(0, 0));
    assert!(notes.on_disk());
    type_into(&mut notes, "0 ", Instant::now());
    notes.save().expect("save");
    assert_eq!(
        fs::read_to_string(&path).expect("read"),
        "0 first\n\nthird\n"
    );
}

#[test]
fn notes_changed_elsewhere_are_read_back_in_unless_typing_waits() {
    let path = notes_path("notes-reload");
    fs::write(&path, "one\ntwo three\n").expect("write");
    age(&path);
    let (mut notes, _) = Notes::open(path.clone());
    notes.text_area.move_cursor(CursorMove::Jump(1, 7));
    // Saved elsewhere (e.g. in Obsidian): read back in; the cursor stays on its line, at most at its end
    fs::write(&path, "one\nTWO\nthree\n").expect("write");
    notes.reload();
    assert_eq!(notes.text(), "one\nTWO\nthree\n");
    assert_eq!(notes.text_area.cursor(), DataCursor(1, 3));
    assert!(!notes.unsaved());
    // Not changed since: nothing happens (the cursor moved since stays)
    notes.text_area.move_cursor(CursorMove::Jump(0, 0));
    notes.reload();
    assert_eq!(notes.text_area.cursor(), DataCursor(0, 0));
    // Typed here and changed elsewhere before the save: what was typed is kept and written over it
    age(&path);
    type_into(&mut notes, "> ", Instant::now());
    fs::write(&path, "elsewhere\n").expect("write");
    notes.reload();
    assert_eq!(notes.text(), "> one\nTWO\nthree\n");
    notes.save().expect("save");
    assert_eq!(
        fs::read_to_string(&path).expect("read"),
        "> one\nTWO\nthree\n"
    );
}

#[test]
fn a_notes_file_that_cannot_be_read_is_never_written() {
    // A folder where the file should be: reading it fails, so the notes are empty and go nowhere
    let path = notes_path("notes-unreadable");
    fs::create_dir_all(&path).expect("make a folder");
    let (mut notes, error) = Notes::open(path.clone());
    assert!(error.is_some());
    type_into(&mut notes, "typed", Instant::now());
    notes.save().expect("nothing to write");
    assert!(!notes.unsaved());
    assert!(path.is_dir());
}

#[test]
fn the_notes_take_every_key_but_the_ones_that_leave_them() {
    // Day page, Tab: the keyboard goes to the notes; there `q`, `1`, `?` and `j` are typed, not keys
    let path = notes_path("notes-keys");
    let mut app = App::new(Lang::En, date(2026, 10, 17), Vec::new());
    app.notes = Notes::open(path.clone()).0;
    press(&mut app, KeyCode::Char('5'));
    press(&mut app, KeyCode::Tab);
    assert_eq!(app.focus, Focus::Notes);
    for character in ['q', '1', '?', 'j'] {
        press(&mut app, KeyCode::Char(character));
    }
    assert!(!app.should_quit);
    assert_eq!((app.view, app.notes.text().as_str()), (View::Day, "q1?j"));
    assert!(app.notes.unsaved());
    // Esc: back to the day's list, and the notes are saved right away
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.focus, Focus::Day);
    assert_eq!(fs::read_to_string(&path).expect("read"), "q1?j");
    // Leaving another way (a click, a tab): the main loop saves them on its next round
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Char('!'));
    app.focus = Focus::Day;
    app.keep_notes(Instant::now());
    assert_eq!(fs::read_to_string(&path).expect("read"), "q1?j!");
    // While the keyboard stays in them, only once a second has passed since the last key
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Char('?'));
    app.keep_notes(Instant::now());
    assert!(app.notes.unsaved());
    app.keep_notes(Instant::now() + SAVE_AFTER);
    assert_eq!(fs::read_to_string(&path).expect("read"), "q1?j!?");
    // Ctrl+C quits from the notes too
    press(&mut app, KeyCode::Char('c'));
    app.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
    assert!(app.should_quit);
}

#[test]
fn tab_on_the_day_page_goes_list_notes_side_menu() {
    // Wide enough for the side menu: Tab list → notes → side menu → list; Shift+Tab the other way round.
    // Narrow: list ⇄ notes
    let mut app = App::new(Lang::En, date(2026, 10, 17), Vec::new());
    app.screen = Rect::new(0, 0, 130, 20);
    press(&mut app, KeyCode::Char('5'));
    for focus in [Focus::Notes, Focus::Side, Focus::Day] {
        press(&mut app, KeyCode::Tab);
        assert_eq!(app.focus, focus);
    }
    for focus in [Focus::Side, Focus::Notes, Focus::Day] {
        press(&mut app, KeyCode::BackTab);
        assert_eq!(app.focus, focus);
    }
    app.screen = Rect::new(0, 0, 80, 20);
    for focus in [Focus::Notes, Focus::Day, Focus::Notes] {
        press(&mut app, KeyCode::Tab);
        assert_eq!(app.focus, focus);
    }
    press(&mut app, KeyCode::BackTab);
    assert_eq!(app.focus, Focus::Day);
    press(&mut app, KeyCode::BackTab);
    assert_eq!(app.focus, Focus::Notes);
}

/// The day page on an 80 × 10 screen with `text` in the notes: the notes box at x 40-79, y 1-8, its text
/// at x 42-77, y 2-7
fn day_page_with_notes(text: &str) -> App {
    let mut app = App::new(Lang::En, date(2026, 10, 17), Vec::new());
    app.screen = Rect::new(0, 0, 80, 10);
    app.notes = Notes::with_text(None, text.to_string());
    press(&mut app, KeyCode::Char('5'));
    app
}

/// Draws `app` once (the text box records its scroll while drawing, as in the main loop)
fn draw(app: &mut App) {
    let mut terminal =
        ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 10)).expect("terminal");
    terminal
        .draw(|frame| crate::ui::render(frame, app))
        .expect("draw");
}

#[test]
fn clicking_the_notes_puts_the_cursor_there() {
    use crate::test_utils::mouse;
    use ratatui::crossterm::event::{MouseButton, MouseEventKind};
    let click = MouseEventKind::Down(MouseButton::Left);
    let mut app = day_page_with_notes("first line\nsecond");
    draw(&mut app);
    // On 「second」's 「o」 (x 42 + 3, y 2 + 1): the keyboard goes to the notes, the cursor before that character
    mouse(&mut app, click, 45, 3);
    assert_eq!(app.focus, Focus::Notes);
    assert_eq!(app.notes.text_area.cursor(), DataCursor(1, 3));
    // Right of a line's end: its end; below the last line: on the last line
    mouse(&mut app, click, 70, 2);
    assert_eq!(app.notes.text_area.cursor(), DataCursor(0, 10));
    mouse(&mut app, click, 44, 6);
    assert_eq!(app.notes.text_area.cursor(), DataCursor(1, 2));
    // On the top border: the keyboard comes in, the cursor stays (the left border is the line between the
    // list and the notes, which drags)
    app.focus = Focus::Day;
    mouse(&mut app, click, 50, 1);
    assert_eq!(app.focus, Focus::Notes);
    assert_eq!(app.notes.text_area.cursor(), DataCursor(1, 2));
    // A click on the day's list takes the keyboard back there
    mouse(&mut app, click, 5, 3);
    assert_eq!(app.focus, Focus::Day);
}

#[test]
fn the_wheel_scrolls_the_notes_while_they_have_the_keyboard() {
    // 30 lines, 6 rows on screen. Keyboard on the list: the wheel moves the list's choice, the notes stay
    use crate::test_utils::mouse;
    use ratatui::crossterm::event::MouseEventKind;
    let text: Vec<String> = (0..30).map(|line| line.to_string()).collect();
    let mut app = day_page_with_notes(&text.join("\n"));
    draw(&mut app);
    mouse(&mut app, MouseEventKind::ScrollDown, 60, 4);
    draw(&mut app);
    assert_eq!(app.notes.text_area.scroll_offset(), (0, 0));
    // In the notes: three rows down, one back up. The cursor stays on screen: on line 0, it is pushed to the
    // top line 3; back up, line 3 is still on screen, so it stays
    app.focus = Focus::Notes;
    for _ in 0..3 {
        mouse(&mut app, MouseEventKind::ScrollDown, 60, 4);
    }
    assert_eq!(app.notes.text_area.cursor(), DataCursor(3, 0));
    mouse(&mut app, MouseEventKind::ScrollUp, 60, 4);
    draw(&mut app);
    assert_eq!(app.notes.text_area.scroll_offset(), (2, 0));
    assert_eq!(app.notes.text_area.cursor(), DataCursor(3, 0));
}

#[test]
fn dragging_the_line_between_the_list_and_the_notes_changes_their_widths() {
    use crate::test_utils::mouse;
    use ratatui::crossterm::event::{MouseButton, MouseEventKind};
    let press = MouseEventKind::Down(MouseButton::Left);
    let drag = MouseEventKind::Drag(MouseButton::Left);
    let release = MouseEventKind::Up(MouseButton::Left);
    // 80 wide, half and half: the list's right border at x 39, the notes' left border at x 40; either one
    // can be grabbed
    let dir = files::test_dir("notes-split");
    let config = dir.join("config.toml");
    let mut app = day_page_with_notes("");
    app.config_path = Some(config.clone());
    mouse(&mut app, press, 40, 4);
    // Dragged to x 47: the list's right border goes there, 48 of 80 cells = 60%; the keyboard stays where
    // it was, and nothing is saved until letting go
    mouse(&mut app, drag, 47, 4);
    assert_eq!(app.settings.day_page.list_percent, 60);
    assert_eq!(app.focus, Focus::Day);
    assert!(!config.exists());
    mouse(&mut app, release, 47, 4);
    assert_eq!(
        fs::read_to_string(&config).expect("saved"),
        "[day_page]\nlist_percent = 60\n"
    );
    // Too far either way: it stops at 20% / 80%
    mouse(&mut app, press, 47, 4);
    mouse(&mut app, drag, 2, 4);
    assert_eq!(app.settings.day_page.list_percent, 20);
    mouse(&mut app, drag, 79, 4);
    assert_eq!(app.settings.day_page.list_percent, 80);
    mouse(&mut app, release, 79, 4);
    // A double click on the line: back to half and half, saved
    mouse(&mut app, press, 63, 4);
    mouse(&mut app, release, 63, 4);
    mouse(&mut app, press, 63, 4);
    mouse(&mut app, release, 63, 4);
    assert_eq!(app.settings.day_page.list_percent, 50);
    assert_eq!(
        fs::read_to_string(&config).expect("saved"),
        "[day_page]\nlist_percent = 50\n"
    );
}
