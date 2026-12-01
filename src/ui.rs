//! Draws the whole screen: the side menu on the far left (only when wide enough; when narrow, `s` shows it
//! over the left side), the main view on the right (layout 1's calendar box + agenda, layout 2's month grid,
//! or the tasks page), the key hints on the bottom row; popups (layout 2's day popup, the edit box, the help
//! page, the settings page) go on top, then the confirm box, and the intro played at start over all of it

mod confirm;
mod day;
mod detail;
mod editor;
pub use editor::EditorClick;
mod help;
mod month;
mod months;
mod notes;
mod picker;
mod planner;
mod settings;
mod side;
mod splash;
mod tabs;
mod tasks;
mod week;

use crate::app::{App, Editor, Focus, Help, Mode, TextSpot, View};
use crate::tasks::{Item, Kind};
use crate::theme::Theme;
use jiff::civil::Date;
use ratatui::{
    Frame,
    buffer::Buffer,
    layout::{Constraint, Layout, Margin, Position, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Clear, Scrollbar, ScrollbarOrientation, ScrollbarState},
};

/// The terminal must be at least this wide to draw the side menu
const SIDE_MIN_WIDTH: u16 = 120;

/// Which layout each of the keys `1` `2` `3` `4` `5` switches to
const VIEW_KEYS: [View; 5] = [
    View::Planner,
    View::Month,
    View::Tasks,
    View::Week,
    View::Day,
];

/// Where the edit box is (so a mouse click outside it can cancel); nothing while it is closed
pub fn editor_area(app: &App) -> Rect {
    app.editor().map_or(Rect::default(), |editor| {
        editor::area(app, areas(app.screen, app).main, editor)
    })
}

/// What a click at (`column`, `row`) hits inside the edit box: the typed line or a row under it that can take
/// the keyboard; `None` elsewhere, or while it is closed
pub fn editor_click(app: &App, column: u16, row: u16) -> Option<EditorClick> {
    let editor = app.editor()?;
    editor::click_at(app, areas(app.screen, app).main, editor, column, row)
}

/// Where the editor's `#` list is and which calendar is on its first row (so a click can pick one); `None`
/// when it is closed
pub fn hash_list_area(app: &App, editor: &Editor) -> Option<(Rect, usize)> {
    editor::list_area(app, app.screen, editor, app.lang.texts().hash_list_keys)
}

/// Where the day popup lays itself out: centered on the main view, or the day page's left pane
fn day_bounds(app: &App) -> Rect {
    let areas = areas(app.screen, app);
    match app.view {
        View::Day => areas.day_list,
        View::Planner | View::Month | View::Tasks | View::Week => areas.main,
    }
}

/// Where the day page's notes box is (nothing on another view)
pub fn notes_area(app: &App) -> Rect {
    match app.view {
        View::Day => areas(app.screen, app).notes,
        View::Planner | View::Month | View::Tasks | View::Week => Rect::default(),
    }
}

/// Which place in the notes' text a click at (`column`, `row`) points at (see `notes::text_at`)
pub fn notes_text_at(app: &App, column: u16, row: u16) -> Option<(usize, usize)> {
    notes::text_at(app, notes_area(app), column, row)
}

/// Where layout 2's day popup (that day's items) is on screen (so a mouse click outside it can close it)
pub fn day_area(app: &App) -> Rect {
    day::area(app, day_bounds(app))
}

/// Where the switch on the day popup's bottom border is (so a click can flip it)
pub fn day_switch_area(app: &App) -> Rect {
    day::switch_area(app, day_bounds(app))
}

/// Which arrow on the day popup's top border a mouse click at (`column`, `row`) hits: -1 = the previous
/// day, 1 = the next (see `day::arrow_at`)
pub fn day_arrow_at(app: &App, column: u16, row: u16) -> Option<i64> {
    day::arrow_at(app, day_bounds(app), column, row)
}

/// Which item in the popup a mouse click at (`column`, `row`) hits (its index in `App::day_items`)
pub fn day_item_at(app: &App, column: u16, row: u16) -> Option<usize> {
    day::item_at(app, day_bounds(app), column, row)
}

/// Which title character in the popup is at (`column`, `row`) (see `day::text_at`)
pub fn day_text_at(app: &App, column: u16, row: u16, clamp: bool) -> Option<TextSpot> {
    day::text_at(app, day_bounds(app), column, row, clamp)
}

