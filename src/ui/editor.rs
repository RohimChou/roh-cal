//! One-line editor: a box in the middle of the main view (like the day popup), with some blank space inside
//! the border when there is room; the `#` list of calendars opens right under the typed text

use crate::app::{App, Editor, EditorRow, Target};
use crate::edit::{Part, Place, Problem};
use crate::tasks::Priority;
use ratatui::{
    Frame,
    layout::{Margin, Position, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Paragraph},
};
use std::borrow::Cow;

/// The widest the editor gets: a usual task line fits with room to spare; a longer one scrolls
const MAX_WIDTH: u16 = 80;

/// Below this terminal width the editor takes the whole width (no margins, no blank cells inside)
const NARROW: u16 = 30;

/// Blank space between the border and the text when there is room: one row above and below (when the
/// terminal is tall enough), one cell left and right (when it is at least `NARROW` wide)
const PADDING: Margin = Margin::new(1, 1);

/// The most calendars the `#` list shows at once (more: it scrolls)
const LIST_ROWS: usize = 8;

/// The editor's area on the main view (`main`: right of the side menu, above the key-hint row): in the
/// middle both ways, like the day popup; 2 cells from each side, at most `MAX_WIDTH` wide, as tall as what
/// is in it (see `layout`). Used for drawing and for the mouse (a click outside the box = cancel)
pub fn area(app: &App, main: Rect, editor: &Editor) -> Rect {
    layout(app, main, editor).0
}

/// The editor's area (see `area`), where the text goes inside it (the border taken off, and the padding too
/// when there is room for it), and the lines under the typed text (`body`). Inside: the typed text, a
/// blank row, then the body; when the main view is too short, no padding rows, and the body is cut
fn layout(app: &App, main: Rect, editor: &Editor) -> (Rect, Rect, Vec<Line<'static>>) {
    let wide = main.width >= NARROW;
    let width = if wide {
        (main.width - 4).min(MAX_WIDTH)
    } else {
        main.width
    };
    let horizontal = if wide { PADDING.horizontal } else { 0 };
    let body = body(editor, app, width.saturating_sub(2 + 2 * horizontal));
    let rows = 2 + u16::try_from(body.len()).unwrap_or(u16::MAX);
    let vertical = if main.height >= rows + 2 + 2 * PADDING.vertical {
        PADDING.vertical
    } else {
        0
    };
    let height = (rows + 2 + 2 * vertical).min(main.height);
    let area = Rect::new(
        main.x + (main.width - width) / 2,
        main.y + (main.height - height) / 2,
        width,
        height,
    );
    let inner = Block::bordered()
        .inner(area)
        .inner(Margin::new(horizontal, vertical));
    (area, inner, body)
}

/// Where the typed text goes: the first row inside the box, after one blank cell
fn input_area(inner: Rect) -> Rect {
    Rect {
        x: inner.x + 1,
        width: inner.width.saturating_sub(1),
        height: inner.height.min(1),
        ..inner
    }
}

/// How many cells the typed text is scrolled left (so the cursor stays visible, with one cell to spare)
fn input_scroll(editor: &Editor, input_area: Rect) -> usize {
    editor
        .input
        .visual_scroll(usize::from(input_area.width).saturating_sub(1))
}

