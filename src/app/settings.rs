//! Settings page (`,`): the config file's settings as one list (theme,
//! switches, each role's color), drawn over the middle of the screen;
//! changes show on screen right away, and are saved to the config file on close
//!
//! `j` / `k` choose a row, `h` / `l` (`Space`, `Enter`) change that row's
//! value, `e` on a color row opens the color picker (`picker.rs`), `r` resets that row, `R` resets
//! everything (after asking in the confirm box: press `y`), `q` / `Esc` / `,` or a click outside the box
//! closes it

use super::{App, Focus, Mode, Notice, View};
use crate::config::{self, CalendarListSettings, DayPageSettings, Settings};
use crate::theme::{self, Theme};
use crate::ui;
use ratatui::{
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind},
    layout::Position,
};

/// The settings page is open: which row is chosen, where it
/// is scrolled, and whether it is asking to reset everything
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SettingsPage {
    /// Which row of `rows()` is chosen
    pub row: usize,
    /// When it does not fit on screen, which line is at the top of the box
    /// (each draw scrolls so the chosen row is visible, see `ui::settings`)
    pub top: usize,
    /// The first color shown in `[colors]` (0 = `text`): the section shows a few colors at a time and
    /// scrolls inside to the chosen one (see `ui::settings`)
    pub colors_top: usize,
    /// `R` was pressed and it is asking whether to reset everything (in the confirm box, `ui::confirm`)
    pub confirm_reset: bool,
}

/// A part of the screen a setting changes something on (the settings page dims a setting while none of its
/// places is on screen)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// One of the views (`1` `2` `3` `4` `5`)
    View(View),
    /// The calendar list on the left, while it is on screen
    CalendarList,
    /// The terminal is wide enough for the calendar list at the far left, shown or hidden (narrower, it is
    /// only called up over the left with `s`)
    SideRoom,
    /// The day popup (layouts 1 and 2), while it is open
    DayPopup,
}

