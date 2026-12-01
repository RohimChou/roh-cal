//! The day page's notes: the right half, next to the selected day's items

use crate::app::App;
use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    text::Line,
    widgets::{Block, BorderType},
};

/// Draws the notes box on `area` (the day page's right half): a rounded border in the `line` color, titled
/// 「 筆記 」
pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(theme.line))
        .title_top(Line::styled(
            app.lang.texts().notes_title,
            Style::new().fg(theme.text),
        ));
    frame.render_widget(block, area);
}