/// The `#` list's box and which calendar is on its first row; `None` when the list is closed (or there is
/// no room for even one row). The box is right under the typed text with its left border under the `#`
/// (moved left when it would go past the right edge), as wide as the longest calendar or the keys on its
/// bottom border, at most `LIST_ROWS` calendars tall (it may cover the key hints at the bottom); it
/// scrolls so the chosen calendar shows
pub fn list_area(
    app: &App,
    screen: Rect,
    editor: &Editor,
    keys: &'static str,
) -> Option<(Rect, usize)> {
    let found = editor.suggestions()?;
    let main = super::areas(screen, app).main;
    let (column, y) = match &editor.cell {
        // Under the row that has the keyboard, its left border under the row's value
        Some(_) => {
            let (_, value) = cell_areas(app, main, editor)?;
            (value.x, value.y + 1)
        }
        None => {
            let (start, _) = editor.hash_word()?;
            let input_area = input_area(layout(app, main, editor).1);
            // Where the `#` is on screen: the cells before it, less what the typed text is scrolled
            let before: String = editor.input.value().chars().take(start).collect();
            let column = Span::raw(before)
                .width()
                .saturating_sub(input_scroll(editor, input_area));
            (
                input_area.x + u16::try_from(column).unwrap_or(u16::MAX),
                input_area.y + 1,
            )
        }
    };
    let names = editor.list_names();
    let widest = found
        .iter()
        .map(|found| Span::raw(&names[found.index]).width() + 4)
        .chain([super::border_hints(app, keys).width() + 2])
        .max()
        .unwrap_or(0);
    let width = u16::try_from(widest).unwrap_or(u16::MAX).min(screen.width);
    let rows = u16::try_from(found.len().min(LIST_ROWS)).unwrap_or(0);
    let height = (rows + 2).min(screen.bottom().saturating_sub(y));
    if height < 3 {
        return None;
    }
    let x = column
        .saturating_sub(1)
        .min(screen.right().saturating_sub(width));
    let index = editor.hash_list.index.min(found.len() - 1);
    let top = (index + 1).saturating_sub(usize::from(height - 2));
    Some((Rect::new(x, y, width, height), top))
}

/// Draws the editor: the top border says what it does (「新增事項」, 「編輯事項」, 「新增日曆」…); row 1 is the typed
/// text (cursor at the typing position, the text in its priority's color as soon as it has one); after a
/// blank row, the body (what it reads as, then what can be typed); the bottom border says how to save
pub fn render(frame: &mut Frame, editor: &Editor, app: &App) {
    let theme = &app.theme;
    let texts = app.lang.texts();
    let (area, inner, body) = layout(app, super::areas(frame.area(), app).main, editor);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(theme.focus))
        .title_top(Line::styled(
            match &editor.target {
                Target::Edit { .. } => texts.edit_title(),
                Target::Add(place) => texts.add_title(matches!(place, Place::ChildOf(_))),
                Target::AddCalendar { .. } => texts.add_calendar_title,
                Target::RenameCalendar { .. } => texts.rename_calendar_title,
            },
            Style::new().fg(theme.label),
        ))
        .title_bottom(super::border_hints(
            app,
            texts.editor_keys(matches!(
                editor.target,
                Target::Edit { .. } | Target::Add(_)
            )),
        ));
    // Clear the screen underneath and one blank cell around the box first (not the key-hint row at the
    // bottom), then draw the box
    let screen = frame.area();
    let bounds = Rect {
        height: screen.height.saturating_sub(1),
        ..screen
    };
    super::clear_with_ring(frame, area, bounds);
    frame.render_widget(block, area);
    if inner.height == 0 {
        return;
    }
    // Typed text: scrolls left when too long so the cursor stays visible (one blank cell in front); in its
    // priority's color as soon as it has one (`!` `!!` `!!!`), like the item on screen
    let input_area = input_area(inner);
    let scroll = input_scroll(editor, input_area);
    let color = editor
        .priority()
        .map_or(theme.text, |priority| theme.priority(priority));
    frame.render_widget(
        Paragraph::new(Line::from(typed_spans(
            &editor.typed(),
            Style::new().fg(color),
        )))
        .scroll((0, u16::try_from(scroll).unwrap_or(u16::MAX))),
        input_area,
    );
    // The cursor: in the typed text, unless a row under it has the keyboard (`render_cell` puts it there)
    if editor.cell.is_none() {
        let cursor = editor.input.visual_cursor().saturating_sub(scroll);
        frame.set_cursor_position(Position::new(
            input_area.x + u16::try_from(cursor).unwrap_or(0),
            input_area.y,
        ));
    }
    // The body, after a blank row (cut at the bottom when the terminal is too short)
    if inner.height > 2 {
        frame.render_widget(
            Paragraph::new(body),
            Rect {
                y: inner.y + 2,
                height: inner.height - 2,
                ..inner
            },
        );
    }
    render_cell(frame, editor, app);
    render_list(frame, editor, app);
}

