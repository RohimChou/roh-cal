//! Help page (`?`): drawn over the middle of the screen, just big enough for its content (laid out like v1
//! and tuxedo). It opens as the short version: the keys that work where the keyboard is (e.g. on the tasks
//! page, the tasks page's keys); `Tab` switches to the full version: every key, the sections that do not work
//! where the keyboard is grayed out
//!
//! On top, both versions say where the task file and config file are; their paths can be dragged over with
//! the mouse and copied (`App::help_drag`). Keys are listed below in left and right columns. When the screen is too narrow for two columns, they stack into one column, top to bottom.
//! When it is too short, the page scrolls, with a scrollbar on the right border. The content lives in
//! `Texts::help`

use crate::app::{App, Focus, Help, TextSpot};
use crate::paths;
use crate::texts::HelpSection;
use crate::theme::Theme;
use ratatui::{
    Frame,
    layout::{Constraint, Position, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Padding, Paragraph},
};
use std::ops::Range;

/// Minimum gap between a key and its description (key column width = longest key in both columns + this)
const KEY_GAP: usize = 3;
/// Minimum gap between the two columns (the right column has its own indent: section names 2, keys 4,
/// so 1 cell is enough to keep them apart)
const GAP: usize = 1;
/// Gap between the short version's content and the right border: looks as wide as the gap between the
/// columns (`GAP` + the section-name indent of 2), so the left, middle and right margins are even;
/// the full version leaves only 1 cell
const SHORT_RIGHT_MARGIN: usize = GAP + 2;
/// Between border and content: 1 blank line at top and bottom (the section-name indent spaces the left side)
const PADDING: Padding = Padding::vertical(1);

/// One file path character on the help page (for dragging over text): which content line it is on, where
/// it starts (cells from the left of the content), how many cells wide it is, and which character of which
/// file's path it is (`App::help_files`)
#[derive(Debug, Clone, Copy)]
struct PathCell {
    line: usize,
    x: usize,
    width: usize,
    spot: TextSpot,
}

/// Draws the help page: just big enough for its content, in the middle of the screen. When the terminal is
/// too short to fit it, drawing starts `help.scroll` lines down and a scrollbar is drawn on the right border.
/// Path characters dragged over with the mouse (`App::help_selection`) get the `text_selection` background,
/// as in the day popup
pub fn render(frame: &mut Frame, app: &App, help: Help) {
    let theme = &app.theme;
    let (lines, area, cells) = layout(app, frame.area(), help.full);
    // Overscrolled (e.g. scrolled to the bottom, then the terminal got taller): stop at the last page
    let max = overflow(lines.len(), area);
    let scroll = help.scroll.min(max);
    let (title, hint) = border_lines(app, help.full);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(theme.focus))
        .padding(PADDING)
        .title_top(title)
        .title_bottom(hint);
    // Clear the screen underneath first so the box does not overlap the calendar's text
    super::clear_wide_left_of(frame.buffer_mut(), area);
    frame.render_widget(Clear, area);
    frame.render_widget(Paragraph::new(lines).block(block).scroll((scroll, 0)), area);
    if let Some((first, last)) = app.help_selection() {
        let inner = inner(area);
        let to_u16 = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
        for cell in cells
            .iter()
            .filter(|cell| (first..=last).contains(&cell.spot))
        {
            // Scrolled out of the box: not drawn
            let Some(offset) = cell.line.checked_sub(usize::from(scroll)) else {
                continue;
            };
            let y = inner.y.saturating_add(to_u16(offset));
            let x = inner.x.saturating_add(to_u16(cell.x));
            let area = Rect::new(x, y, to_u16(cell.width), 1).intersection(inner);
            frame
                .buffer_mut()
                .set_style(area, Style::new().fg(theme.text).bg(theme.text_selection));
        }
    }
    if max > 0 {
        super::render_scrollbar(frame, area, scroll, max, visible_rows(area), theme);
    }
}