/// What a click at (`column`, `row`) means while the confirm box is open: `Some(true)` = its yes button,
/// `Some(false)` = its no button or outside it (cancel), `None` = elsewhere in it, or no box open (see
/// `confirm::click`)
pub fn confirm_click(app: &App, column: u16, row: u16) -> Option<bool> {
    let question = confirm::question(app)?;
    confirm::click(app, app.screen, &question, column, row)
}

/// Where the help page box is on screen (so a mouse click outside it can close it)
pub fn help_area(app: &App, full: bool) -> Rect {
    help::area(app, app.screen, full)
}

/// Whether (`column`, `row`) is on the help page's intro hint (`i`, see `help::intro_hint_at`)
pub fn help_intro_at(app: &App, full: bool, column: u16, row: u16) -> bool {
    help::intro_hint_at(app, app.screen, full, column, row)
}

/// Which file path character on the help page (`help`) is at (`column`, `row`) (see `help::text_at`)
pub fn help_text_at(app: &App, help: Help, column: u16, row: u16, clamp: bool) -> Option<TextSpot> {
    help::text_at(app, app.screen, help, column, row, clamp)
}

/// How many lines the help page can scroll down at most (based on the terminal's current size)
pub fn help_max_scroll(app: &App, full: bool) -> u16 {
    help::max_scroll(app, app.screen, full)
}

/// Where the settings page box is on screen (so a mouse click outside it can close it)
pub fn settings_area(app: &App) -> Rect {
    settings::area(app, app.screen)
}

/// Where the color picker's box is on screen (so a mouse click outside it can cancel); an empty area when
/// it is not open
pub fn picker_area(app: &App) -> Rect {
    app.picker().map_or_else(Rect::default, |picker| {
        picker::area(app, app.screen, picker)
    })
}

/// What a mouse click at (`column`, `row`) hits in the color picker: a channel, and the value of the bar
/// cell when it is on the bar
pub fn picker_at(app: &App, column: u16, row: u16) -> Option<(usize, Option<u8>)> {
    picker::at(app, app.screen, column, row)
}

/// Which settings row a mouse click at (`column`, `row`) hits (its index in `app::rows()`)
pub fn settings_row_at(app: &App, column: u16, row: u16) -> Option<usize> {
    settings::row_at(app, app.screen, column, row)
}

/// The calendar name in front of an item's line in the day popup when it is not grouped by calendar: its
/// calendar's short name when it has one (`short_name`), otherwise its outermost calendar (`CAIS` for
/// `CAIS > 2603_…`), its first `SHORT_WIDTH` cells like a short name; `None` outside any calendar, or in a
/// holiday calendar (those items are blue already)
fn calendar_tag(item: &Item) -> Option<&str> {
    let group = item.group.as_ref().filter(|group| !group.holiday)?;
    Some(short_name(item).unwrap_or_else(|| first_cells(group.outermost(), SHORT_WIDTH)))
}

/// The first `cells` cells of `text` (a wide character that does not fit is left out), e.g. 8 cells of
/// `Month-end` → `Month-en`
fn first_cells(text: &str, cells: usize) -> &str {
    let mut used = 0;
    let end = text
        .char_indices()
        .find(|&(_, c)| {
            used += Span::raw(c.to_string()).width();
            used > cells
        })
        .map_or(text.len(), |(at, _)| at);
    &text[..end]
}

/// An item's whole calendar path, e.g. `CAIS > 2603_中信_CAIS_CAMS報表轉送CAIS系統`; `None` outside any calendar
fn calendar_path(item: &Item) -> Option<String> {
    let group = item.group.as_ref()?;
    let names: Vec<&str> = group
        .parents
        .iter()
        .chain([&group.name])
        .map(String::as_str)
        .collect();
    Some(names.join(" > "))
}

/// A check box and the space after it: `✓ ` when `checked`, else `◌ `. Most common terminal fonts have
/// both, so the terminal seldom borrows them from another font (a borrowed symbol may be drawn wrong).
/// The space is a no-break space (U+00A0), which looks the same as a plain one: with a font that lacks
/// the symbol, the terminal often borrows it from a wide CJK font, and Ghostty draws such a borrowed
/// symbol two cells wide when a plain space follows it, covering the space (any other character after it
/// keeps it one cell)
fn check_box(checked: bool) -> &'static str {
    if checked { "✓\u{a0}" } else { "◌\u{a0}" }
}

