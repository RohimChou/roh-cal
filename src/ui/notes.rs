//! The day page's notes: the right half, next to the selected day's items. The text box is
//! ratatui-textarea's; the terminal's own cursor shows where typing goes (so an input method's candidate
//! window opens there too)

use crate::app::{App, Focus, Mode};
use ratatui::{
    Frame,
    layout::{Margin, Position, Rect},
    style::Style,
    text::Line,
    widgets::{Block, BorderType},
};

/// Where the text goes inside the notes box on `area`: the border taken off, and a blank cell left and
/// right
pub fn text_area(area: Rect) -> Rect {
    Block::bordered().inner(area).inner(Margin::new(1, 0))
}

/// Which place in the text a click at (`column`, `row`) points at, as (line, character): the character
/// drawn there, counting the wrapped rows and the scroll; right of a line's end, its end; below the last
/// line, the last line. `None` outside the text's area (on the border, in the blank cell beside it)
pub fn text_at(app: &App, area: Rect, column: u16, row: u16) -> Option<(usize, usize)> {
    let inner = text_area(area);
    if !inner.contains(Position::new(column, row)) {
        return None;
    }
    let notes = &app.notes.text_area;
    let (top, left) = notes.scroll_offset();
    let spot = notes.screen_to_data(
        usize::from(row - inner.y + top),
        usize::from(column - inner.x + left),
    );
    Some((spot.0, spot.1))
}

/// Draws the notes box on `area` (the day page's right half): a rounded border, in the focus color while
/// the notes have the keyboard, titled 「 筆記 」; on the bottom border's right, 「還沒存」 while something
/// typed waits to be saved, 「已存」 once the file is there. The text wraps at the box's width; while empty, a
/// gray line says what the box is for. The terminal's cursor sits where typing goes while the notes have
/// the keyboard (and no box is open over them)
pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let texts = app.lang.texts();
    let focused = app.focus == Focus::Notes;
    let mut block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(if focused { theme.focus } else { theme.line }))
        .title_top(Line::styled(texts.notes_title, Style::new().fg(theme.text)));
    let state = if app.notes.unsaved() {
        Some(texts.notes_unsaved)
    } else if app.notes.on_disk() {
        Some(texts.notes_saved)
    } else {
        None
    };
    if let Some(state) = state {
        block =
            block.title_bottom(Line::styled(state, Style::new().fg(theme.muted)).right_aligned());
    }
    frame.render_widget(block, area);
    let inner = text_area(area);
    let notes = &app.notes.text_area;
    if notes.is_empty() {
        frame.render_widget(
            Line::styled(texts.notes_placeholder, Style::new().fg(theme.muted)),
            inner,
        );
    } else {
        frame.render_widget(notes, inner);
        // The text in the theme's text color (the box draws it in the terminal's own)
        frame
            .buffer_mut()
            .set_style(inner, Style::new().fg(theme.text));
    }
    if focused && matches!(app.mode, Mode::Normal) {
        // Recorded while drawing: how far the text is scrolled, and where the cursor is in the wrapped text
        let (top, left) = notes.scroll_offset();
        let cursor = notes.screen_cursor();
        let to_u16 = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
        let x = inner.x + to_u16(cursor.col).saturating_sub(left);
        let y = inner.y + to_u16(cursor.row).saturating_sub(top);
        if inner.contains(Position::new(x, y)) {
            frame.set_cursor_position(Position::new(x, y));
        }
    }
}