/// The help box's area (incl. border) on `screen` (a mouse click outside the box = close)
pub fn area(app: &App, screen: Rect, full: bool) -> Rect {
    layout(app, screen, full).1
}

/// How many lines the help page can scroll down at most (based on the size of `screen`); 0 when it fits
pub fn max_scroll(app: &App, screen: Rect, full: bool) -> u16 {
    let (lines, area, _) = layout(app, screen, full);
    overflow(lines.len(), area)
}

/// Which file path character is at (`column`, `row`) on the help page (`help`, on `screen`), as a
/// `TextSpot`: the one under it; left or right of the path on that line (e.g. on its label, past the end),
/// that line's first or last one. `None` on a line with no path, the border, or outside the box; with
/// `clamp`, a spot outside the content counts as the nearest cell inside it (dragging past the box's edge)
pub fn text_at(
    app: &App,
    screen: Rect,
    help: Help,
    column: u16,
    row: u16,
    clamp: bool,
) -> Option<TextSpot> {
    let (lines, area, cells) = layout(app, screen, help.full);
    let inner = inner(area);
    if inner.is_empty() {
        return None;
    }
    let (column, row) = if clamp {
        (
            column.clamp(inner.x, inner.right() - 1),
            row.clamp(inner.y, inner.bottom() - 1),
        )
    } else {
        (column, row)
    };
    if !inner.contains(Position::new(column, row)) {
        return None;
    }
    // Same as drawing: an overscrolled page stops at its last page
    let scroll = help.scroll.min(overflow(lines.len(), area));
    let line = usize::from(row - inner.y + scroll);
    let on_line: Vec<&PathCell> = cells.iter().filter(|cell| cell.line == line).collect();
    let x = usize::from(column - inner.x);
    on_line
        .iter()
        .find(|cell| x < cell.x + cell.width)
        .or(on_line.last())
        .map(|cell| cell.spot)
}

/// The box's content area: inside the border and the padding
fn inner(area: Rect) -> Rect {
    Block::bordered().padding(PADDING).inner(area)
}

/// How many content lines fit in the box: minus the top and bottom border and padding
fn visible_rows(area: Rect) -> u16 {
    area.height.saturating_sub(PADDING.top + PADDING.bottom + 2)
}

/// How many of `lines` lines do not fit in the box at `area` (= the most it can scroll down)
fn overflow(lines: usize, area: Rect) -> u16 {
    u16::try_from(lines)
        .unwrap_or(u16::MAX)
        .saturating_sub(visible_rows(area))
}

/// The sections of the version shown now, (left column, right column): the full version (`full`) has
/// every section where `Texts::help` puts it; the short one only the short sections that work where the
/// keyboard is, those for that place on the left and those that work anywhere (views, system) on the right
fn sections(app: &App, full: bool) -> (Vec<HelpSection>, Vec<HelpSection>) {
    let help = app.lang.texts().help;
    if full {
        return (help.left.to_vec(), help.right.to_vec());
    }
    help.short
        .iter()
        .filter(|section| section.works_in(app.focus))
        .partition(|section| !section.places.is_empty())
}