/// The row that has the keyboard (`Editor::cell`): the `selection` background across the row, its label in
/// the `focus` color, and in place of its value what is typed in it, with the cursor (in the `error` color
/// while a part cannot be that, see `Editor::pending`; scrolled left when too long). The calendar and 「+」
/// rows keep what they say until something is typed
fn render_cell(frame: &mut Frame, editor: &Editor, app: &App) {
    let theme = &app.theme;
    let main = super::areas(frame.area(), app).main;
    let (Some(cell), Some((row, value))) = (&editor.cell, cell_areas(app, main, editor)) else {
        return;
    };
    let buffer = frame.buffer_mut();
    buffer.set_style(row, Style::new().bg(theme.selection));
    let label = Rect {
        width: value.x.saturating_sub(row.x),
        ..row
    };
    buffer.set_style(
        label,
        Style::new().fg(theme.focus).add_modifier(Modifier::BOLD),
    );
    let width = usize::from(value.width).saturating_sub(1);
    let scroll = cell.input.visual_scroll(width);
    let typed = cell.input.value();
    if matches!(cell.row, EditorRow::Part(_)) || !typed.is_empty() {
        let color = match editor.pending() {
            Some(None) => theme.error,
            _ => theme.text,
        };
        frame.render_widget(Clear, value);
        frame.render_widget(
            Paragraph::new(typed.to_string())
                .style(Style::new().fg(color).bg(theme.selection))
                .scroll((0, u16::try_from(scroll).unwrap_or(u16::MAX))),
            value,
        );
    }
    let cursor = cell.input.visual_cursor().saturating_sub(scroll);
    frame.set_cursor_position(Position::new(
        value.x + u16::try_from(cursor).unwrap_or(0),
        value.y,
    ));
}

/// Where the row that has the keyboard is: the whole row inside the box, and the part of it after the
/// label, where its value is; `None` when no row has it, or the box is too short to show that row
fn cell_areas(app: &App, main: Rect, editor: &Editor) -> Option<(Rect, Rect)> {
    let cell = editor.cell.as_ref()?;
    let shown = shown(editor, app);
    let index = shown
        .iter()
        .position(|line| line.row.as_ref() == Some(&cell.row))?;
    row_areas(app, main, editor, &shown, index)
}

/// Where line `index` of the lines under the typed text (`shown`) is: the whole row inside the box and the
/// part after its label; `None` when the box is too short to show it
fn row_areas(
    app: &App,
    main: Rect,
    editor: &Editor,
    shown: &[Shown],
    index: usize,
) -> Option<(Rect, Rect)> {
    let inner = layout(app, main, editor).1;
    // The typed text, a blank row, then the lines
    let y = inner.y + 2 + u16::try_from(index).ok()?;
    if y >= inner.bottom() {
        return None;
    }
    let row = Rect {
        y,
        height: 1,
        ..inner
    };
    // One blank cell, then the label padded to the widest one
    let label = u16::try_from(1 + label_width(shown)).unwrap_or(u16::MAX);
    let value = Rect {
        x: row.x + label.min(row.width),
        width: row.width.saturating_sub(label),
        ..row
    };
    Some((row, value))
}

/// What a click inside the editor's box hits
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditorClick {
    /// The typed line
    Line,
    /// A row under it that can take the keyboard
    Row(EditorRow),
}

