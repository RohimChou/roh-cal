//! Config file: read at startup (location: `paths::config_file`);
//! the settings page (`,`) saves its changes back when it closes
//!
//! Write only what you want to change; anything left out uses the default. A
//! misspelled name or a wrong type is an error (startup prints which line is wrong and
//! does not enter the TUI; a mistake in `[colors]` says which role and which value).
//! Saving changes only the lines that changed; other lines and comments stay word for word (a
//! hand-written config file is not overwritten). See `testdata/config.toml` for an example

use crate::files;
use crate::theme::{self, Theme};
use color_eyre::{
    Result,
    eyre::{WrapErr, bail},
};
use jiff::civil::Weekday;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::Path;
use toml_edit::{DocumentMut, Item, Table, TableLike};

/// The settings that can change at runtime = the config file's content, with the same structure: `theme`,
/// `cross_out_done`, `tab_bar` and `weekly_intro` = the top-level `theme = "..."`, `cross_out_done = ...`,
/// `tab_bar = ...` and `weekly_intro = ...`,
/// `calendar` = `[calendar]`, `month` = `[month]`,
/// `calendar_list` = `[calendar_list]`, `day_popup` = `[day_popup]`, `day_page` = `[day_page]`, `colors` =
/// `[colors]`
///
/// The names in the config file are the field names (e.g. `grid_lines = false` under `[month]`). serde's
/// `default`: fields left out use the `Default` value; `deny_unknown_fields`: unknown names are
/// errors, so a typo is not silently ignored. `Serialize`: turns it back into TOML when saving.
/// Has a `String` (allocates memory), so it is not `Copy`; a copy needs an explicit `.clone()`
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    /// Which built-in theme to use (a name in `theme::BUILTIN`), e.g. `nord-bright`
    pub theme: String,
    /// Done tasks' titles are struck through in every view (see `ui::title_span`); when off, only their
    /// gray color tells them apart (and their `✓` in the day popup and on the tasks page)
    pub cross_out_done: bool,
    /// The tab bar on the top row (the views `1` `2` `3` `4` `5` switch to, see `ui::tabs`); when off, the views
    /// take that row too
    pub tab_bar: bool,
    /// The intro plays on the first start of each week (see `main::intro_due`); when off, only the very first
    /// time (and with `--sample`, and from the help page with `i`)
    pub weekly_intro: bool,
    /// `[calendar]`: switches for the calendars of layouts 1 and 2
    pub calendar: CalendarSettings,
    /// `[month]`: switches for the big month calendar (layout 2)
    pub month: MonthSettings,
    /// `[calendar_list]`: the calendar list on the far left (the side menu)
    pub calendar_list: CalendarListSettings,
    /// `[day_popup]`: the popup with one day's items (layouts 1 and 2)
    pub day_popup: DayPopupSettings,
    /// `[day_page]`: the day page (`5`), the day's items next to the notes
    pub day_page: DayPageSettings,
    /// `[colors]`: overrides some of the theme's roles (role → color,
    /// e.g. `today = "#a6e3a1"`); roles left out follow the theme.
    /// The settings page writes only the ones that differ from the theme (resetting one removes its line)
    pub colors: BTreeMap<String, String>,
}

impl Settings {
    /// Switches to the theme named `name`. Colors overridden in `[colors]` are first written as the actual
    /// color under the current theme (e.g. palette name `surface0` → `#313244`,
    /// terminal's `cyan` → `Cyan`): the new theme may not have that palette name, or
    /// its color of that name may differ, so after the switch the color stays the same
    pub fn set_theme(&mut self, name: &str) {
        if let Ok(current) = Theme::build(&self.theme, &self.colors) {
            for (role, color) in &mut self.colors {
                if let Some(resolved) = current.color(role) {
                    *color = theme::color_text(resolved);
                }
            }
        }
        self.theme = name.to_string();
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: theme::DEFAULT.to_string(),
            cross_out_done: true,
            tab_bar: true,
            weekly_intro: true,
            calendar: CalendarSettings::default(),
            month: MonthSettings::default(),
            calendar_list: CalendarListSettings::default(),
            day_popup: DayPopupSettings::default(),
            day_page: DayPageSettings::default(),
            colors: BTreeMap::new(),
        }
    }
}

/// Switches for the calendars of layouts 1 and 2 (the config file's `[calendar]`); defaults are in
/// `Default`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct CalendarSettings {
    /// Week-number column: the selected week shows its week number, other
    /// weeks show how many weeks they are from it (like vim's relativenumber)
    pub relative_weeks: bool,
    /// The day each week starts on in the calendars of layouts 1 and 2 (their first column), also for the
    /// week numbers
    pub first_day_of_week: FirstDayOfWeek,
    /// Layout 1's calendar: a dot right of each date for each of that day's items; when off, that cell is
    /// blank (the calendar keeps its width)
    pub dots: bool,
}

impl Default for CalendarSettings {
    fn default() -> Self {
        Self {
            relative_weeks: false,
            first_day_of_week: FirstDayOfWeek::Sunday,
            dots: true,
        }
    }
}