/// The help page's content (line by line), where the box goes, and where the file paths' characters are
/// (shared by `render`, `area`, `max_scroll`, `text_at`)
fn layout(app: &App, screen: Rect, full: bool) -> (Vec<Line<'static>>, Rect, Vec<PathCell>) {
    let (left, right) = sections(app, full);
    // The full version grays out the sections that do not work where the keyboard is
    let here = full.then_some(app.focus);
    let key_width = key_width(&left, &right);
    let right_margin = if full { 1 } else { SHORT_RIGHT_MARGIN };
    let keys = arrange(&left, &right, key_width, &app.theme, screen.width, here);
    // Size: widest line + right margin + 2 for the border (also wide enough for the top and bottom border
    // text, or it gets cut off); line count + top and bottom padding + 2 for the border (shrunk to the
    // screen if larger). The keys set the width: the files on top (both versions) wrap inside it
    let (title, hint) = border_lines(app, full);
    let keys_inside = (width(&keys) + right_margin)
        .max(title.width())
        .max(hint.width());
    let room = usize::from(screen.width).saturating_sub(right_margin + 2);
    let (mut lines, cells) = files(
        app,
        key_width,
        keys_inside.saturating_sub(right_margin),
        room,
    );
    lines.extend(keys);
    let inside = keys_inside.max(width(&lines) + right_margin);
    let box_width = u16::try_from(inside + 2).unwrap_or(u16::MAX);
    let box_height = u16::try_from(lines.len())
        .unwrap_or(u16::MAX)
        .saturating_add(PADDING.top + PADDING.bottom + 2);
    // The help page belongs to no day and no box: put it in the middle of the whole screen
    let area = screen.centered(
        Constraint::Length(box_width.min(screen.width)),
        Constraint::Length(box_height.min(screen.height)),
    );
    (lines, area, cells)
}

/// Text on the top and bottom border: top is `roh-cal ∙ 按鍵 ∙ 任務頁` in the short version (where the
/// keyboard is) and `roh-cal ∙ 全部按鍵，灰的這裡用不到` in the full one (app name stands out, the rest is
/// muted), bottom is the key hints
fn border_lines(app: &App, full: bool) -> (Line<'static>, Line<'static>) {
    let theme = &app.theme;
    let texts = app.lang.texts();
    let title = if full {
        texts.help.full_title.to_string()
    } else {
        let place = texts.help_place(app.focus);
        format!("{} ∙ {place}", texts.help.short_title)
    };
    let title = Line::from(vec![
        Span::raw(" "),
        Span::styled(
            "roh-cal",
            Style::new().fg(theme.label).add_modifier(Modifier::BOLD),
        ),
        Span::styled(format!(" ∙ {title} "), Style::new().fg(theme.muted)),
    ]);
    (title, bottom_hints(app, full).0)
}

/// The bottom border's key hints: the version's (`short_hint` / `full_hint`), then `intro_hint` last, split
/// by `|` like the other boxes' (`border_hints`); also returns which cells of the line (counted from its left
/// end) the intro hint takes
fn bottom_hints(app: &App, full: bool) -> (Line<'static>, Range<usize>) {
    let help = app.lang.texts().help;
    let hint = if full {
        help.full_hint
    } else {
        help.short_hint
    };
    let mut spans = vec![Span::raw(" ")];
    spans.extend(super::hint_spans(app, hint));
    spans.push(super::hint_separator(app));
    let start = Line::from(spans.clone()).width();
    let intro = Span::styled(help.intro_hint, Style::new().fg(app.theme.muted));
    let end = start + intro.width();
    spans.extend([intro, Span::raw(" ")]);
    (Line::from(spans), start..end)
}

/// Whether (`column`, `row`) is on the intro hint (`i`) on the help box's bottom border (`full` version, on
/// `screen`)
pub fn intro_hint_at(app: &App, screen: Rect, full: bool, column: u16, row: u16) -> bool {
    let area = area(app, screen, full);
    let (_, cells) = bottom_hints(app, full);
    // The bottom border's text starts one cell in, after the corner
    let Some(x) = column.checked_sub(area.x + 1) else {
        return false;
    };
    row + 1 == area.bottom() && cells.contains(&usize::from(x))
}

/// How wide the key column is, equally wide in both columns: the longest key in either column + `KEY_GAP`
fn key_width(left: &[HelpSection], right: &[HelpSection]) -> usize {
    left.iter()
        .chain(right)
        .flat_map(|section| section.keys)
        .map(|&(key, _)| Span::raw(key).width())
        .max()
        .unwrap_or(0)
        + KEY_GAP
}