/// What is at (`column`, `row`) in the editor's box: the typed line, or a row under it that can take the
/// keyboard; `None` anywhere else
pub fn click_at(
    app: &App,
    main: Rect,
    editor: &Editor,
    column: u16,
    row: u16,
) -> Option<EditorClick> {
    let at = Position::new(column, row);
    let inner = layout(app, main, editor).1;
    let line = Rect { height: 1, ..inner };
    if inner.height > 0 && line.contains(at) {
        return Some(EditorClick::Line);
    }
    let shown = shown(editor, app);
    shown.iter().enumerate().find_map(|(index, line)| {
        let (area, _) = row_areas(app, main, editor, &shown, index)?;
        let row = line.row.clone()?;
        area.contains(at).then_some(EditorClick::Row(row))
    })
}

/// The typed text in `style`, with what is not the title in italics so it stands out: an `@date` or
/// `@date..date`, a time (`@10:00` on the selected day, or right after a date), `!` `!!` `!!!`, and a `#`
/// word (a calendar being picked)
fn typed_spans(text: &str, style: Style) -> Vec<Span<'static>> {
    let italic = style.add_modifier(Modifier::ITALIC);
    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut after_date = false;
    let mut rest = text;
    while !rest.is_empty() {
        // The next run of blanks, or of other characters (a word)
        let blank = rest.starts_with(char::is_whitespace);
        let end = rest
            .find(|c: char| c.is_whitespace() != blank)
            .unwrap_or(rest.len());
        let (run, next) = rest.split_at(end);
        rest = next;
        if blank {
            spans.push(Span::styled(run.to_string(), style));
            continue;
        }
        let date = run.strip_prefix('@').is_some_and(|word| {
            crate::tasks::looks_like_date(word) || crate::tasks::looks_like_range(word)
        });
        let time = run
            .strip_prefix('@')
            .is_some_and(crate::tasks::looks_like_time)
            || (after_date && crate::tasks::looks_like_time(run));
        let syntax = date
            || time
            || Priority::from_word(run).is_some()
            || (run.starts_with('#') && run.len() > 1);
        spans.push(Span::styled(
            run.to_string(),
            if syntax { italic } else { style },
        ));
        after_date = date;
    }
    spans
}

/// The lines under the typed text: what it reads as, field by field (`fields`), then after a blank line
/// what can be typed (`hints`, wrapped to `width` cells)
fn body(editor: &Editor, app: &App, width: u16) -> Vec<Line<'static>> {
    let mut lines = fields(editor, app);
    lines.push(Line::default());
    lines.extend(hints(editor, app, width));
    lines
}

/// One line under the typed text: a label, a value, and the row that takes the keyboard there (`Tab`, a
/// click); `None` for a line that only says something (the item a subtask goes under, a calendar's lines)
struct Shown {
    row: Option<EditorRow>,
    label: Cow<'static, str>,
    value: Span<'static>,
}

/// How wide the labels' column is: the widest label and 2 cells more
fn label_width(shown: &[Shown]) -> usize {
    shown
        .iter()
        .map(|line| Span::raw(line.label.as_ref()).width())
        .max()
        .unwrap_or(0)
        + 2
}