/// One row of the settings page = one setting in the config file
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Row {
    /// The top-level `theme`: which built-in theme to use
    Theme,
    /// The top-level `cross_out_done`
    CrossOutDone,
    /// The top-level `tab_bar`
    TabBar,
    /// The top-level `weekly_intro`
    WeeklyIntro,
    /// `[calendar] relative_weeks`
    RelativeWeeks,
    /// `[calendar] first_day_of_week`: one of two days, not a switch
    FirstDayOfWeek,
    /// `[calendar] dots`
    Dots,
    /// `[month] grid_lines`
    GridLines,
    /// `[month] center_cursor`
    CenterCursor,
    /// `[month] overflow`
    Overflow,
    /// `[calendar_list] width`: a number or auto, not a switch
    ListWidth,
    /// `[calendar_list] hide_done`
    HideDone,
    /// `[calendar_list] hidden`
    Hidden,
    /// `[day_popup] by_calendar`
    ByCalendar,
    /// `[day_page] list_percent`: a number, not a switch
    ListPercent,
    /// One role in `[colors]` (a name in `theme::ROLES`): overrides that color of the theme
    Color(&'static str),
}

/// The settings page's rows, in display order (same as the config file:
/// top-level first, rows of the same table together; each role's color last)
pub fn rows() -> Vec<Row> {
    let mut rows = vec![
        Row::Theme,
        Row::CrossOutDone,
        Row::TabBar,
        Row::WeeklyIntro,
        Row::RelativeWeeks,
        Row::FirstDayOfWeek,
        Row::Dots,
        Row::GridLines,
        Row::CenterCursor,
        Row::Overflow,
        Row::ListWidth,
        Row::HideDone,
        Row::Hidden,
        Row::ByCalendar,
        Row::ListPercent,
    ];
    rows.extend(theme::ROLES.map(Row::Color));
    rows
}

impl Row {
    /// Which table of the config file this row is in (`[calendar]`, `[month]`, `[colors]`);
    /// `None` for the top level (`theme`, `cross_out_done`, `tab_bar`, `weekly_intro`). The settings page is split into
    /// sections by this
    /// too
    pub fn section(self) -> Option<&'static str> {
        match self {
            Self::Theme | Self::CrossOutDone | Self::TabBar | Self::WeeklyIntro => None,
            Self::RelativeWeeks | Self::FirstDayOfWeek | Self::Dots => Some("calendar"),
            Self::GridLines | Self::CenterCursor | Self::Overflow => Some("month"),
            Self::ListWidth | Self::HideDone | Self::Hidden => Some("calendar_list"),
            Self::ByCalendar => Some("day_popup"),
            Self::ListPercent => Some("day_page"),
            Self::Color(_) => Some("colors"),
        }
    }

    /// The places this setting changes something on (the settings page dims it while none of them is on
    /// screen, see `applies_here`); `None` = everywhere
    pub fn places(self) -> Option<&'static [Place]> {
        const CALENDARS: &[Place] = &[
            Place::View(View::Planner),
            Place::View(View::Month),
            Place::View(View::Week),
        ];
        // Layout 1's calendar and the week view's small one
        const PLANNER: &[Place] = &[Place::View(View::Planner), Place::View(View::Week)];
        const MONTH: &[Place] = &[Place::View(View::Month)];
        match self {
            // Every calendar: their columns and week numbers
            Self::RelativeWeeks | Self::FirstDayOfWeek => Some(CALENDARS),
            // Only layout 1's calendar and the week view's small one have dots
            Self::Dots => Some(PLANNER),
            Self::GridLines | Self::CenterCursor | Self::Overflow => Some(MONTH),
            Self::ListWidth => Some(&[Place::CalendarList]),
            Self::Hidden => Some(&[Place::SideRoom]),
            Self::ByCalendar => Some(&[Place::DayPopup]),
            Self::ListPercent => Some(&[Place::View(View::Day)]),
            // Colors only the calendars draw: week numbers, and in layouts 1 and 2 the year line; the month
            // grid's own: its grid lines and multi-day bars
            Self::Color("week_number" | "week_number_dim") => Some(CALENDARS),
            Self::Color("year_line") => {
                Some(&[Place::View(View::Planner), Place::View(View::Month)])
            }
            Self::Color("grid" | "range" | "range_alt") => Some(MONTH),
            // Only layout 1's calendar and the week view's small one have brackets around the selected day
            // (the month grid gives it a background) and underline overlapping multi-day items
            Self::Color("selected" | "range_overlap") => Some(PLANNER),
            // The calendar list's ✓ and the day popup's switch
            Self::Color("checked") => Some(&[Place::CalendarList, Place::DayPopup]),
            // Text is dragged over in the day popup and on the help page; the help page is never open
            // with the settings page
            Self::Color("text_selection") => Some(&[Place::DayPopup]),
            // The intro is never on screen with the settings page; the row stays lit like the other
            // settings that are not tied to one place
            Self::Theme
            | Self::CrossOutDone
            | Self::TabBar
            | Self::WeeklyIntro
            | Self::HideDone
            | Self::Color(_) => None,
        }
    }

    /// Whether this setting changes something on screen now: one of its places is (see `App::on_screen`)
    pub fn applies_here(self, app: &App) -> bool {
        self.places()
            .is_none_or(|places| places.iter().any(|&place| app.on_screen(place)))
    }

    /// The name shown on the left = the name in the config file (pinned by a test)
    pub fn name(self) -> &'static str {
        match self {
            Self::Theme => "theme",
            Self::CrossOutDone => "cross_out_done",
            Self::TabBar => "tab_bar",
            Self::WeeklyIntro => "weekly_intro",
            Self::RelativeWeeks => "relative_weeks",
            Self::FirstDayOfWeek => "first_day_of_week",
            Self::Dots => "dots",
            Self::GridLines => "grid_lines",
            Self::CenterCursor => "center_cursor",
            Self::Overflow => "overflow",
            Self::ListWidth => "width",
            Self::HideDone => "hide_done",
            Self::Hidden => "hidden",
            Self::ByCalendar => "by_calendar",
            Self::ListPercent => "list_percent",
            Self::Color(role) => role,
        }
    }

    /// For switch rows, that `bool` in `settings` (`&mut`: for changing
    /// and resetting); `theme`, the first day of the week, the width and colors are not switches, so `None`
    fn switch(self, settings: &mut Settings) -> Option<&mut bool> {
        match self {
            Self::Theme
            | Self::FirstDayOfWeek
            | Self::ListWidth
            | Self::ListPercent
            | Self::Color(_) => None,
            Self::CrossOutDone => Some(&mut settings.cross_out_done),
            Self::TabBar => Some(&mut settings.tab_bar),
            Self::WeeklyIntro => Some(&mut settings.weekly_intro),
            Self::RelativeWeeks => Some(&mut settings.calendar.relative_weeks),
            Self::Dots => Some(&mut settings.calendar.dots),
            Self::GridLines => Some(&mut settings.month.grid_lines),
            Self::CenterCursor => Some(&mut settings.month.center_cursor),
            Self::Overflow => Some(&mut settings.month.overflow),
            Self::HideDone => Some(&mut settings.calendar_list.hide_done),
            Self::Hidden => Some(&mut settings.calendar_list.hidden),
            Self::ByCalendar => Some(&mut settings.day_popup.by_calendar),
        }
    }

    /// The current value (text drawn on the right): switches are `on` / `off`, `theme` is the theme's name,
    /// the first day of the week its name in the config file (`sunday` / `monday`), the width is a number
    /// (the one that counts, see `CalendarListSettings::width`) or `auto`; colors are their palette name (a
    /// color not in the palette is written as itself, e.g. `#010203`). `theme` = the screen colors built
    /// from `settings`
    pub fn value(self, settings: &Settings, theme: &Theme) -> String {
        let on_off = |on: bool| if on { "on" } else { "off" }.to_string();
        match self {
            Self::Theme => settings.theme.clone(),
            Self::Color(_) => {
                let Some(color) = self.color(theme) else {
                    return String::new();
                };
                theme::choices(&settings.theme)
                    .iter()
                    .find(|&&(_, choice)| choice == color)
                    .map_or_else(|| theme::color_text(color), |(name, _)| name.clone())
            }
            Self::CrossOutDone => on_off(settings.cross_out_done),
            Self::TabBar => on_off(settings.tab_bar),
            Self::WeeklyIntro => on_off(settings.weekly_intro),
            Self::RelativeWeeks => on_off(settings.calendar.relative_weeks),
            Self::FirstDayOfWeek => settings.calendar.first_day_of_week.name().to_string(),
            Self::Dots => on_off(settings.calendar.dots),
            Self::GridLines => on_off(settings.month.grid_lines),
            Self::CenterCursor => on_off(settings.month.center_cursor),
            Self::Overflow => on_off(settings.month.overflow),
            Self::HideDone => on_off(settings.calendar_list.hide_done),
            Self::Hidden => on_off(settings.calendar_list.hidden),
            Self::ByCalendar => on_off(settings.day_popup.by_calendar),
            Self::ListWidth => settings
                .calendar_list
                .width()
                .map_or_else(|| "auto".to_string(), |width| width.to_string()),
            Self::ListPercent => settings.day_page.list_percent().to_string(),
        }
    }

    /// For color rows, the current color in `theme` (the screen
    /// colors built from the settings); `None` for other rows
    pub fn color(self, theme: &Theme) -> Option<ratatui::style::Color> {
        let Self::Color(role) = self else {
            return None;
        };
        theme.color(role)
    }

    /// Changes this row's value: switches on ⇄ off, the first day of the week sunday ⇄ monday (either
    /// way); `theme` goes to the next (`step` = 1) / previous (-1) theme in built-in order;
    /// colors go to the next / previous one in the theme's palette
    /// (terminal's 16 colors if there is no palette). Both wrap around.
    /// The width gets 1 cell wider / narrower and fixed, stopping at `MIN_WIDTH` / `MAX_WIDTH` (no
    /// wrapping); auto counts as `AUTO_MAX_WIDTH` here (`App::change_setting` first fixes it at the width
    /// on screen). The day page's list takes 5% more / less, stopping at `MIN_LIST_PERCENT` /
    /// `MAX_LIST_PERCENT`
    fn change(self, settings: &mut Settings, step: isize) {
        if let Some(switch) = self.switch(settings) {
            *switch = !*switch;
            return;
        }
        match self {
            Self::FirstDayOfWeek => {
                let first = &mut settings.calendar.first_day_of_week;
                *first = first.other();
            }
            Self::ListWidth => {
                let list = &mut settings.calendar_list;
                let width = list.width().unwrap_or(CalendarListSettings::AUTO_MAX_WIDTH);
                list.width = Some(
                    width
                        .saturating_add_signed(i16::try_from(step).unwrap_or(0))
                        .clamp(
                            CalendarListSettings::MIN_WIDTH,
                            CalendarListSettings::MAX_WIDTH,
                        ),
                );
            }
            Self::ListPercent => {
                let page = &mut settings.day_page;
                page.list_percent = page
                    .list_percent()
                    .saturating_add_signed(i16::try_from(step * 5).unwrap_or(0))
                    .clamp(
                        DayPageSettings::MIN_LIST_PERCENT,
                        DayPageSettings::MAX_LIST_PERCENT,
                    );
            }
            Self::Color(role) => {
                let choices = theme::choices(&settings.theme);
                let current = Theme::build(&settings.theme, &settings.colors)
                    .ok()
                    .and_then(|theme| theme.color(role));
                // If the current color is not in the palette (e.g. a
                // hand-written color code), start from the first (or last)
                let next = match choices
                    .iter()
                    .position(|&(_, color)| Some(color) == current)
                {
                    Some(index) => wrap(index, step, choices.len()),
                    None if step > 0 => 0,
                    None => choices.len() - 1,
                };
                let color = choices[next].1;
                // Same as the theme's own color: don't record it (the config file only records changes)
                let base = Theme::builtin(&settings.theme).and_then(|theme| theme.color(role));
                if Some(color) == base {
                    settings.colors.remove(role);
                } else {
                    settings
                        .colors
                        .insert(role.to_string(), theme::color_text(color));
                }
            }
            _ => {
                let names = theme::names();
                let index = names
                    .iter()
                    .position(|&name| name == settings.theme)
                    .unwrap_or(0);
                settings.set_theme(names[wrap(index, step, names.len())]);
            }
        }
    }

    /// Resets this row to its default (color = remove the override, back to the theme's color; the width =
    /// auto; the day page's list = half)
    fn reset(self, settings: &mut Settings) {
        let mut defaults = Settings::default();
        if let Self::Color(role) = self {
            settings.colors.remove(role);
            return;
        }
        if self == Self::ListWidth {
            settings.calendar_list.width = defaults.calendar_list.width;
            return;
        }
        if self == Self::ListPercent {
            settings.day_page.list_percent = defaults.day_page.list_percent;
            return;
        }
        if self == Self::FirstDayOfWeek {
            settings.calendar.first_day_of_week = defaults.calendar.first_day_of_week;
            return;
        }
        // Switch: use the same switch's value from the defaults; the only non-switch left is theme
        if let Some(default) = self.switch(&mut defaults).copied() {
            if let Some(switch) = self.switch(settings) {
                *switch = default;
            }
            return;
        }
        settings.set_theme(&defaults.theme);
    }
}