/// The block on top that says where the task file and config file are: the block name, then each file with
/// a label and the path (`paths::shown`); a file not there yet says so after it. The label column is as
/// wide as the key column below (`key_width`), or wider if a label needs it. A path longer than `width`
/// cells (the keys' width) wraps under its first line, after a `/` (`wrap_path`); the lines get wider only
/// when one part between two `/` needs it, up to `room` cells (the screen width inside the box). Ends with a
/// blank line; empty when there is no path at all (tests). Also returns where each path character is (the
/// note is not part of the path)
fn files(
    app: &App,
    key_width: usize,
    width: usize,
    room: usize,
) -> (Vec<Line<'static>>, Vec<PathCell>) {
    let theme = &app.theme;
    let help = app.lang.texts().help;
    let files = app.help_files();
    if files.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let label_width = files
        .iter()
        .map(|&(label, _)| Span::raw(label).width() + KEY_GAP)
        .fold(key_width, usize::max);
    let bold = Modifier::BOLD;
    let title = Span::styled(
        format!("  {}", help.files),
        Style::new().fg(theme.help_section).add_modifier(bold),
    );
    let mut lines = vec![Line::from(title)];
    let mut cells = Vec::new();
    // Same indent as the keys below (4); the path's next lines start under its first character
    let indent = 4 + label_width;
    for (file, (label, path)) in files.into_iter().enumerate() {
        let (path, exists) = paths::shown(path);
        let note = if exists { "" } else { help.not_created };
        // The note stays with the file name: wrapped as one text, styled apart below
        let text = format!("{path}{note}");
        let longest = text
            .split_inclusive('/')
            .map(|part| Span::raw(part).width())
            .max()
            .unwrap_or(0);
        let path_width = width
            .saturating_sub(indent)
            .max(longest)
            .min(room.saturating_sub(indent));
        let padding = " ".repeat(label_width - Span::raw(label).width());
        // Where this line starts in `text` (bytes; the note is after the path), and which path character
        let mut start = 0;
        let mut char = 0;
        for (index, row) in wrap_path(&text, path_width).into_iter().enumerate() {
            let head = if index == 0 {
                Span::styled(
                    format!("    {label}{padding}"),
                    Style::new().fg(theme.help_key).add_modifier(bold),
                )
            } else {
                Span::raw(" ".repeat(indent))
            };
            let end = start + row.len();
            let split = path.len().clamp(start, end) - start;
            let (own, after) = row.split_at(split);
            // Where each path character on this line is: one after another from the indent
            let mut x = indent;
            for character in own.chars() {
                let width = Span::raw(character.to_string()).width();
                cells.push(PathCell {
                    line: lines.len(),
                    x,
                    width,
                    spot: TextSpot { item: file, char },
                });
                x += width;
                char += 1;
            }
            lines.push(Line::from(vec![
                head,
                Span::styled(own.to_string(), Style::new().fg(theme.text)),
                Span::styled(after.to_string(), Style::new().fg(theme.muted)),
            ]));
            start = end;
        }
    }
    lines.push(Line::default());
    (lines, cells)
}

/// `text` (a path) in lines of at most `width` cells, broken right after a `/` (e.g.
/// `~/notes/52.51 roh-cal/` + `tasks.md`); a part between two `/` wider than a line is broken anywhere.
/// The lines put together are `text` again
fn wrap_path(text: &str, width: usize) -> Vec<String> {
    let cells = |text: &str| Span::raw(text).width();
    let mut lines = vec![String::new()];
    for part in text.split_inclusive('/') {
        if let Some(line) = lines.last()
            && !line.is_empty()
            && cells(line) + cells(part) > width
        {
            lines.push(String::new());
        }
        for character in part.chars() {
            let mut buffer = [0; 4];
            let character = character.encode_utf8(&mut buffer);
            if let Some(line) = lines.last()
                && !line.is_empty()
                && cells(line) + cells(character) > width
            {
                lines.push(String::new());
            }
            if let Some(line) = lines.last_mut() {
                line.push_str(character);
            }
        }
    }
    lines
}