/// The lines under the typed text. An item: one for each of `Editor::rows` (the title, the date, the
/// priority, each field, the calendar, 「+」), read from the typed line as it is before what is typed in a
/// row (that row shows its own text, see `render_cell`), and the item a subtask goes under. A calendar:
/// its name, kind, archived day, short name and the calendar it is inside
fn shown(editor: &Editor, app: &App) -> Vec<Shown> {
    let theme = &app.theme;
    let texts = app.lang.texts();
    let words = &texts.editor_words;
    let text = Style::new().fg(theme.text);
    let muted = Style::new().fg(theme.muted);
    let mut shown: Vec<Shown> = Vec::new();
    let mut push = |row: Option<EditorRow>, label: Cow<'static, str>, value: Span<'static>| {
        shown.push(Shown { row, label, value });
    };
    match &editor.target {
        Target::Edit { .. } | Target::Add(_) => {
            let item = editor.base_item();
            for row in editor.rows() {
                let (label, value): (Cow<'static, str>, Span<'static>) = match (&row, &item) {
                    (EditorRow::Part(Part::Title), Some(item)) => {
                        (words.title.into(), Span::styled(item.title.clone(), text))
                    }
                    (EditorRow::Part(Part::Date), Some(item)) => {
                        let when = item.date.map(|_| texts.when(item)).unwrap_or_default();
                        (words.date.into(), Span::styled(when, text))
                    }
                    (EditorRow::Part(Part::Priority), Some(item)) => {
                        let value = item.priority.map_or_else(Span::default, |priority| {
                            let level = match priority {
                                Priority::High => words.levels[0],
                                Priority::Medium => words.levels[1],
                                Priority::Low => words.levels[2],
                            };
                            Span::styled(level, Style::new().fg(theme.priority(priority)))
                        });
                        (words.priority.into(), value)
                    }
                    // Each `key:value` field, labeled by its key
                    (EditorRow::Part(Part::Field { index, key }), Some(item)) => {
                        let value = item
                            .fields
                            .get(*index)
                            .map(|field| field.value.clone())
                            .unwrap_or_default();
                        (key.clone().into(), Span::styled(value, text))
                    }
                    (EditorRow::Calendar, _) => {
                        let path = editor.calendar().unwrap_or_default().join(" > ");
                        (words.calendar.into(), Span::styled(path, text))
                    }
                    (EditorRow::Add, _) => (words.add[0].into(), Span::styled(words.add[1], muted)),
                    (EditorRow::Part(_), None) => continue,
                };
                // The item a subtask goes under: above the 「+」 row, where the calendar would be
                if row == EditorRow::Add
                    && let Target::Add(Place::ChildOf(parent)) = &editor.target
                {
                    push(
                        None,
                        words.under.into(),
                        Span::styled(parent.title.clone(), text),
                    );
                }
                push(Some(row), label, value);
            }
            // Not an item (yet): only where it goes
            if item.is_none() {
                match (&editor.target, editor.calendar()) {
                    (Target::Add(Place::ChildOf(parent)), _) => push(
                        None,
                        words.under.into(),
                        Span::styled(parent.title.clone(), text),
                    ),
                    (_, Some(path)) => push(
                        None,
                        words.calendar.into(),
                        Span::styled(path.join(" > "), text),
                    ),
                    _ => {}
                }
            }
        }
        Target::AddCalendar { parent, .. } | Target::RenameCalendar { parent, .. } => {
            let heading = crate::tasks::parse(&format!("# {}", editor.input.value().trim()))
                .headings
                .into_iter()
                .next()
                .map(|line| line.heading)
                .filter(|heading| !heading.name.is_empty());
            match &heading {
                Some(heading) => push(
                    None,
                    words.name.into(),
                    Span::styled(heading.name.clone(), text),
                ),
                None => push(
                    None,
                    words.name.into(),
                    Span::styled(words.name_placeholder, muted),
                ),
            }
            if heading.as_ref().is_some_and(|heading| heading.holiday) {
                push(None, words.kind.into(), Span::styled(words.holiday, text));
            }
            if let Some(day) = heading.as_ref().and_then(|heading| heading.archived) {
                push(
                    None,
                    words.archived.into(),
                    Span::styled(texts.date_title(day), text),
                );
            }
            if let Some(short) = heading.as_ref().and_then(|heading| heading.short.clone()) {
                push(None, words.short.into(), Span::styled(short, text));
            }
            let inside = match parent.is_empty() {
                true => texts.top_level.to_string(),
                false => parent.join(" > "),
            };
            push(None, words.inside.into(), Span::styled(inside, text));
        }
    }
    shown
}