/// What an item's line starts with in the day popup and on the tasks page, so a wrapped title cannot pass
/// for the next item: a task's check box (`✓` once done, see `check_box`; in progress is `◌`, its title
/// has 🚧), an event's `∙` and a space
fn item_marker(item: &Item) -> &'static str {
    match item.kind {
        Kind::Task => check_box(item.done),
        Kind::Event => "∙ ",
    }
}

/// Put in front of an in-progress (`[/]`) item's title: 🚧 (an emoji: always 2 cells wide, its own colors)
/// and a space
const IN_PROGRESS_ICON: &str = "🚧 ";

/// An item's title in `color`, the same in every view: crossed out once done (unless `cross_out_done` is
/// off); while in progress (`[/]`) bold, with 🚧 in front
fn title_span(item: &Item, color: Color, app: &App) -> Span<'static> {
    let style = Style::new().fg(color);
    if item.done && app.settings.cross_out_done {
        Span::styled(
            item.title.clone(),
            style.add_modifier(Modifier::CROSSED_OUT),
        )
    } else if item.in_progress {
        Span::styled(
            format!("{IN_PROGRESS_ICON}{}", item.title),
            style.add_modifier(Modifier::BOLD),
        )
    } else {
        Span::styled(item.title.clone(), style)
    }
}

/// The number of an item's place on its day (`order:N`, see `Item::order`) as the calendar views write it
/// in front of the item's time and title: a badge, the number alone in reverse video (one cell up to 9: a
/// block in `color`, the item's own, with the number cut out of it; bold), then a space, e.g. 「1 」;
/// nothing for an item without a number. Plain digits on purpose: the keycap emoji (`1️⃣`: a digit,
/// U+FE0F and U+20E3) end up a cell off in some terminals. The month grid's cells write it too; the tasks
/// page (file order) and the detail box (which lists the field) do not
fn order_spans(item: &Item, color: Color) -> Vec<Span<'static>> {
    let Some(order) = item.order() else {
        return Vec::new();
    };
    let badge = Style::new()
        .fg(color)
        .add_modifier(Modifier::REVERSED | Modifier::BOLD);
    vec![Span::styled(order.to_string(), badge), Span::raw(" ")]
}

/// What follows an item's title in the lists (the agenda, the day popup, the week view, the tasks page),
/// in `muted` and never crossed out: ` [Sam]` for its owner (the first `owner:` field), then ` »` when it
/// has a body (notes under it, see `Item::body`). Each list puts it at the end of its own line; the month
/// grid's cells leave it out (too narrow)
fn after_title(item: &Item, app: &App) -> Vec<Span<'static>> {
    let style = Style::new().fg(app.theme.muted);
    let owner = item
        .owner()
        .map(|owner| Span::styled(format!(" [{owner}]"), style));
    let body = (!item.body.is_empty()).then(|| Span::styled(BODY_MARK, style));
    owner.into_iter().chain(body).collect()
}

/// Put after the title of an item with a body (`»` is East Asian Width N: one cell everywhere)
const BODY_MARK: &str = " »";

/// The most cells of a calendar's short name the lists show (4 CJK characters)
const SHORT_WIDTH: usize = 8;

/// The short name of an item's calendar (`short:<name>` in its heading, see `Heading::short`) as the lists
/// write it: its first `SHORT_WIDTH` cells (a wide character that does not fit is left out); `None` when its
/// calendar has none
fn short_name(item: &Item) -> Option<&str> {
    let short = item.group.as_ref()?.short.as_deref()?;
    Some(first_cells(short, SHORT_WIDTH))
}

/// How wide the short-name column of a list of items is: the widest `short_name` among them, so the titles
/// start in the same cell; 0 when none of them has one (no column then)
fn short_column<'a>(items: impl IntoIterator<Item = &'a Item>) -> usize {
    items
        .into_iter()
        .filter_map(short_name)
        .map(|short| Span::raw(short).width())
        .max()
        .unwrap_or(0)
}

