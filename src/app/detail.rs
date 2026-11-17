//! The detail box (`v` on the chosen item): what the lists leave out, its fields and its body, like
//! `git show` after `git log --oneline` (drawing is in `ui::detail`)

use super::{App, Mode};
use crate::tasks::Item;
use crate::ui;
use ratatui::crossterm::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};

/// The open detail box: which item (its line number in the task file and the line as read, so a reload
/// can follow it or tell it is gone) and how many lines it is scrolled down
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detail {
    /// The item's line number (from 1)
    pub line: usize,
    /// The item's line as read when the box opened (`Item::line_text`)
    pub text: String,
    /// Lines scrolled down
    pub scroll: u16,
}

impl App {
    /// The open detail box and its item; `None` while it is closed
    pub fn detail(&self) -> Option<(&Detail, &Item)> {
        let Mode::Detail(detail) = &self.mode else {
            return None;
        };
        let item = self
            .items
            .iter()
            .find(|item| item.line == detail.line && item.line_text == detail.text)?;
        Some((detail, item))
    }

    /// `v` on the chosen item (the agenda, the day popup, the tasks page, a month grid cell, a week box):
    /// opens its detail box; text dragged over in the day popup is let go of (as with any key), so letting
    /// the button go after closing the box with a click does not copy it again
    pub(super) fn open_detail(&mut self) {
        self.day_drag = None;
        if let Some(item) = self.chosen_item() {
            self.mode = Mode::Detail(Detail {
                line: item.line,
                text: item.line_text.clone(),
                scroll: 0,
            });
        }
    }

    /// Keyboard in the detail box: `j` `k` (`↓` `↑`) scroll a line, `e` closes it and edits the item's
    /// line, `o` closes it and opens the task file in the user's editor on the item's line (to write its
    /// body), `Esc` `q` `v` `Enter` close it; other keys do nothing (the screen under it gets none)
    pub(super) fn handle_detail_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('j') | KeyCode::Down => self.scroll_detail(1),
            KeyCode::Char('k') | KeyCode::Up => self.scroll_detail(-1),
            KeyCode::Char('e') => {
                let item = self.detail().map(|(_, item)| item.clone());
                self.mode = Mode::Normal;
                if let Some(item) = item {
                    self.edit_item(item);
                }
            }
            KeyCode::Char('o') => {
                if let Mode::Detail(detail) = &self.mode {
                    self.editor_line = Some(detail.line);
                    self.open_editor = true;
                }
                self.mode = Mode::Normal;
            }
            KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q' | 'v') => self.mode = Mode::Normal,
            _ => {}
        }
    }

    /// Mouse while the detail box is open: the wheel scrolls it, a left click outside closes it; nothing else
    /// does anything (the screen under it gets nothing either)
    pub(super) fn handle_detail_mouse(&mut self, mouse: MouseEvent) {
        match mouse.kind {
            MouseEventKind::ScrollDown => self.scroll_detail(1),
            MouseEventKind::ScrollUp => self.scroll_detail(-1),
            MouseEventKind::Down(MouseButton::Left)
                if !ui::detail_contains(self, mouse.column, mouse.row) =>
            {
                self.mode = Mode::Normal;
            }
            _ => {}
        }
    }

    /// Scrolls the detail box `lines` down (negative = up), not past its last line; it starts from what
    /// the box shows now (after the screen grew, that is less than the scroll it remembers)
    fn scroll_detail(&mut self, lines: i16) {
        let most = ui::detail_max_scroll(self);
        if let Mode::Detail(detail) = &mut self.mode {
            detail.scroll = detail
                .scroll
                .min(most)
                .saturating_add_signed(lines)
                .min(most);
        }
    }

    /// After the task file was read again: the detail box's line follows the lines added or removed above
    /// it (`map`, see `edit::line_map`); 0 when `map` cannot tell (see `find_detail_item`)
    pub(super) fn remap_detail(&mut self, map: impl Fn(usize) -> Option<usize>) {
        if let Mode::Detail(detail) = &mut self.mode {
            detail.line = map(detail.line).unwrap_or(0);
        }
    }

    /// After new items came in: when the detail box's line no longer holds its item (`line_map` follows
    /// only one changed run of lines), the one item whose line reads the same is it; with none (deleted, or
    /// its line changed elsewhere) or more than one, the box closes, so it never shows another item and no
    /// box that shows nothing keeps taking the keys
    pub(super) fn find_detail_item(&mut self) {
        let Mode::Detail(detail) = &self.mode else {
            return;
        };
        if self.detail().is_some() {
            return;
        }
        let mut same = self
            .items
            .iter()
            .filter(|item| item.line_text == detail.text);
        let line = match (same.next(), same.next()) {
            (Some(item), None) => Some(item.line),
            _ => None,
        };
        match (line, &mut self.mode) {
            (Some(line), Mode::Detail(detail)) => detail.line = line,
            _ => self.mode = Mode::Normal,
        }
    }
}

#[cfg(test)]
mod tests;