/// What the typed text reads as, one field per line with its label in front (only the fields it has), e.g.
/// `標題  Pay rent`, `日期  2026/10/21（三） 10:00`, `優先度  高` (in its color), each `key:value` field under
/// its key (`owner  Sam`), `日曆  Work > SFAP`; then what
/// is wrong, in red on its own line. An item is read leniently (a wrong date stays in the title as text), so
/// the fields show while it is being fixed; an empty title is left blank, an empty name is a gray hint, and
/// neither is called wrong until `Enter` could not save it (`Editor::tried`). A calendar: its name,
/// `類型  假日日曆` for a holiday calendar, `封存  2026/10/26（一）` for an archived one, the calendar it is
/// inside (`上層日曆  最外層` at the top level)
fn fields(editor: &Editor, app: &App) -> Vec<Line<'static>> {
    let theme = &app.theme;
    let texts = app.lang.texts();
    let muted = Style::new().fg(theme.muted);
    let shown = shown(editor, app);
    // Labels padded to the widest one (+ 2 cells), so the values line up
    let label_width = label_width(&shown);
    let mut lines: Vec<Line> = shown
        .into_iter()
        .map(|Shown { label, value, .. }| {
            let padding = " ".repeat(label_width - Span::raw(label.as_ref()).width());
            Line::from(vec![
                Span::raw(" "),
                Span::styled(format!("{label}{padding}"), muted),
                value,
            ])
        })
        .collect();
    let empty = matches!(
        editor.check(),
        Err(Problem::EmptyTitle | Problem::EmptyName)
    );
    if let Err(problem) = editor.check()
        && (!empty || editor.tried)
    {
        lines.push(Line::styled(
            texts.problem(&problem),
            Style::new().fg(theme.error),
        ));
    }
    lines
}

/// What can be typed, after `Syntax:` / 「語法：」: each thing as typed, in the help page's section color
/// (blue; the key color is orange in some themes, like a `!!` priority), then its label (as in the fields,
/// lower case), a `|` in the dimmer line color between two (like the bottom row), e.g.
/// `語法：@2026-10-19 日期 | @10:00 時間 | ! !! !!! 優先度 | #名字 日曆`
/// (today's date; `!` `!!` `!!!` each in its priority's color; `#` only when it can pick a calendar, not
/// for a subtask). A calendar:
/// `語法：type:holiday 假日日曆 | archived:2026-10-19 封存 | short:名字 短名 | #名字 上層日曆` (today's date). Wrapped to `width` cells between the things, the next lines lined up under the first one
fn hints(editor: &Editor, app: &App, width: u16) -> Vec<Line<'static>> {
    let theme = &app.theme;
    let words = &app.lang.texts().editor_words;
    let muted = Style::new().fg(theme.muted);
    let key = Style::new().fg(theme.help_section);
    // Each thing that can be typed: its spans (what to type, a blank, its label)
    let thing = |typed: String, label: &str| {
        vec![
            Span::styled(typed, key),
            Span::styled(format!(" {}", label.to_lowercase()), muted),
        ]
    };
    let mut things = match editor.target {
        Target::AddCalendar { .. } | Target::RenameCalendar { .. } => {
            vec![
                thing("type:holiday".to_string(), words.holiday),
                thing(format!("archived:{}", app.today), words.archived),
                thing(words.short_key.to_string(), words.short),
            ]
        }
        Target::Edit { .. } | Target::Add(_) => {
            let mut priority = Vec::new();
            for (marks, level) in [
                ("!", Priority::Low),
                (" !!", Priority::Medium),
                (" !!!", Priority::High),
            ] {
                priority.push(Span::styled(marks, Style::new().fg(theme.priority(level))));
            }
            priority.push(Span::styled(
                format!(" {}", words.priority.to_lowercase()),
                muted,
            ));
            vec![
                thing(format!("@{}", app.today), words.date),
                thing("@10:00".to_string(), words.time),
                priority,
            ]
        }
    };
    if !editor.hash_list.calendars.is_empty() {
        let label = match editor.target {
            Target::AddCalendar { .. } | Target::RenameCalendar { .. } => words.inside,
            Target::Edit { .. } | Target::Add(_) => words.calendar,
        };
        things.push(thing(words.name_key.to_string(), label));
    }
    let prefix = format!(" {}", words.syntax);
    let indent = Span::raw(prefix.clone()).width();
    let separator = super::hint_separator(app);
    let gap = separator.width();
    let mut lines = vec![vec![Span::styled(prefix, muted)]];
    let mut used = indent;
    for (index, spans) in things.into_iter().enumerate() {
        let size = Line::from(spans.clone()).width();
        // A `|` between things; a thing that does not fit goes on a new line under the first one
        if index > 0 && used + gap + size > usize::from(width) {
            lines.push(vec![Span::raw(" ".repeat(indent))]);
            used = indent;
        } else if index > 0 {
            if let Some(line) = lines.last_mut() {
                line.push(separator.clone());
            }
            used += gap;
        }
        if let Some(line) = lines.last_mut() {
            line.extend(spans);
        }
        used += size;
    }
    lines.into_iter().map(Line::from).collect()
}