/// Steps from the `index`-th one backward (`step` = −1) / forward (+1), wrapping around;
/// returns which of the `len` items it lands on
fn wrap(index: usize, step: isize, len: usize) -> usize {
    index
        .cast_signed()
        .saturating_add(step)
        .rem_euclid(len.cast_signed())
        .cast_unsigned()
}

impl App {
    /// Whether `place` is on screen now: the current view; the calendar list when it takes up the left
    /// side or is called up over it (`s`); the day popup while it is open
    pub fn on_screen(&self, place: Place) -> bool {
        match place {
            Place::View(view) => self.view == view,
            Place::CalendarList => self.side_shown() || ui::side_overlay(self).is_some(),
            Place::SideRoom => ui::side_fits(self.screen),
            // The day page lists the day's items the way the popup does, wherever the keyboard is
            Place::DayPopup => self.focus == Focus::Day || self.view == View::Day,
        }
    }

    /// `,`: opens the settings page with the first row chosen
    pub(super) fn open_settings(&mut self) {
        self.mode = Mode::Settings {
            page: SettingsPage::default(),
            opened: self.settings.clone(),
            picker: None,
        };
    }

    /// Replaces the settings page's state (which row is chosen,
    /// whether it is asking); ignored if the settings page is not open
    fn set_settings_page(&mut self, new: SettingsPage) {
        if let Mode::Settings { page, .. } = &mut self.mode {
            *page = new;
        }
    }