/// The day a week starts on (the config file's `[calendar] first_day_of_week`): only `"sunday"` or
/// `"monday"`; any other value is an error, like a wrong type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FirstDayOfWeek {
    Sunday,
    Monday,
}

impl FirstDayOfWeek {
    /// That day as a weekday, for the date math (`calendar`)
    pub fn weekday(self) -> Weekday {
        match self {
            Self::Sunday => Weekday::Sunday,
            Self::Monday => Weekday::Monday,
        }
    }

    /// The other one (the settings page switches between the two)
    pub fn other(self) -> Self {
        match self {
            Self::Sunday => Self::Monday,
            Self::Monday => Self::Sunday,
        }
    }

    /// The name in the config file: `sunday` / `monday`
    pub fn name(self) -> &'static str {
        match self {
            Self::Sunday => "sunday",
            Self::Monday => "monday",
        }
    }
}

/// Switches for the big month calendar (the config file's `[month]`); defaults are in `Default`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct MonthSettings {
    /// Draws faint grid lines between cells (turning it off gives content more room; a month's edge is
    /// still drawn)
    pub grid_lines: bool,
    /// Keeps the selected row fixed in the middle of the 6 rows (like vim's `scrolloff=999`);
    /// when off, it scrolls one row at a time, only when the selection moves out of the 6 rows
    pub center_cursor: bool,
    /// A title too long for its cell runs into the empty cells to its right (see `ui::month::render_week`);
    /// when off, every title is cut at its own cell
    pub overflow: bool,
}

impl Default for MonthSettings {
    fn default() -> Self {
        Self {
            grid_lines: true,
            center_cursor: false,
            overflow: true,
        }
    }
}

/// The calendar list (the config file's `[calendar_list]`); defaults: auto width, done tasks shown, the list
/// shown
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct CalendarListSettings {
    /// The list's width in cells (incl. its border), fixed; only `MIN_WIDTH` to `MAX_WIDTH` counts (see
    /// `width()`). Left out (`None`) = auto: it follows the longest calendar name, from `MIN_WIDTH` up to
    /// `AUTO_MAX_WIDTH`, and longer names get cut off. `None` is not written to the file (TOML has no null)
    pub width: Option<u16>,
    /// Hide done tasks (and their subtasks) everywhere; switched at the bottom of the calendar list too
    pub hide_done: bool,
    /// The list is hidden (`s` while the terminal is wide enough); a narrow terminal never shows it at the
    /// far left anyway
    pub hidden: bool,
}

impl CalendarListSettings {
    /// The narrowest the list gets: its header always fits
    pub const MIN_WIDTH: u16 = 22;
    /// The widest a fixed width gets: wider would squeeze the calendar next to it
    pub const MAX_WIDTH: u16 = 60;
    /// The widest the auto width gets: a long calendar name does not take up the screen
    pub const AUTO_MAX_WIDTH: u16 = 38;

    /// The fixed width kept between `MIN_WIDTH` and `MAX_WIDTH` (the config file may say anything);
    /// `None` = auto
    pub fn width(self) -> Option<u16> {
        self.width
            .map(|width| width.clamp(Self::MIN_WIDTH, Self::MAX_WIDTH))
    }
}

/// The day popup (the config file's `[day_popup]`); defaults are in `Default`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct DayPopupSettings {
    /// Lists the items under their outermost calendar's name, the calendars in the calendar list's order;
    /// when off, one list with each item's outermost calendar at its right end
    pub by_calendar: bool,
}

impl Default for DayPopupSettings {
    fn default() -> Self {
        Self { by_calendar: true }
    }
}

/// The day page (the config file's `[day_page]`); defaults are in `Default`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct DayPageSettings {
    /// How much of the day page's width the day's items take, in percent (the notes take the rest); only
    /// `MIN_LIST_PERCENT` to `MAX_LIST_PERCENT` counts (see `list_percent()`)
    pub list_percent: u16,
}

impl DayPageSettings {
    /// The least the list takes: the notes get at most the other 80%
    pub const MIN_LIST_PERCENT: u16 = 20;
    /// The most the list takes: the notes keep at least 20%
    pub const MAX_LIST_PERCENT: u16 = 80;
    /// Half and half
    pub const DEFAULT_LIST_PERCENT: u16 = 50;

    /// The list's share kept between `MIN_LIST_PERCENT` and `MAX_LIST_PERCENT` (the config file may say
    /// anything)
    pub fn list_percent(self) -> u16 {
        self.list_percent
            .clamp(Self::MIN_LIST_PERCENT, Self::MAX_LIST_PERCENT)
    }
}

impl Default for DayPageSettings {
    fn default() -> Self {
        Self {
            list_percent: Self::DEFAULT_LIST_PERCENT,
        }
    }
}

/// Reads the config file; a missing file means all defaults; an unreadable file or bad content is an error
pub fn load(path: &Path) -> Result<Settings> {
    let text =
        read(path).wrap_err_with(|| format!("cannot read config file: {}", path.display()))?;
    parse(&text).wrap_err_with(|| format!("invalid config file: {}", path.display()))
}