/// Draws the `#` list over the editor (see `list_area`): one calendar per row, its full path; the characters
/// that match what was typed in the focus color and bold, the chosen row on the selection background; the
/// keys on the bottom border
fn render_list(frame: &mut Frame, editor: &Editor, app: &App) {
    let theme = &app.theme;
    let keys = app.lang.texts().hash_list_keys;
    let (Some((area, top)), Some(found)) = (
        list_area(app, frame.area(), editor, keys),
        editor.suggestions(),
    ) else {
        return;
    };
    let names = editor.list_names();
    let index = editor.hash_list.index.min(found.len() - 1);
    super::clear_wide_left_of(frame.buffer_mut(), area);
    frame.render_widget(Clear, area);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(theme.focus))
        .title_bottom(super::border_hints(app, keys));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    for (row, (at, found)) in found
        .iter()
        .enumerate()
        .skip(top)
        .take(usize::from(inner.height))
        .enumerate()
    {
        let mut spans = vec![Span::raw(" ")];
        for (position, character) in names[found.index].chars().enumerate() {
            let style = if found.positions.contains(&position) {
                Style::new().fg(theme.focus).add_modifier(Modifier::BOLD)
            } else {
                Style::new().fg(theme.text)
            };
            spans.push(Span::styled(character.to_string(), style));
        }
        // The chosen row: the background across the whole row, not only under the name
        let row_style = if at == index {
            Style::new().bg(theme.selection)
        } else {
            Style::new()
        };
        frame.render_widget(
            Paragraph::new(Line::from(spans)).style(row_style),
            Rect {
                y: inner.y + u16::try_from(row).unwrap_or(0),
                height: 1,
                ..inner
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The words of `text` that `typed_spans` puts in italics
    fn italic_words(text: &str) -> Vec<String> {
        typed_spans(text, Style::new())
            .into_iter()
            .filter(|span| span.style.add_modifier.contains(Modifier::ITALIC))
            .map(|span| span.content.to_string())
            .collect()
    }

    #[test]
    fn the_syntax_in_the_typed_text_is_italic() {
        // A date and the time right after it, a priority, a `#` word; the title and `- [ ]` are not
        assert_eq!(
            italic_words("- [ ] Pay rent !!! @2026-10-21 10:00 #sf"),
            ["!!!", "@2026-10-21", "10:00", "#sf"]
        );
        // A range, a time on the selected day
        assert_eq!(
            italic_words("- Trip @2026-10-20..2026-10-25 and @10:00"),
            ["@2026-10-20..2026-10-25", "@10:00"]
        );
        // Not syntax: a time with no date before it, four `!`, a lone `#`, an e-mail-like `@`
        assert!(italic_words("- [ ] Call at 10:00 !!!! # me@example.com").is_empty());
    }
}