/// An item's cells in a list's short-name column, `column` cells wide (see `short_column`): the short name of
/// its calendar in `muted`, blanks up to the column's width and one more before what follows, e.g.
/// 「API     」; all blanks for an item whose calendar has none. `None` when the list has no column
fn short_span(item: &Item, column: usize, app: &App) -> Option<Span<'static>> {
    if column == 0 {
        return None;
    }
    let short = short_name(item).unwrap_or_default();
    let pad = column.saturating_sub(Span::raw(short).width()) + 1;
    Some(Span::styled(
        format!("{short}{}", " ".repeat(pad)),
        Style::new().fg(app.theme.muted),
    ))
}

/// If the cell left of a popup (`area`) holds a CJK character (2 cells wide), its
/// second half covers the popup's left border (the terminal gets the character
/// but not the border): replace it with a space before drawing the popup
fn clear_wide_left_of(buffer: &mut Buffer, area: Rect) {
    let Some(x) = area.x.checked_sub(1) else {
        return;
    };
    for y in area.top()..area.bottom() {
        if let Some(cell) = buffer.cell_mut((x, y))
            && Span::raw(cell.symbol()).width() > 1
        {
            cell.set_symbol(" ");
        }
    }
}

/// Clears a popup's `area` and a ring of one blank cell around it (only the part inside `bounds`), so the
/// box does not run into the text around it
fn clear_with_ring(frame: &mut Frame, area: Rect, bounds: Rect) {
    let ring = area.outer(Margin::new(1, 1)).intersection(bounds);
    clear_wide_left_of(frame.buffer_mut(), ring);
    frame.render_widget(Clear, ring);
}

/// When a popup (`area`) cannot show everything, draw a scrollbar on its right border: the track is the
/// border itself (not drawn separately), and the thick part = where the visible part sits in the whole page.
/// `scroll` = lines scrolled down, `max` = the most lines it can scroll, `visible` = lines visible at once
fn render_scrollbar(
    frame: &mut Frame,
    area: Rect,
    scroll: u16,
    max: u16,
    visible: u16,
    theme: &Theme,
) {
    let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .track_symbol(None)
        .begin_symbol(None)
        .end_symbol(None)
        .thumb_symbol("┃")
        .thumb_style(Style::new().fg(theme.label));
    // There are max + 1 positions to stop at (0..=max), and visible lines show at once
    let mut state = ScrollbarState::new(usize::from(max) + 1)
        .position(usize::from(scroll))
        .viewport_content_length(usize::from(visible));
    // Leave out the rounded corners: the scrollbar goes only on the straight part of the right border
    frame.render_stateful_widget(scrollbar, area.inner(Margin::new(0, 1)), &mut state);
}

/// Whether (`column`, `row`) is inside the open detail box: see `detail::contains`
pub fn detail_contains(app: &App, column: u16, row: u16) -> bool {
    detail::contains(app, column, row)
}

/// How far down the open detail box can scroll: see `detail::max_scroll`
pub fn detail_max_scroll(app: &App) -> u16 {
    detail::max_scroll(app)
}

/// How wide the side menu is (incl. its border) when it is on screen: see `side::width`
pub fn side_width(app: &App) -> u16 {
    side::width(app)
}

/// Whether the terminal (`screen`) is wide enough to draw the side menu
pub fn side_fits(screen: Rect) -> bool {
    screen.width >= SIDE_MIN_WIDTH
}

/// Narrow screen with the keyboard in the side menu (after `s`): where the side menu sits over the left of
/// the main view; `None` otherwise (so a mouse click outside it can hide it)
pub fn side_overlay(app: &App) -> Option<Rect> {
    side_overlay_in(app.screen, app)
}

/// Same as `side_overlay`, for a terminal the size of `screen`
fn side_overlay_in(screen: Rect, app: &App) -> Option<Rect> {
    if side_fits(screen) || app.focus != Focus::Side {
        return None;
    }
    let main = areas(screen, app).main;
    Some(Rect {
        width: side::width(app).min(main.width),
        ..main
    })
}

/// Whether terminal cell (`column`, `row`) is on the side menu's right border, which the mouse drags to change
/// its width. Wide: the main view's left border right next to it counts too (two lines side by side, either
/// one can be grabbed). Narrow: only the border of the side menu called up over the screen (right of it is
/// the main view, where a click hides the side menu)
pub fn on_side_border(app: &App, column: u16, row: u16) -> bool {
    let (side, beside) = match side_overlay(app) {
        Some(overlay) => (overlay, 0),
        None => (areas(app.screen, app).side, 1),
    };
    let border = side.right().saturating_sub(1);
    side.width > 0
        && (side.top()..side.bottom()).contains(&row)
        && (border..=border + beside).contains(&column)
}

