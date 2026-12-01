//! The day page's notes: one free-text file, `notes.md` next to the task file, typed in the right half of the
//! day page (`5`). Nothing to save by hand: the text is written a moment after typing stops (`SAVE_AFTER`),
//! when the keyboard leaves the notes and when roh-cal quits; changes saved to the file elsewhere (e.g. in
//! Obsidian) are read back in while nothing typed is waiting to be saved

use super::{App, Focus, Notice};
use crate::{files, ui};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::style::{Modifier, Style};
use ratatui_textarea::{CursorMove, DataCursor, TextArea, WrapMode};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

/// How long after the last change the notes are saved
pub const SAVE_AFTER: Duration = Duration::from_secs(1);

/// The notes: the text box and the file behind it
pub struct Notes {
    /// The text box (ratatui-textarea): the text, the cursor, the scroll, undo
    pub text_area: TextArea<'static>,
    /// Where the notes are saved; `None` = nowhere (no task file path, tests, or the file could not be read)
    path: Option<PathBuf>,
    /// The text as last read from or written to the file
    saved: String,
    /// The file's modification time then: another one = changed elsewhere
    modified: Option<SystemTime>,
    /// When the text last changed without being saved yet; `None` = nothing waiting to be saved
    changed: Option<Instant>,
}

impl Default for Notes {
    fn default() -> Self {
        Self::with_text(None, String::new())
    }
}

impl std::fmt::Debug for Notes {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Notes")
            .field("path", &self.path)
            .field("text", &self.text())
            .field("changed", &self.changed)
            .finish_non_exhaustive()
    }
}

impl Notes {
    /// The notes saved at `path`: its text, or empty when the file is not there yet (it is written once
    /// something is typed). A file that cannot be read gives empty notes that are never saved (so they cannot
    /// write over it), and the error
    pub fn open(path: PathBuf) -> (Self, Option<ErrorKind>) {
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                let modified = modified(&path);
                let mut notes = Self::with_text(Some(path), text);
                notes.modified = modified;
                (notes, None)
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {
                (Self::with_text(Some(path), String::new()), None)
            }
            Err(error) => (Self::default(), Some(error.kind())),
        }
    }

    /// Notes showing `text`, saved to `path`, the cursor at the top
    fn with_text(path: Option<PathBuf>, text: String) -> Self {
        let mut text_area = text_area(&text);
        text_area.move_cursor(CursorMove::Top);
        Self {
            text_area,
            path,
            saved: text,
            modified: None,
            changed: None,
        }
    }

    /// The whole text, lines joined by `\n` (a file ending in a newline has an empty last line, so it still
    /// ends in one)
    pub fn text(&self) -> String {
        self.text_area.lines().join("\n")
    }

    /// Whether something typed is waiting to be saved
    pub fn unsaved(&self) -> bool {
        self.changed.is_some()
    }

    /// Whether the notes are in their file (it is there, as read or last written)
    pub fn on_disk(&self) -> bool {
        self.modified.is_some()
    }

    /// A key typed into the notes at time `now` (ratatui-textarea's keys: letters, `Enter`, `Backspace`,
    /// arrows, `Ctrl+U` undo…); a change waits `SAVE_AFTER` to be saved
    pub fn type_key(&mut self, key: KeyEvent, now: Instant) {
        if self.text_area.input(key) {
            self.changed = Some(now);
        }
    }

    /// When the next save is due (`None` = nothing to save), so the main loop wakes up for it
    pub fn save_due(&self) -> Option<Instant> {
        self.changed.map(|changed| changed + SAVE_AFTER)
    }

    /// Saves what is waiting to be saved; with nowhere to save, it is just dropped. A text that is the same
    /// as the file's is not written again
    pub fn save(&mut self) -> std::io::Result<()> {
        if self.changed.is_none() {
            return Ok(());
        }
        let Some(path) = &self.path else {
            self.changed = None;
            return Ok(());
        };
        let text = self.text();
        if text != self.saved {
            files::write_atomically(path, &text)?;
            self.modified = modified(path);
            self.saved = text;
        }
        self.changed = None;
        Ok(())
    }

    /// Reads the file again if it was changed elsewhere since it was last read or written, unless something
    /// typed is waiting to be saved (that is written over it). The cursor stays on the same line and column
    /// as far as the new text goes
    pub fn reload(&mut self) {
        if self.changed.is_some() {
            return;
        }
        let Some(path) = &self.path else {
            return;
        };
        let now = modified(path);
        if now == self.modified {
            return;
        }
        let Ok(text) = std::fs::read_to_string(path) else {
            return;
        };
        self.modified = now;
        if text == self.saved {
            return;
        }
        let DataCursor(row, column) = self.text_area.cursor();
        let mut text_area = text_area(&text);
        let row = u16::try_from(row).unwrap_or(u16::MAX);
        let column = u16::try_from(column).unwrap_or(u16::MAX);
        // Jump clamps to the last line and the end of the line
        text_area.move_cursor(CursorMove::Jump(row, column));
        self.text_area = text_area;
        self.saved = text;
    }
}