/// Lays out the two columns' sections as lines: if the width (minus the border) fits, side by side, each
/// column running down on its own; if not, one column, with the right column below the left one.
/// `key_width` = how wide the key column is (`key_width`); `here` = gray out the sections that do not work
/// with the keyboard there
fn arrange(
    left: &[HelpSection],
    right: &[HelpSection],
    key_width: usize,
    theme: &Theme,
    screen_width: u16,
    here: Option<Focus>,
) -> Vec<Line<'static>> {
    let left = section_blocks(left, key_width, theme, here);
    let right = section_blocks(right, key_width, theme, here);
    let block_width = |blocks: &[Vec<Line>]| blocks.iter().map(|block| width(block)).max();
    // The right column starts at cell `split`
    let split = block_width(&left).unwrap_or(0) + GAP;
    if split + block_width(&right).unwrap_or(0) + 2 <= usize::from(screen_width) {
        side_by_side(stacked(left), stacked(right), split)
    } else {
        // One column: the right column goes below the left one, with a blank line between
        let mut lines = stacked(left);
        lines.push(Line::default());
        lines.extend(stacked(right));
        lines
    }
}

/// Lays out each section of one column as lines: the section name (indent 2), then one line per key
/// (indent 4, key column `key_width` cells wide). With `here`, a section that does not work with the
/// keyboard there is all in the other-month gray (a step darker than muted text)
fn section_blocks(
    sections: &[HelpSection],
    key_width: usize,
    theme: &Theme,
    here: Option<Focus>,
) -> Vec<Vec<Line<'static>>> {
    sections
        .iter()
        .map(|section| {
            let gray = here.is_some_and(|focus| !section.works_in(focus));
            let (title_style, key_style, action_style) = if gray {
                let dim = theme.dimmed();
                (dim, dim, dim)
            } else {
                let bold = Modifier::BOLD;
                (
                    Style::new().fg(theme.help_section).add_modifier(bold),
                    Style::new().fg(theme.help_key).add_modifier(bold),
                    Style::new().fg(theme.text),
                )
            };
            // Put the color on the text, not the whole line: side by side, this line gets the other column's
            // text appended, and a whole-line color would bleed into it
            let title = Span::styled(format!("  {}", section.title), title_style);
            let mut lines = vec![Line::from(title)];
            for &(key, action) in section.keys {
                let padding = " ".repeat(key_width - Span::raw(key).width());
                lines.push(Line::from(vec![
                    Span::raw("    "),
                    Span::styled(format!("{key}{padding}"), key_style),
                    Span::styled(action, action_style),
                ]));
            }
            lines
        })
        .collect()
}

/// Joins one column's sections top to bottom, with a blank line between sections
fn stacked(blocks: Vec<Vec<Line<'static>>>) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    for (index, block) in blocks.into_iter().enumerate() {
        if index > 0 {
            lines.push(Line::default());
        }
        lines.extend(block);
    }
    lines
}

/// How many cells the widest line takes (a Chinese character counts as 2)
fn width(lines: &[Line]) -> usize {
    lines.iter().map(Line::width).max().unwrap_or(0)
}

/// Puts the two columns side by side: pad each left line with spaces to `split` cells, then append the same
/// line of the right column; the shorter column is left blank below
fn side_by_side(
    left: Vec<Line<'static>>,
    right: Vec<Line<'static>>,
    split: usize,
) -> Vec<Line<'static>> {
    let rows = left.len().max(right.len());
    let mut left = left.into_iter();
    let mut right = right.into_iter();
    (0..rows)
        .map(|_| {
            let mut line = left.next().unwrap_or_default();
            let padding = split.saturating_sub(line.width());
            line.push_span(Span::raw(" ".repeat(padding)));
            for span in right.next().unwrap_or_default() {
                line.push_span(span);
            }
            line
        })
        .collect()
}

#[cfg(test)]
mod tests;