    /// Keys while the settings page is open: see this module's top comment; other keys are ignored
    pub(super) fn handle_settings_key(&mut self, key: KeyEvent) {
        let Some(page) = self.settings_page() else {
            return;
        };
        // The color picker is open over it: the keys are the picker's
        if self.picker().is_some() {
            self.handle_picker_key(key);
            return;
        }
        // Asking whether to reset everything: `y` resets, any other key just cancels
        if page.confirm_reset {
            if key.code == KeyCode::Char('y') {
                self.settings = Settings::default();
                self.apply_theme();
                // Like a fresh start: the intro plays again on the next start (fine if the marker is gone
                // already or cannot be deleted)
                if let Some(marker) = &self.splash_marker {
                    let _ = std::fs::remove_file(marker);
                }
            }
            self.set_settings_page(SettingsPage {
                confirm_reset: false,
                ..page
            });
            return;
        }
        let rows = rows();
        let row = rows[page.row.min(rows.len() - 1)];
        match key.code {
            // Save to the config file before quitting too
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.close_settings();
                self.should_quit = true;
            }
            KeyCode::Char('j') | KeyCode::Down => self.choose_setting(1),
            KeyCode::Char('k') | KeyCode::Up => self.choose_setting(-1),
            KeyCode::Char('h') | KeyCode::Left => self.change_setting(row, -1),
            KeyCode::Char('l' | ' ') | KeyCode::Right | KeyCode::Enter => {
                self.change_setting(row, 1);
            }
            KeyCode::Char('e') => {
                if let Row::Color(role) = row {
                    self.open_picker(role);
                }
            }
            KeyCode::Char('r') => {
                row.reset(&mut self.settings);
                self.apply_theme();
            }
            KeyCode::Char('R') => {
                self.set_settings_page(SettingsPage {
                    confirm_reset: true,
                    ..page
                });
            }
            KeyCode::Char('q' | ',') | KeyCode::Esc => self.close_settings(),
            _ => {}
        }
    }

    /// Changes `row`'s value (`step`: see `Row::change`); when
    /// the theme changes, the screen colors change right away
    fn change_setting(&mut self, row: Row, step: isize) {
        // Auto width: `h` / `l` go from the width the calendar list has now, e.g. 26 → 25 / 27
        if row == Row::ListWidth && self.settings.calendar_list.width.is_none() {
            self.settings.calendar_list.width = Some(ui::side_width(self));
        }
        row.change(&mut self.settings, step);
        self.apply_theme();
        self.leave_hidden_side();
    }

    /// Mouse while the settings page is open: the wheel chooses the row above / below; clicking a row =
    /// choose it, clicking the chosen row again = change its value; clicking outside the box closes it.
    /// While asking whether to reset everything, the confirm box's buttons instead
    pub(super) fn handle_settings_mouse(&mut self, mouse: MouseEvent) {
        let Some(page) = self.settings_page() else {
            return;
        };
        if self.picker().is_some() {
            self.handle_picker_mouse(mouse);
            return;
        }
        // Asking whether to reset everything: the confirm box's buttons
        if page.confirm_reset {
            self.handle_confirm_mouse(mouse);
            return;
        }
        match mouse.kind {
            MouseEventKind::ScrollDown => self.choose_setting(1),
            MouseEventKind::ScrollUp => self.choose_setting(-1),
            MouseEventKind::Down(MouseButton::Left) => {
                let position = Position::new(mouse.column, mouse.row);
                if !ui::settings_area(self).contains(position) {
                    self.close_settings();
                    return;
                }
                match ui::settings_row_at(self, mouse.column, mouse.row) {
                    Some(row) if row == page.row => self.change_setting(rows()[row], 1),
                    Some(row) => self.set_settings_page(SettingsPage { row, ..page }),
                    None => {}
                }
            }
            _ => {}
        }
    }

    /// Chooses the next row (`step` = 1) / previous row (-1); stops at either end
    fn choose_setting(&mut self, step: isize) {
        if let Mode::Settings { page, .. } = &mut self.mode {
            page.row = page.row.saturating_add_signed(step).min(rows().len() - 1);
        }
    }

    /// Closes the settings page and saves the settings changed since it opened to the config file (only
    /// those lines; nothing changed means no write); if it cannot save, says so in the bottom row
    pub(super) fn close_settings(&mut self) {
        let before = match std::mem::take(&mut self.mode) {
            Mode::Settings { opened, .. } => opened,
            // The settings page is not open: do nothing (put it back)
            other => {
                self.mode = other;
                return;
            }
        };
        if let Some(path) = &self.config_path
            && let Err(error) = config::save(path, &before, &self.settings)
        {
            self.notice = Some(Notice::SettingsFailed(error.kind()));
        }
    }
}

#[cfg(test)]
mod tests;