/// A text box holding `text`: long lines wrap at a word (a word too long for the box, at a character); no
/// underline on the cursor's line and no cursor of its own (the terminal's cursor shows where typing goes,
/// `ui::notes::render`); selected text (`Shift` + arrows) in reverse video
fn text_area(text: &str) -> TextArea<'static> {
    let mut text_area = TextArea::new(text.split('\n').map(str::to_string).collect());
    text_area.set_wrap_mode(WrapMode::WordOrGlyph);
    text_area.set_cursor_line_style(Style::new());
    text_area.set_cursor_style(Style::new());
    text_area.set_selection_style(Style::new().add_modifier(Modifier::REVERSED));
    text_area
}

/// The file's modification time; `None` when it is not there (or it cannot be read)
fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
}

impl App {
    /// Keys while the notes have the keyboard: typing goes into them, except `Esc` (back to the day's list),
    /// `Tab` / `Shift+Tab` (the next / previous pane) and `Ctrl+C` (quit); leaving the notes saves them
    pub(super) fn handle_notes_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.should_quit = true;
            }
            KeyCode::Esc => self.focus = Focus::Day,
            KeyCode::Tab => self.next_focus(),
            KeyCode::BackTab => self.previous_focus(),
            _ => self.notes.type_key(key, Instant::now()),
        }
        if self.focus != Focus::Notes {
            self.save_notes();
        }
    }

    /// A left click at (`column`, `row`) on the notes box: the keyboard goes to the notes, and on the text the
    /// cursor goes where it was clicked (a selection is let go)
    pub(super) fn click_notes(&mut self, column: u16, row: u16) {
        self.focus = Focus::Notes;
        if let Some((line, character)) = ui::notes_text_at(self, column, row) {
            let to_u16 = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
            let text_area = &mut self.notes.text_area;
            text_area.cancel_selection();
            text_area.move_cursor(CursorMove::Jump(to_u16(line), to_u16(character)));
        }
    }

    /// The wheel while the notes have the keyboard: the text scrolls a row down (`step` = 1) / up (-1); the
    /// cursor stays on screen
    pub(super) fn scroll_notes(&mut self, step: i8) {
        self.notes.text_area.scroll((i16::from(step), 0));
    }

    /// Saves the notes if anything typed is waiting; a failure is said on the bottom row (and it is tried
    /// again at the next save)
    pub(super) fn save_notes(&mut self) {
        if let Err(error) = self.notes.save() {
            self.notice = Some(Notice::NotesFailed(error.kind()));
        }
    }

    /// Main loop: saves the notes once `SAVE_AFTER` has passed since the last change (by `now`) or the
    /// keyboard has left them (a click elsewhere, a tab), and reads them back in when they were changed
    /// elsewhere
    pub(crate) fn keep_notes(&mut self, now: Instant) {
        let due = self.notes.save_due().is_some_and(|due| now >= due);
        if due || self.focus != Focus::Notes {
            self.save_notes();
        }
        self.notes.reload();
    }
}

#[cfg(test)]
mod tests;