/// `day`'s items in the order its cell lists them: the month grid puts the multi-day bars on their lines first
/// (`month::cell_items`); the week view's boxes (and anywhere else) in `App::items_on` order
pub fn cell_items(app: &App, day: Date) -> Vec<&Item> {
    match app.view {
        View::Month => month::cell_items(app, day),
        View::Planner | View::Tasks | View::Week | View::Day => app.items_on(day),
    }
}

/// Whether the calendar's cells / boxes are tall enough to list items (`Tab` goes in only then): the month
/// grid's cells more than 1 line (1 line = dots only), the week view's boxes at least 1 line inside
pub fn cells_show_items(app: &App) -> bool {
    let main = areas(app.screen, app).main;
    match app.view {
        View::Month => month::shows_items(main, app),
        View::Week => week::shows_items(main),
        View::Planner | View::Tasks | View::Day => false,
    }
}

/// Where each part of the screen is
struct Areas {
    /// Top row: the tab bar (the views `1` `2` `3` `4` switch to); height 0 when it is off (`tab_bar = false`)
    tabs: Rect,
    /// Far left: the side menu (the list of calendars); width 0 when it is not drawn
    side: Rect,
    /// The whole block right of the side menu, below the tab bar and above the key
    /// hints: layout 2's month grid and the tasks page are drawn here
    main: Rect,
    /// Left side of layout 1: the calendar box
    calendar: Rect,
    /// Right side of layout 1: the agenda, on the same rows as the
    /// calendar box; its header shows the selected day on the right
    agenda: Rect,
    /// Left of the day page: the selected day's items (the day popup's list), `[day_page] list_percent` of
    /// the width
    day_list: Rect,
    /// Right of the day page: the notes, the rest of the width
    notes: Rect,
    /// Bottom row: the key hints
    hints: Rect,
}

