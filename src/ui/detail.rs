//! The detail box (`v` on an item): what the lists leave out, like `git show` after `git log --oneline`
//!
//! ```text
//! ╭ Work > Payments API ───────────────────────────────────────╮
//! │                                                            │
//! │  🚧 Build the refund API                                   │  ← the title (wraps), as in the lists
//! │  Wed Oct 14, 2026  !!                                      │  ← when it is, and its priority
//! │                                                            │
//! │  owner    Sam                                              │  ← the fields, in file order
//! │  created  2026-10-01 09:12                                 │
//! │                                                            │
//! │  Refunds go through the ledger service, not the payments   │  ← the body (wraps)
//! │  table.                                                    │
//! │                                                            │
//! ╰──────────────────── jk scroll | e edit | o editor | Esc close ╯
//! ```

use super::planner::item_color;
use super::tasks::wrap;
use super::title_span;
use crate::app::App;
use crate::tasks::{Item, Priority};
use ratatui::{
    Frame,
    layout::{Constraint, Margin, Position, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph},
};

/// The widest the box gets (borders included)
const MAX_WIDTH: u16 = 84;
/// The least room left between the box and each edge of the screen
const SCREEN_MARGIN: u16 = 2;
/// Blank cells between the border and the text, left and right
const PADDING: u16 = 2;
/// What a tab in a body line is drawn as: 4 cells, the width the parser counts a tab as
const TAB: &str = "    ";

/// Every line of the box's text at `width` cells: the title, when it is (and its priority), then the
/// fields and the body, each after a blank line; with neither, a gray line that says there is nothing more
fn lines(item: &Item, app: &App, width: usize) -> Vec<Line<'static>> {
    let theme = &app.theme;
    let muted = Style::new().fg(theme.muted);
    let mut lines: Vec<Line<'static>> =
        wrap(&[title_span(item, item_color(item, app), app)], width)
            .into_iter()
            .map(Line::from)
            .collect();
    let mut when = vec![Span::styled(app.lang.texts().when(item), muted)];
    if let Some(priority) = item.priority {
        let marks = match priority {
            Priority::Low => "!",
            Priority::Medium => "!!",
            Priority::High => "!!!",
        };
        when.push(Span::styled(
            format!("  {marks}"),
            Style::new().fg(theme.priority(priority)),
        ));
    }
    lines.push(Line::from(when));
    let mut sections = Vec::new();
    if !item.fields.is_empty() {
        sections.push(field_lines(item, app, width));
    }
    if !item.body.is_empty() {
        sections.push(body_lines(item, app, width));
    }
    if sections.is_empty() {
        sections.push(vec![Line::styled(app.lang.texts().detail_empty, muted)]);
    }
    for section in sections {
        lines.push(Line::default());
        lines.extend(section);
    }
    lines
}

/// One field a line: the key in gray, padded to the longest key plus 2 cells, then the value; a value too
/// long wraps under itself
fn field_lines(item: &Item, app: &App, width: usize) -> Vec<Line<'static>> {
    let column = item
        .fields
        .iter()
        .map(|field| field.key.chars().count())
        .max()
        .unwrap_or(0)
        + 2;
    let mut lines = Vec::new();
    for field in &item.fields {
        let value = Span::styled(field.value.clone(), Style::new().fg(app.theme.text));
        for (index, part) in wrap(&[value], width.saturating_sub(column))
            .into_iter()
            .enumerate()
        {
            let key = if index == 0 { field.key.as_str() } else { "" };
            let mut spans = vec![Span::styled(
                format!("{key:<column$}"),
                Style::new().fg(app.theme.muted),
            )];
            spans.extend(part);
            lines.push(Line::from(spans));
        }
    }
    lines
}

/// The body in the text color: a line too long wraps, a blank line stays blank; a tab (the extra indent of
/// a line in a body indented with tabs) is drawn as `TAB` cells, since a terminal cell cannot hold one
fn body_lines(item: &Item, app: &App, width: usize) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    for text in &item.body {
        if text.is_empty() {
            lines.push(Line::default());
            continue;
        }
        let span = Span::styled(text.replace('\t', TAB), Style::new().fg(app.theme.text));
        lines.extend(wrap(&[span], width).into_iter().map(Line::from));
    }
    lines
}

/// The box's area in the middle of `screen` and its text: `MAX_WIDTH` wide (at most up to `SCREEN_MARGIN`
/// from each side), as high as its text plus the border and a blank row above and below (at most up to
/// `SCREEN_MARGIN` from the top and the bottom; the rest scrolls)
fn layout(item: &Item, app: &App, screen: Rect) -> (Rect, Vec<Line<'static>>) {
    let width = MAX_WIDTH.min(screen.width.saturating_sub(2 * SCREEN_MARGIN));
    let lines = lines(
        item,
        app,
        usize::from(width.saturating_sub(2 + 2 * PADDING)),
    );
    let rows = u16::try_from(lines.len())
        .unwrap_or(u16::MAX)
        .saturating_add(4);
    let area = screen.centered(
        Constraint::Length(width),
        Constraint::Length(rows.min(screen.height.saturating_sub(2 * SCREEN_MARGIN))),
    );
    (area, lines)
}

/// Where the text goes in the box at `area`: inside the border, below a blank row and above one,
/// `PADDING` cells from each side
fn text_area(area: Rect) -> Rect {
    area.inner(Margin::new(1 + PADDING, 2))
}

/// How far down the open detail box can scroll on `app.screen`: the lines that do not fit (0 while it is
/// closed)
pub fn max_scroll(app: &App) -> u16 {
    let Some((_, item)) = app.detail() else {
        return 0;
    };
    let (area, lines) = layout(item, app, app.screen);
    u16::try_from(lines.len())
        .unwrap_or(u16::MAX)
        .saturating_sub(text_area(area).height)
}

/// Whether (`column`, `row`) is inside the open detail box on `app.screen` (its border included)
pub fn contains(app: &App, column: u16, row: u16) -> bool {
    app.detail().is_some_and(|(_, item)| {
        layout(item, app, app.screen)
            .0
            .contains(Position::new(column, row))
    })
}

/// Draws the detail box over everything else (its calendar on the top border, the keys on the bottom one;
/// a scrollbar on the right border when the text does not fit)
pub fn render(frame: &mut Frame, app: &App) {
    let Some((detail, item)) = app.detail() else {
        return;
    };
    let theme = &app.theme;
    let (area, lines) = layout(item, app, frame.area());
    let mut block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(theme.focus))
        .title_bottom(super::border_hints(app, app.lang.texts().detail_hint).right_aligned());
    if let Some(path) = super::calendar_path(item) {
        block = block.title_top(Line::styled(
            format!(" {path} "),
            Style::new().fg(theme.label),
        ));
    }
    super::clear_with_ring(frame, area, frame.area());
    frame.render_widget(block, area);
    let text = text_area(area);
    let total = u16::try_from(lines.len()).unwrap_or(u16::MAX);
    let most = total.saturating_sub(text.height);
    let scroll = detail.scroll.min(most);
    frame.render_widget(Paragraph::new(lines).scroll((scroll, 0)), text);
    if most > 0 {
        super::render_scrollbar(frame, area, scroll, most, text.height, theme);
    }
}

#[cfg(test)]
mod tests;