/// Saves the settings page's changes to the config file: only values that changed from `before` (when the
/// settings page opened) to `after` (now) are written; the rest stays as in the
/// file (one-off values like `--theme`, or changes made elsewhere, are not
/// overwritten); nothing to change means no write; a missing folder is created.
/// If the written file would not load (e.g. the file was broken elsewhere, or the
/// theme and `[colors]` don't match), it is not saved and `InvalidData` is returned;
/// the original content stays so the user can fix it and open it next time
pub fn save(path: &Path, before: &Settings, after: &Settings) -> std::io::Result<()> {
    let invalid =
        |error: color_eyre::Report| std::io::Error::new(ErrorKind::InvalidData, error.to_string());
    let text = read(path)?;
    let new_text = updated(&text, before, after).map_err(invalid)?;
    // Only opened the settings page to look and changed nothing: don't touch the file
    if new_text == text {
        return Ok(());
    }
    parse(&new_text).map_err(invalid)?;
    files::write_atomically(path, &new_text)
}

/// Reads the config file's text; a missing file counts as empty (empty = all defaults)
fn read(path: &Path) -> std::io::Result<String> {
    match std::fs::read_to_string(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(String::new()),
        result => result,
    }
}

/// Turns the config file's content into `Settings`: fields left out use defaults; unknown
/// names and wrong value types are errors (the message points to the line that is wrong);
/// a theme that does not exist, or a `[colors]` role that is misspelled or not a color, is also an error
fn parse(text: &str) -> Result<Settings> {
    let settings: Settings = toml::from_str(text)?;
    if let Err(error) = Theme::build(&settings.theme, &settings.colors) {
        bail!(error);
    }
    Ok(settings)
}

/// The config file's new content: values changed from `before` to `after` are written into
/// `text`. If the line exists, its value is replaced; if not, the line is added at the end
/// of the same table (e.g. `[month]`) (comments at the end of the file stay last);
/// a color reset to the theme's removes the whole line; other
/// lines, comments and whitespace stay exactly as they are
fn updated(text: &str, before: &Settings, after: &Settings) -> Result<String> {
    // Format-preserving TOML (toml_edit): change one value, leave everything else as it is
    let mut doc: DocumentMut = text.parse()?;
    // Turn both the before and after settings into TOML, then compare name by name
    let before = toml_edit::ser::to_document(before)?;
    let after = toml_edit::ser::to_document(after)?;
    merge(doc.as_table_mut(), before.as_table(), after.as_table());
    Ok(doc.to_string())
}

/// Writes into `doc` the values in `wanted` (after) that differ from `current` (before);
/// for a table (e.g. `[month]`), it goes one level in and does the same;
/// keys that `current` has but `wanted` doesn't (e.g. a color reset to the theme's) are removed from `doc`
///
/// `dyn TableLike`: accepts both a table like `[month]` and an inline table like `{ a = 1 }`
fn merge(doc: &mut dyn TableLike, current: &dyn TableLike, wanted: &dyn TableLike) {
    for (key, item) in wanted.iter() {
        // Both sides come from the same serializer, so the same printed text means the same
        // value (a whole table with no changes is skipped too, so no empty `[month]` appears)
        if current.get(key).map(ToString::to_string) == Some(item.to_string()) {
            continue;
        }
        if let Some(wanted_table) = item.as_table_like() {
            // Table: if the file doesn't have it yet, create an empty `[key]` first, then compare inside it
            if doc.get(key).and_then(Item::as_table_like).is_none() {
                doc.insert(key, Item::Table(Table::new()));
            }
            // current and wanted come from the same struct; if
            // wanted is a table here, current is a table here too
            if let (Some(doc_table), Some(current_table)) = (
                doc.get_mut(key).and_then(Item::as_table_like_mut),
                current.get(key).and_then(Item::as_table_like),
            ) {
                merge(doc_table, current_table, wanted_table);
            }
            // The file's table is empty now (e.g. every color reset, the width back to auto) → also remove its
            // header line (e.g. `[colors]`)
            if doc
                .get(key)
                .and_then(Item::as_table_like)
                .is_some_and(TableLike::is_empty)
            {
                doc.remove(key);
            }
            continue;
        }
        match (
            doc.get_mut(key).and_then(Item::as_value_mut),
            item.as_value(),
        ) {
            // The file has this line: replace only the value; the end-of-line
            // comment (kept in the old value's decor) moves to the new value
            (Some(old), Some(new)) => {
                let decor = old.decor().clone();
                *old = new.clone();
                *old.decor_mut() = decor;
            }
            // No such line: add it at the end of the same table, before the comments at the end of the file
            _ => {
                doc.insert(key, item.clone());
            }
        }
    }
    // The file has it but the settings to save don't (e.g. `r` resets a color to
    // the theme's) → remove the whole line (the comment above that line goes too)
    let stale: Vec<String> = current
        .iter()
        .map(|(key, _)| key.to_string())
        .filter(|key| wanted.get(key).is_none())
        .collect();
    for key in stale {
        doc.remove(&key);
    }
}

#[cfg(test)]
mod tests;