/// Splits the whole terminal (`screen`) into parts; drawing and
/// mouse hit-testing both use this, so the two always agree
///
/// The side menu is there only when the terminal is wide enough
/// and `s` has not hidden it; its width follows the calendar names
fn areas(screen: Rect, app: &App) -> Areas {
    // The tab bar takes the top row unless `tab_bar = false`
    let [tabs, main, hints] = Layout::vertical([
        Constraint::Length(u16::from(app.settings.tab_bar)),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(screen);
    let side_width = if side_fits(screen) && !app.settings.calendar_list.hidden {
        side::width(app)
    } else {
        0
    };
    let [side, main] =
        Layout::horizontal([Constraint::Length(side_width), Constraint::Fill(1)]).areas(main);
    let [calendar, agenda] = Layout::horizontal([
        Constraint::Length(planner::CALENDAR_WIDTH),
        Constraint::Fill(1),
    ])
    .areas(main);
    let [day_list, notes] = Layout::horizontal([
        Constraint::Length(list_width(main.width, app.settings.day_page.list_percent())),
        Constraint::Fill(1),
    ])
    .areas(main);
    Areas {
        tabs,
        side,
        main,
        calendar,
        agenda,
        day_list,
        notes,
        hints,
    }
}

/// How many of `width` cells the day page's list takes at `percent` (rounded down)
fn list_width(width: u16, percent: u16) -> u16 {
    u16::try_from(u32::from(width) * u32::from(percent) / 100).unwrap_or(width)
}

/// Whether terminal cell (`column`, `row`) is on the line between the day page's list and its notes (the
/// list's right border or the notes' left border, side by side: either one can be grabbed), which the mouse
/// drags to change how wide each is
pub fn on_day_split(app: &App, column: u16, row: u16) -> bool {
    let areas = areas(app.screen, app);
    let border = areas.notes.x;
    app.view == View::Day
        && areas.day_list.width > 0
        && (areas.notes.top()..areas.notes.bottom()).contains(&row)
        && (border.saturating_sub(1)..=border).contains(&column)
}

/// The list's share of the day page (percent) that puts its right border at terminal column `column`
/// (dragging the line between the list and the notes)
pub fn day_split_percent(app: &App, column: u16) -> u16 {
    let main = areas(app.screen, app).main;
    let width = u32::from(column.saturating_sub(main.x)) + 1;
    let percent = (width * 100 + u32::from(main.width) / 2) / u32::from(main.width.max(1));
    u16::try_from(percent).unwrap_or(u16::MAX)
}

/// Which view's tab in the tab bar terminal cell (`column`, `row`) is on; `None` = not on a tab
pub fn tab_at(app: &App, column: u16, row: u16) -> Option<View> {
    tabs::view_at(areas(app.screen, app).tabs, app, column, row)
}

/// What a mouse click hit
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Click {
    /// A day on the calendar
    Day(Date),
    /// An item in the agenda: its index in `App::agenda()`
    Item(usize),
    /// A calendar in the side menu: its index in `App::groups`
    Group(usize),
    /// The 「隱藏全部」 row above the calendars in the side menu
    HideAll,
    /// The 「隱藏做完的」 row above the calendars in the side menu
    HideDone,
    /// A row of the tasks page: its index in `App::tasks_rows()`; `on_marker` = the click was
    /// on `▸` / `▾` (expand / collapse)
    TaskRow { row: usize, on_marker: bool },
    /// An item where the calendar itself lists it (a week view box): `day`'s item `index` in
    /// `cell_items` order
    CellItem { day: Date, index: usize },
    /// A line saying how many more items a day has (a week view box's 「還有 N 件」 / 「上面還有 N 件」, the
    /// month grid's `+N`): opens that day's popup
    More(Date),
}

/// What a mouse click at terminal cell (`column`, `row`) hits;
/// `None` when it is not on a day, an item or a calendar
pub fn click_at(app: &App, column: u16, row: u16) -> Option<Click> {
    let areas = areas(app.screen, app);
    // side menu: on the far left when wide enough; when narrow, called up over the left side
    let side = side_overlay(app).unwrap_or(areas.side);
    if side.contains(Position::new(column, row)) {
        return side::click_at(side, app, column, row);
    }
    match app.view {
        View::Planner => planner::click_at(areas.calendar, areas.agenda, app, column, row),
        View::Month => month::click_at(areas.main, app, column, row),
        View::Tasks => tasks::click_at(areas.main, app, column, row),
        View::Week => week::click_at(areas.main, app, column, row),
        // The list takes its clicks the popup's way (`App::on_day_page_list`)
        View::Day => None,
    }
}

/// Draws the whole screen: in the middle, the side menu on the far left (only when wide enough; when narrow,
/// `s` shows it over the left side), and on the right layout 1's calendar box + agenda, layout 2's month grid
/// or the tasks page; the key hints on the bottom row; open popups (layout 2's day popup, the edit box, the
/// help page, the settings page) are drawn last, on top
pub fn render(frame: &mut Frame, app: &mut App) {
    let texts = app.lang.texts();
    let theme = &app.theme;
    let Areas {
        tabs: tabs_area,
        side: side_area,
        main: main_area,
        calendar: calendar_area,
        agenda: agenda_area,
        day_list: day_list_area,
        notes: notes_area,
        hints,
    } = areas(frame.area(), app);
    // Bottom row: rescheduling (which item is moving, how to confirm) > notice (write failed, reloaded; the
    // next key brings the hints back) > key hints
    if let Some(moving) = app.moving() {
        frame.render_widget(
            Line::styled(
                texts.moving(&moving.item.title),
                Style::new().fg(theme.notice),
            ),
            hints,
        );
    } else if let Some(notice) = &app.notice {
        frame.render_widget(
            Line::styled(texts.notice(notice), Style::new().fg(theme.notice)),
            hints,
        );
    } else {
        // The tasks page has its own key hints; while layout 2's popup or the calendar list has the keyboard,
        // show its keys
        let line = match app.view {
            View::Day if app.focus == Focus::Day => hints_line(app, texts.hints_day_page),
            _ if app.focus == Focus::Notes => hints_line(app, texts.hints_notes),
            _ if app.focus == Focus::Day => hints_line(app, texts.hints_day),
            _ if app.focus == Focus::Side => hints_line(app, texts.hints_side),
            View::Tasks => hints_line(app, texts.hints_tasks),
            View::Planner | View::Month | View::Week | View::Day => hints_line(app, texts.hints),
        };
        frame.render_widget(line, hints);
    }
    // A note at the bottom right (`App::toast`, e.g. 「已複製 11 個字」): over the end of the bottom row, a
    // blank cell on each side. Colored by its span, not the line: a line's style would color the whole row,
    // the key hints left of it too
    if let Some((toast, _)) = app.toast {
        frame.render_widget(
            Line::from(Span::styled(
                format!(" {} ", texts.toast(toast)),
                Style::new().fg(theme.notice),
            ))
            .right_aligned(),
            hints,
        );
    }
    tabs::render(frame, tabs_area, app);
    if side_area.width > 0 {
        side::render(frame, side_area, app);
    }
    // The side menu and the main view change `app` (they remember the scroll position); by now the `theme`
    // borrowed above is no longer used. Popups go on top of them
    match app.view {
        View::Planner => planner::render(frame, calendar_area, agenda_area, app),
        View::Month => month::render(frame, main_area, app),
        View::Tasks => tasks::render(frame, main_area, app),
        View::Week => week::render(frame, main_area, app),
        View::Day => {
            day::render(frame, day_list_area, app);
            notes::render(frame, notes_area, app);
        }
    }
    // The side menu called up on a narrow screen: drawn over the left of the main view
    if let Some(area) = side_overlay_in(frame.area(), app) {
        frame.render_widget(Clear, area);
        side::render(frame, area, app);
    }
    // Layout 2's day popup: over the month grid (the edit box, help page and so on go on top of it)
    if matches!(app.view, View::Planner | View::Month | View::Week) && app.focus == Focus::Day {
        day::render(frame, main_area, app);
    }
    // The edit box, help page and settings page go on top of everything
    match &app.mode {
        Mode::Editor(editor) => editor::render(frame, editor, app),
        Mode::Detail(_) => detail::render(frame, app),
        Mode::Help(help) => help::render(frame, app, *help),
        Mode::Settings { page, .. } => {
            // First scroll so the chosen row is visible (kept in the settings page's `top` and
            // `colors_top`), then draw
            let page = settings::scrolled(app, frame.area(), *page);
            if let Mode::Settings { page: stored, .. } = &mut app.mode {
                *stored = page;
            }
            settings::render(frame, app, page);
            if let Some(picker) = app.picker() {
                picker::render(frame, app, picker);
            }
        }
        // The intro played at start: over the whole screen
        Mode::Splash { opened } => {
            let seconds = opened.elapsed().as_secs_f64();
            splash::render(frame, app, seconds);
        }
        // Rescheduling: shown on the bottom row (already drawn above); the confirm box: below
        Mode::ConfirmCheck(_)
        | Mode::ConfirmDelete(..)
        | Mode::ConfirmDeleteCalendar { .. }
        | Mode::Moving(_)
        | Mode::Normal => {}
    }
    // The confirm box (asking whether to check off, delete, reset all settings): over everything else
    if let Some(question) = confirm::question(app) {
        confirm::render(frame, app, &question);
    }
}

/// Key hints on the bottom row and on boxes' bottom borders: `hints` is groups two spaces apart
/// (` jk move  Space check`); each group in `muted`, with a `|` in the dimmer `line` color between two
/// groups (` jk move | Space check`)
fn hint_spans(app: &App, hints: &'static str) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    for (index, group) in hints.trim().split("  ").enumerate() {
        if index > 0 {
            spans.push(hint_separator(app));
        }
        spans.push(Span::styled(group, Style::new().fg(app.theme.muted)));
    }
    spans
}

/// The ` | ` between two groups of key hints, in the `line` color (dimmer than the hints)
fn hint_separator(app: &App) -> Span<'static> {
    Span::styled(" | ", Style::new().fg(app.theme.line))
}

/// The bottom row of only `hints` (the day popup's, the calendar list's), one space in from the left
fn hints_line(app: &App, hints: &'static str) -> Line<'static> {
    let mut spans = vec![Span::raw(" ")];
    spans.extend(hint_spans(app, hints));
    Line::from(spans)
}

/// Key hints on a box's bottom border (help page, editor, settings page, color picker), split by `|` like
/// the bottom row's, with a blank at each end; a box sized for its hints makes room for this line's width
fn border_hints(app: &App, hints: &'static str) -> Line<'static> {
    let mut spans = vec![Span::raw(" ")];
    spans.extend(hint_spans(app, hints));
    spans.push(Span::raw(" "));
    Line::from(spans)
}

#[cfg(test)]
mod tests;
