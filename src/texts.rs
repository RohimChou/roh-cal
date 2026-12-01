//! On-screen text: one set in English, one in Traditional Chinese; switching language = switching `Texts`

use crate::app::{Focus, Notice, Place, Row, Toast, View};
use crate::edit::{Part, Problem};
use crate::tasks::{Item, WarningKind};
use jiff::civil::{Date, Weekday};

/// Supported languages
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    /// English
    En,
    /// Traditional Chinese (Taiwan)
    ZhTw,
}

impl Lang {
    /// Work out the language from a language code, ignoring case, with `_` or `-`; `None` if unsupported
    ///
    /// E.g. `en`, `en-US` → English; `zh-TW`, `zh_TW`, `zh-Hant`, `zh-Hant-TW`, `zh-HK` → Traditional Chinese
    pub fn from_code(code: &str) -> Option<Self> {
        let code = code.to_lowercase().replace('_', "-");
        if code == "en" || code.starts_with("en-") {
            Some(Self::En)
        } else if ["zh-tw", "zh-hant", "zh-hk", "zh-mo"]
            .iter()
            .any(|prefix| code.starts_with(prefix))
        {
            Some(Self::ZhTw)
        } else {
            None
        }
    }

    /// The system language; English if it cannot be read or is not supported
    pub fn from_system() -> Self {
        sys_locale::get_locale()
            .and_then(|code| Self::from_code(&code))
            .unwrap_or(Self::En)
    }

    /// The text set for this language
    pub fn texts(self) -> &'static Texts {
        match self {
            Self::En => &EN,
            Self::ZhTw => &ZH_TW,
        }
    }
}

/// All the text for one language
#[derive(Debug)]
pub struct Texts {
    /// Which language this set is in (needed to write years / months)
    lang: Lang,
    /// The key hints on the bottom row (`s` = side menu: hides / shows it when wide enough, otherwise opens it
    /// over the left side)
    pub hints: &'static str,
    /// The tab bar at the top: the names of the views `1` `2` `3` `4` `5` switch to, in that order
    pub tabs: [&'static str; 5],
    /// Calendar header: the week number column (4 cells wide)
    pub header_week: &'static str,
    /// Monday to Sunday (`[0]` is Monday), each exactly 2 cells wide: the calendar header's names (it starts
    /// from the first day of the week, see `weekday`), and the weekday in Chinese dates
    pub weekdays: [&'static str; 7],
    /// The agenda's header
    pub header_items: &'static str,
    /// The side menu (calendar list) header
    pub header_side: &'static str,
    /// The first switch above the calendars in the side menu: uncheck every calendar
    pub hide_all: &'static str,
    /// The second switch above the calendars in the side menu: hide done tasks (`[calendar_list] hide_done`)
    pub hide_done: &'static str,
    /// The rule above the archived calendars at the bottom of the side menu
    pub archived: &'static str,
    /// The switch on the day popup's bottom border: list the items under their calendar
    /// (`[day_popup] by_calendar`)
    pub by_calendar: &'static str,
    /// The day popup's only line when the day has no items
    pub day_empty: &'static str,
    /// The tasks page header
    pub header_tasks: &'static str,
    /// The key hints on the tasks page's bottom row
    pub hints_tasks: &'static str,
    /// The key hints on the bottom row while layout 2's day popup is open
    pub hints_day: &'static str,
    /// The key hints on the bottom row while the day page's list has the keyboard (the popup's, but nothing
    /// to close)
    pub hints_day_page: &'static str,
    /// The title on the day page's notes box
    pub notes_title: &'static str,
    /// On the notes box's bottom border while something typed waits to be saved
    pub notes_unsaved: &'static str,
    /// On the notes box's bottom border once the notes are in their file
    pub notes_saved: &'static str,
    /// Gray in the empty notes box: what it is for
    pub notes_placeholder: &'static str,
    /// The key hints on the bottom row while the notes have the keyboard
    pub hints_notes: &'static str,
    /// The key hints on the bottom row while the keyboard is in the side menu (calendar list)
    pub hints_side: &'static str,
    /// The keys on the bottom border of the editor's `#` list
    pub hash_list_keys: &'static str,
    /// The editor's words: the fields of what the line reads as, and the hint row (what can be typed)
    pub editor_words: EditorWords,
    /// The title on the editor's top border when adding a calendar
    pub add_calendar_title: &'static str,
    /// The calendar a new item goes into when the task file has no calendar yet (`# 預設`)
    pub default_calendar: &'static str,
    /// The title on the editor's top border when renaming a calendar
    pub rename_calendar_title: &'static str,
    /// The top level in the `#` list when picking where a calendar goes (outside every calendar)
    pub top_level: &'static str,
    /// Side menu: items at the top of the file, before any heading
    pub ungrouped: &'static str,
    /// The help page (`?`): the short version lists the keys that work where the keyboard is, the full
    /// version (`Tab`) every key, including the editor, rescheduling and the mouse
    pub help: HelpPage,
    /// The `設定` in `roh-cal ∙ 設定` on the settings page's top border
    pub settings_title: &'static str,
    /// The key hints on the settings page's bottom border
    pub settings_hint: &'static str,
    /// The key hints on the detail box's bottom border
    pub detail_hint: &'static str,
    /// The detail box's line for an item with no fields and no body
    pub detail_empty: &'static str,
    /// The color picker's top border, before the role's name (`自訂顏色 ∙ today`)
    pub picker_title: &'static str,
    /// The color picker's key hints on its bottom border
    pub picker_hint: &'static str,
    /// The color picker's last line: a color code can be typed too
    pub picker_typing: &'static str,
    /// The confirm box's no button: `(N) 取消`
    pub confirm_no: &'static str,
    /// The line under the logo in the intro played at start (`ui::splash`)
    pub splash_tagline: &'static str,
    /// The hint in the intro's bottom-left corner
    pub splash_skip: &'static str,
}

/// What a confirm box says (`ui::confirm`), e.g. 「刪除？」 / `Write the design doc` / 「和底下 2 件子任務」
/// / `[Y] 刪除`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Confirm {
    /// The question on the top border
    pub question: &'static str,
    /// What it is about (an item's title, a calendar's name)
    pub subject: String,
    /// A gray line under the subject (what goes with it); `None` = no such line
    pub detail: Option<String>,
    /// The yes button's word (after `[Y]`)
    pub yes: &'static str,
}

/// The editor's words: the labels of the fields under the typed line (what it reads as), and the hint row
/// (what can be typed: each written as typed, then the same label)
#[derive(Debug, Clone, Copy)]
pub struct EditorWords {
    /// In front of the hint row, with what comes after it: `Syntax: ` / 「語法：」
    pub syntax: &'static str,
    /// An item's title
    pub title: &'static str,
    /// An item's date (`@2026-10-19`)
    pub date: &'static str,
    /// Its time (`@10:00`)
    pub time: &'static str,
    /// Its priority (`! !! !!!`)
    pub priority: &'static str,
    /// The priorities: high, medium, low
    pub levels: [&'static str; 3],
    /// The calendar an item is in (`#name` picks another)
    pub calendar: &'static str,
    /// The item a subtask goes under
    pub under: &'static str,
    /// A calendar's name
    pub name: &'static str,
    /// The name field while nothing is typed yet
    pub name_placeholder: &'static str,
    /// A calendar's kind: shown only for a holiday calendar
    pub kind: &'static str,
    /// A holiday calendar (`type:holiday`)
    pub holiday: &'static str,
    /// The day a calendar was archived (`archived:<date>`): shown only for an archived one
    pub archived: &'static str,
    /// A calendar's short name (`short:<name>`): shown only for a calendar that has one
    pub short: &'static str,
    /// What to type to give a calendar a short name: `short:name`
    pub short_key: &'static str,
    /// The calendar a calendar is inside (`#name` picks another)
    pub inside: &'static str,
    /// What to type before part of a calendar's name: `#name`
    pub name_key: &'static str,
    /// The last row under an item's line, which adds a field: its label and what it says
    pub add: [&'static str; 2],
}

/// The help page: the short version (what `?` opens: the sections of `short` that work where the keyboard
/// is), the full version (`Tab`: every key, in the two columns `left` and `right`) and the text on the borders
#[derive(Debug, Clone, Copy)]
pub struct HelpPage {
    /// The short version's `按鍵` in `roh-cal ∙ 按鍵 ∙ 月曆` on the top border (followed by where the
    /// keyboard is, `Texts::help_place`)
    pub short_title: &'static str,
    /// The short version's key hints on the bottom border
    pub short_hint: &'static str,
    /// The full version's top border, after `roh-cal ∙ `; it also says what the grayed-out sections mean
    pub full_title: &'static str,
    /// The full version's key hints on the bottom border
    pub full_hint: &'static str,
    /// The last key hint on the bottom border of both versions: `i` (or a click on it) replays the intro
    pub intro_hint: &'static str,
    /// Name of the block at the top of both versions that says where the task file and config file are
    pub files: &'static str,
    /// The label in front of the task file's path
    pub task_file: &'static str,
    /// The label in front of the config file's path
    pub config_file: &'static str,
    /// After the path of a file that is not there yet (the default task file before the first add, the
    /// config file before the settings page saves)
    pub not_created: &'static str,
    /// The short version's sections, each with the few keys used most where it works; the ones for one
    /// place go on the left, the ones that work anywhere on the right
    pub short: &'static [HelpSection],
    /// The full version's sections in the left column
    pub left: &'static [HelpSection],
    /// The full version's sections in the right column
    pub right: &'static [HelpSection],
}

/// One help page section: its name + what each key does, and where it works
#[derive(Debug, Clone, Copy)]
pub struct HelpSection {
    /// The section name, e.g. `Calendar` / `月曆`
    pub title: &'static str,
    /// (key, what it does), e.g. `("t", "today")`; the key column is the same in every language
    /// (pinned by a test)
    pub keys: &'static [(&'static str, &'static str)],
    /// Where the keyboard has to be for these keys to work; empty = anywhere (pinned to be the same in
    /// every language by a test)
    pub places: &'static [Focus],
}

impl HelpSection {
    /// Whether these keys work with the keyboard in `focus`
    pub fn works_in(&self, focus: Focus) -> bool {
        self.places.is_empty() || self.places.contains(&focus)
    }
}

/// English text
const EN: Texts = Texts {
    lang: Lang::En,
    hints: " hjkl[] move  Tab pane  t today  s calendars  ? help  , settings  q quit",
    tabs: ["calendar", "month", "tasks", "week", "day"],
    header_week: " Wk ",
    weekdays: ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"],
    header_items: " Agenda",
    header_side: " Calendars",
    hide_all: "Hide all",
    hide_done: "Hide done",
    archived: "Archived",
    by_calendar: "By calendar",
    day_empty: "No items",
    header_tasks: " Tasks",
    hints_tasks: " jk move  hl fold  Space check  e edit  a add  o editor  s calendars  ? help  , settings  q quit",
    hints_day: " jk move  hl day  Space check  e edit  v details  a add  r reschedule  d delete  c group  Esc close",
    hints_day_page: " jk move  hl day  Tab notes  Space check  e edit  v details  a add  r reschedule  d delete  c group",
    notes_title: " Notes ",
    notes_unsaved: " not saved yet ",
    notes_saved: " saved ",
    notes_placeholder: "Type anything: saved to notes.md a second after you stop",
    hints_notes: " Esc back  Tab pane  Ctrl+U undo  Ctrl+R redo",
    hints_side: " jk move  Space show / hide  Enter only this  a/A add calendar  e rename  d delete  Esc back",
    hash_list_keys: " Enter pick  Esc close ",
    editor_words: EditorWords {
        syntax: "Syntax: ",
        title: "Title",
        date: "Date",
        time: "Time",
        priority: "Priority",
        levels: ["high", "medium", "low"],
        calendar: "Calendar",
        under: "Under",
        name: "Name",
        name_placeholder: "(type its name)",
        kind: "Kind",
        holiday: "holiday calendar",
        archived: "Archived",
        short: "Short name",
        short_key: "short:name",
        inside: "Inside",
        name_key: "#name",
        add: ["+", "add a field"],
    },
    add_calendar_title: " New calendar ",
    default_calendar: "Default",
    rename_calendar_title: " Rename calendar ",
    top_level: "Top level",
    ungrouped: "Ungrouped",
    help: HelpPage {
        short_title: "keys",
        short_hint: "?/Tab all keys  q/Esc close",
        full_title: "all keys, gray: not here",
        full_hint: "Tab keys for here  ?/q/Esc close",
        intro_hint: "i intro",
        files: "Files",
        task_file: "Tasks",
        config_file: "Config",
        not_created: " (not created yet)",
        short: &[
            HelpSection {
                title: "Calendar",
                keys: &[
                    ("hjkl", "move"),
                    ("[ / ]", "previous / next month"),
                    ("t", "today"),
                    ("Enter", "the day's items"),
                    ("a", "add on that day"),
                ],
                places: &[Focus::Calendar],
            },
            HelpSection {
                title: "Items",
                keys: &[
                    ("j / k", "choose"),
                    ("Space", "check off"),
                    ("/", "in progress"),
                    ("e", "edit"),
                    ("v", "details"),
                    ("a / A", "add / add a subtask"),
                    ("r", "reschedule"),
                    ("K / J", "order: up / down"),
                    ("d", "delete"),
                    ("u", "undo"),
                ],
                places: &[Focus::Agenda, Focus::Day, Focus::Cell],
            },
            HelpSection {
                title: "Day popup",
                keys: &[
                    ("h / l", "previous / next day"),
                    ("t", "today"),
                    ("c", "by calendar on / off"),
                ],
                places: &[Focus::Day],
            },
            HelpSection {
                title: "Tasks page",
                keys: &[
                    ("j / k", "choose"),
                    ("gg / G", "first / last"),
                    ("l / h", "expand / collapse"),
                    ("Space", "check off"),
                    ("/", "in progress"),
                    ("e", "edit"),
                    ("v", "details"),
                    ("a / A", "add / add a subtask"),
                    ("r", "reschedule"),
                    ("d", "delete"),
                    ("u", "undo"),
                    ("o", "open in editor"),
                ],
                places: &[Focus::Tasks],
            },
            HelpSection {
                title: "Calendar list",
                keys: &[
                    ("j / k", "choose"),
                    ("gg / G", "first / last"),
                    ("[ / ]", "previous / next top level"),
                    ("Space", "show / hide"),
                    ("Enter", "only this / back"),
                    ("a / A", "add / add inside"),
                    ("e", "rename"),
                    ("d", "delete"),
                    ("L / H", "one level in / out"),
                    ("z", "archive / bring back"),
                ],
                places: &[Focus::Side],
            },
            HelpSection {
                title: "Views",
                keys: &[
                    ("1", "calendar + agenda"),
                    ("2", "month grid"),
                    ("3", "tasks page"),
                    ("4", "week"),
                    ("5", "day + notes"),
                    ("s", "calendar list"),
                    (".", "hide done"),
                    ("Tab", "next pane"),
                ],
                places: &[],
            },
            HelpSection {
                title: "System",
                keys: &[("?", "help"), (",", "settings"), ("q", "quit")],
                places: &[],
            },
        ],
        left: &[
            HelpSection {
                title: "Calendar",
                keys: &[
                    ("hjkl / arrows", "a day / a week"),
                    ("[ / ]", "previous / next month"),
                    ("t", "today"),
                    ("Enter", "go into the day's items"),
                    ("a", "add on that day"),
                ],
                places: &[Focus::Calendar],
            },
            HelpSection {
                title: "Views",
                keys: &[
                    ("1", "calendar + agenda"),
                    ("2", "month grid"),
                    ("3", "tasks page"),
                    ("4", "week"),
                    ("5", "day + notes"),
                    ("Tab / Shift+Tab", "next / previous pane"),
                    ("s", "hide / show calendars"),
                    (".", "hide / show done tasks"),
                    ("Esc", "back to the calendar"),
                ],
                places: &[],
            },
            HelpSection {
                title: "Notes (day page)",
                keys: &[
                    ("type", "saved a second after"),
                    ("Esc", "back to the day's items"),
                    ("Ctrl+U / Ctrl+R", "undo / redo"),
                ],
                places: &[Focus::Notes],
            },
            HelpSection {
                title: "Tasks page",
                keys: &[
                    ("gg / G", "first / last item"),
                    ("l / h", "expand / collapse"),
                    ("Shift+Right", "expand the whole subtree"),
                    ("Shift+Left", "collapse the whole subtree"),
                    ("= / -", "expand / collapse all"),
                    ("L / H", "indent / outdent"),
                    ("J / K", "move down / up"),
                    ("[ / ]", "previous / next calendar"),
                    ("o", "open in editor"),
                ],
                places: &[Focus::Tasks],
            },
            HelpSection {
                title: "Mouse",
                keys: &[
                    ("wheel", "a week / an item"),
                    ("click", "select"),
                    ("double-click", "open a day / check"),
                    ("drag", "copy text / list width"),
                    ("right-click ▸", "whole subtree"),
                    ("right-click", "calendar: only it / back"),
                    ("right-click", "item: details"),
                    ("click outside", "close the box"),
                ],
                places: &[],
            },
            HelpSection {
                title: "System",
                keys: &[("?", "help"), (",", "settings"), ("q / Ctrl+C", "quit")],
                places: &[],
            },
        ],
        right: &[
            HelpSection {
                title: "Agenda, day popup, tasks page",
                keys: &[
                    ("j / k", "next / previous item"),
                    ("Space / x", "check / uncheck"),
                    ("/", "in progress / back to open"),
                    ("e / Enter", "edit the line"),
                    ("v", "fields, notes (o: editor)"),
                    ("a / A", "add / add a subtask"),
                    ("r", "reschedule"),
                    ("K / J", "day's order: up / down"),
                    ("d", "delete with subtasks"),
                    ("u", "undo"),
                ],
                places: &[Focus::Agenda, Focus::Day, Focus::Cell, Focus::Tasks],
            },
            HelpSection {
                title: "Day popup",
                keys: &[
                    ("h / l", "previous / next day"),
                    ("t", "today"),
                    ("c", "by calendar on / off"),
                ],
                places: &[Focus::Day],
            },
            HelpSection {
                title: "Editor",
                keys: &[
                    ("Enter", "save"),
                    ("Esc", "cancel"),
                    ("Tab", "next field"),
                    ("Ctrl+U", "clear"),
                    ("#", "pick a calendar"),
                ],
                places: &[],
            },
            HelpSection {
                title: "Reschedule",
                keys: &[
                    ("hjkl [ ] t", "pick the new day"),
                    ("Enter", "move it there"),
                    ("Esc", "cancel"),
                ],
                places: &[Focus::Agenda, Focus::Day, Focus::Cell, Focus::Tasks],
            },
            HelpSection {
                title: "Calendar list",
                keys: &[
                    ("j / k", "choose"),
                    ("gg / G", "first / last one"),
                    ("[ / ]", "previous / next top level"),
                    ("Space", "check / uncheck"),
                    ("Enter", "only this one / put back"),
                    ("a / A", "add / add inside"),
                    ("e", "rename it"),
                    ("d", "delete it, items too"),
                    ("L / H", "one level in / out"),
                    ("z", "archive / bring it back"),
                ],
                places: &[Focus::Side],
            },
            HelpSection {
                title: "Settings",
                keys: &[
                    ("j / k", "choose a row"),
                    ("h / l", "change it"),
                    ("e", "custom color"),
                    ("r / R", "reset it / all"),
                ],
                places: &[],
            },
        ],
    },
    settings_title: "settings",
    settings_hint: "jk pick  hl change  r/R reset  Esc close",
    detail_hint: "jk scroll  e edit  o editor  Esc close",
    detail_empty: "No notes (o opens the editor to write some)",
    picker_title: "Custom color",
    picker_hint: "jk pick  hl HL change  Enter keep  Esc undo",
    picker_typing: "Or type a color code: a6e3a1",
    confirm_no: "Cancel",
    splash_tagline: "a simple, keyboard-driven calendar for plain-text tasks",
    splash_skip: "Press any key to skip",
};

/// Traditional Chinese text
const ZH_TW: Texts = Texts {
    lang: Lang::ZhTw,
    hints: " hjkl[] 移動  Tab 切換  t 今天  s 日曆  ? 說明  , 設定  q 離開",
    tabs: ["月曆", "大月曆", "任務", "週", "當天"],
    header_week: " 週 ",
    weekdays: ["一", "二", "三", "四", "五", "六", "日"],
    header_items: " 重要事項",
    header_side: " 日曆",
    hide_all: "隱藏全部",
    hide_done: "隱藏做完的",
    archived: "已封存",
    by_calendar: "照日曆分組",
    day_empty: "沒有事",
    header_tasks: " 任務",
    hints_tasks: " jk 移動  hl 收合  Space 打勾  e 編輯  a 新增  o 編輯器  s 日曆  ? 說明  , 設定  q 離開",
    hints_day: " jk 移動  hl 換天  Space 打勾  e 編輯  v 內容  a 新增  r 改期  d 刪除  c 分組  Esc 關閉",
    hints_day_page: " jk 移動  hl 換天  Tab 筆記  Space 打勾  e 編輯  v 內容  a 新增  r 改期  d 刪除  c 分組",
    notes_title: " 筆記 ",
    notes_unsaved: " 還沒存 ",
    notes_saved: " 已存 ",
    notes_placeholder: "隨便寫：停手 1 秒就自動存進 notes.md",
    hints_notes: " Esc 回去  Tab 換框  Ctrl+U 復原  Ctrl+R 重做",
    hints_side: " jk 移動  Space 勾選  Enter 只看這個  a/A 新增日曆  e 改名  d 刪除  Esc 回去",
    hash_list_keys: " Enter 選定  Esc 收起 ",
    editor_words: EditorWords {
        syntax: "語法：",
        title: "標題",
        date: "日期",
        time: "時間",
        priority: "優先度",
        levels: ["高", "中", "低"],
        calendar: "日曆",
        under: "上層事項",
        name: "名字",
        name_placeholder: "（打日曆的名字）",
        kind: "類型",
        holiday: "假日日曆",
        archived: "封存",
        short: "短名",
        short_key: "short:名字",
        inside: "上層日曆",
        name_key: "#名字",
        add: ["+", "新增欄位"],
    },
    add_calendar_title: " 新增日曆 ",
    default_calendar: "預設",
    rename_calendar_title: " 日曆改名 ",
    top_level: "最外層",
    ungrouped: "未分組",
    help: HelpPage {
        short_title: "按鍵",
        short_hint: "?/Tab 全部按鍵  q/Esc 關閉",
        full_title: "全部按鍵，灰的這裡用不到",
        full_hint: "Tab 這裡的按鍵  ?/q/Esc 關閉",
        intro_hint: "i 開場動畫",
        files: "檔案",
        task_file: "任務檔",
        config_file: "設定檔",
        not_created: "（還沒建立）",
        short: &[
            HelpSection {
                title: "月曆",
                keys: &[
                    ("hjkl", "移動"),
                    ("[ / ]", "上個月 / 下個月"),
                    ("t", "今天"),
                    ("Enter", "那天的事"),
                    ("a", "在那天新增"),
                ],
                places: &[Focus::Calendar],
            },
            HelpSection {
                title: "事項",
                keys: &[
                    ("j / k", "選"),
                    ("Space", "打勾"),
                    ("/", "進行中"),
                    ("e", "編輯"),
                    ("v", "內容"),
                    ("a / A", "新增 / 新增子任務"),
                    ("r", "改期"),
                    ("K / J", "順序：往前 / 往後"),
                    ("d", "刪除"),
                    ("u", "復原"),
                ],
                places: &[Focus::Agenda, Focus::Day, Focus::Cell],
            },
            HelpSection {
                title: "那天的事",
                keys: &[
                    ("h / l", "前一天 / 後一天"),
                    ("t", "今天"),
                    ("c", "照日曆分組 開 / 關"),
                ],
                places: &[Focus::Day],
            },
            HelpSection {
                title: "任務頁",
                keys: &[
                    ("j / k", "選"),
                    ("gg / G", "第一件 / 最後一件"),
                    ("l / h", "展開 / 收起"),
                    ("Space", "打勾"),
                    ("/", "進行中"),
                    ("e", "編輯"),
                    ("v", "內容"),
                    ("a / A", "新增 / 新增子任務"),
                    ("r", "改期"),
                    ("d", "刪除"),
                    ("u", "復原"),
                    ("o", "編輯器"),
                ],
                places: &[Focus::Tasks],
            },
            HelpSection {
                title: "日曆清單",
                keys: &[
                    ("j / k", "選"),
                    ("gg / G", "第一個 / 最後一個"),
                    ("[ / ]", "上 / 下一個最外層"),
                    ("Space", "勾選"),
                    ("Enter", "只看這個 / 還原"),
                    ("a / A", "新增 / 新增子日曆"),
                    ("e", "改名"),
                    ("d", "刪除"),
                    ("L / H", "往內 / 往外一層"),
                    ("z", "封存 / 取消封存"),
                ],
                places: &[Focus::Side],
            },
            HelpSection {
                title: "畫面",
                keys: &[
                    ("1", "月曆 + 事項"),
                    ("2", "大月曆"),
                    ("3", "任務頁"),
                    ("4", "週"),
                    ("5", "當天 + 筆記"),
                    ("s", "日曆清單"),
                    (".", "隱藏做完的"),
                    ("Tab", "換框"),
                ],
                places: &[],
            },
            HelpSection {
                title: "系統",
                keys: &[("?", "說明"), (",", "設定"), ("q", "離開")],
                places: &[],
            },
        ],
        left: &[
            HelpSection {
                title: "月曆",
                keys: &[
                    ("hjkl / arrows", "移一天 / 一週"),
                    ("[ / ]", "上個月 / 下個月"),
                    ("t", "跳回今天"),
                    ("Enter", "進到那天的事"),
                    ("a", "在那天新增"),
                ],
                places: &[Focus::Calendar],
            },
            HelpSection {
                title: "畫面",
                keys: &[
                    ("1", "月曆 + 事項"),
                    ("2", "大月曆"),
                    ("3", "任務頁"),
                    ("4", "週"),
                    ("5", "當天 + 筆記"),
                    ("Tab / Shift+Tab", "換框 / 反方向換框"),
                    ("s", "收起 / 打開日曆清單"),
                    (".", "隱藏 / 顯示做完的"),
                    ("Esc", "回到月曆"),
                ],
                places: &[],
            },
            HelpSection {
                title: "筆記（當天頁）",
                keys: &[
                    ("type", "停手 1 秒自動存"),
                    ("Esc", "回到那天的事"),
                    ("Ctrl+U / Ctrl+R", "復原 / 重做"),
                ],
                places: &[Focus::Notes],
            },
            HelpSection {
                title: "任務頁",
                keys: &[
                    ("gg / G", "第一件 / 最後一件"),
                    ("l / h", "展開 / 收起"),
                    ("Shift+Right", "整棵展開"),
                    ("Shift+Left", "整棵收起"),
                    ("= / -", "全部展開 / 全部收起"),
                    ("L / H", "縮排 / 取消縮排"),
                    ("J / K", "往下 / 往上搬"),
                    ("[ / ]", "上一個 / 下一個日曆"),
                    ("o", "編輯器"),
                ],
                places: &[Focus::Tasks],
            },
            HelpSection {
                title: "滑鼠",
                keys: &[
                    ("wheel", "移一週 / 一件"),
                    ("click", "選"),
                    ("double-click", "打開那天的事 / 打勾"),
                    ("drag", "複製字 / 日曆清單寬度"),
                    ("right-click ▸", "整棵展開 / 收起"),
                    ("right-click", "只看這個日曆 / 還原"),
                    ("right-click", "事項：看內容"),
                    ("click outside", "關掉跳窗"),
                ],
                places: &[],
            },
            HelpSection {
                title: "系統",
                keys: &[("?", "說明"), (",", "設定"), ("q / Ctrl+C", "離開")],
                places: &[],
            },
        ],
        right: &[
            HelpSection {
                title: "事項、跳窗、任務頁",
                keys: &[
                    ("j / k", "下一件 / 上一件"),
                    ("Space / x", "打勾 / 取消"),
                    ("/", "進行中 / 取消"),
                    ("e / Enter", "編輯那一行"),
                    ("v", "欄位、說明（o 編輯器）"),
                    ("a / A", "新增 / 新增子任務"),
                    ("r", "改期"),
                    ("K / J", "當天順序：往前 / 往後"),
                    ("d", "刪除（連子任務）"),
                    ("u", "復原"),
                ],
                places: &[Focus::Agenda, Focus::Day, Focus::Cell, Focus::Tasks],
            },
            HelpSection {
                title: "那天的事",
                keys: &[
                    ("h / l", "前一天 / 後一天"),
                    ("t", "今天"),
                    ("c", "照日曆分組 開 / 關"),
                ],
                places: &[Focus::Day],
            },
            HelpSection {
                title: "編輯框",
                keys: &[
                    ("Enter", "存檔"),
                    ("Esc", "取消"),
                    ("Tab", "下一欄"),
                    ("Ctrl+U", "清掉"),
                    ("#", "換日曆"),
                ],
                places: &[],
            },
            HelpSection {
                title: "改期",
                keys: &[
                    ("hjkl [ ] t", "選新的日期"),
                    ("Enter", "搬過去"),
                    ("Esc", "取消"),
                ],
                places: &[Focus::Agenda, Focus::Day, Focus::Cell, Focus::Tasks],
            },
            HelpSection {
                title: "日曆清單",
                keys: &[
                    ("j / k", "選日曆"),
                    ("gg / G", "第一個 / 最後一個"),
                    ("[ / ]", "上 / 下一個最外層"),
                    ("Space", "勾選 / 取消"),
                    ("Enter", "只看這個 / 還原"),
                    ("a / A", "新增 / 新增子日曆"),
                    ("e", "改名"),
                    ("d", "刪除（連裡面的事）"),
                    ("L / H", "往內 / 往外一層"),
                    ("z", "封存 / 取消封存"),
                ],
                places: &[Focus::Side],
            },
            HelpSection {
                title: "設定頁",
                keys: &[
                    ("j / k", "選一列"),
                    ("h / l", "改值"),
                    ("e", "自訂顏色"),
                    ("r / R", "還原一列 / 全部"),
                ],
                places: &[],
            },
        ],
    },
    settings_title: "設定",
    settings_hint: "jk 選  hl 改  r 還原  R 全部  Esc 關閉",
    detail_hint: "jk 捲動  e 編輯  o 編輯器  Esc 關閉",
    detail_empty: "沒有內容（按 o 開編輯器寫）",
    picker_title: "自訂顏色",
    picker_hint: "jk 選  hl HL 調  Enter 存  Esc 取消",
    picker_typing: "也可以直接打色碼：a6e3a1",
    confirm_no: "取消",
    splash_tagline: "用純文字記事、全鍵盤操作的 terminal 月曆",
    splash_skip: "按任意鍵跳過",
};

/// English month abbreviations; `[0]` is January
const EN_MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
/// English weekday abbreviations (for title rows; the header uses the 2-letter `weekdays`); `[0]` is Monday
const EN_WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
/// English month names in full (for the intro's date); `[0]` is January
const EN_MONTHS_FULL: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
/// English weekday names in full (for the intro's date); `[0]` is Monday
const EN_WEEKDAYS_FULL: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

impl Texts {
    /// The year in the calendar's left column, e.g. `2027年` / `2027`
    pub fn year_label(&self, date: Date) -> String {
        match self.lang {
            Lang::En => date.year().to_string(),
            Lang::ZhTw => format!("{}年", date.year()),
        }
    }

    /// `weekday`'s name in the calendar header, e.g. `Su` / `日`
    pub fn weekday(&self, weekday: Weekday) -> &'static str {
        self.weekdays[weekday.to_monday_zero_offset() as usize]
    }

    /// The month in the calendar's left column, e.g. `Oct` / `10月`
    pub fn month_label(&self, date: Date) -> String {
        match self.lang {
            Lang::En => EN_MONTHS[month_index(date)].to_string(),
            Lang::ZhTw => format!("{}月", date.month()),
        }
    }

    /// A day's box title in the week view, e.g. `Tue 11/17` / `11/17（二）`
    pub fn week_day_title(&self, date: Date) -> String {
        // Monday = 0, Sunday = 6
        let weekday = date.weekday().to_monday_zero_offset() as usize;
        match self.lang {
            Lang::En => format!("{} {}/{}", EN_WEEKDAYS[weekday], date.month(), date.day()),
            Lang::ZhTw => format!(
                "{}/{}（{}）",
                date.month(),
                date.day(),
                self.weekdays[weekday]
            ),
        }
    }

    /// After today's box title in the week view: `today` / `今天`
    pub fn week_today(&self) -> &'static str {
        match self.lang {
            Lang::En => "today",
            Lang::ZhTw => "今天",
        }
    }

    /// The last line of a week view box whose items do not all fit, e.g. `3 more, Enter shows all` /
    /// `還有 3 件，Enter 看全部`
    pub fn week_more(&self, count: usize) -> String {
        match self.lang {
            Lang::En => format!("{count} more, Enter shows all"),
            Lang::ZhTw => format!("還有 {count} 件，Enter 看全部"),
        }
    }

    /// The first line of a scrolled week view box while its items have the keyboard, e.g. `3 more above` /
    /// `上面還有 3 件`
    pub fn week_above(&self, count: usize) -> String {
        match self.lang {
            Lang::En => format!("{count} more above"),
            Lang::ZhTw => format!("上面還有 {count} 件"),
        }
    }

    /// The last line of a week view box whose items have the keyboard and do not all fit below, e.g.
    /// `3 more below` / `下面還有 3 件`
    pub fn week_below(&self, count: usize) -> String {
        match self.lang {
            Lang::En => format!("{count} more below"),
            Lang::ZhTw => format!("下面還有 {count} 件"),
        }
    }

    /// A day's tasks not done yet, on the right of the day popup's top border, e.g. `3 open` / `未完成 3`
    pub fn day_open(&self, count: usize) -> String {
        match self.lang {
            Lang::En => format!("{count} open"),
            Lang::ZhTw => format!("未完成 {count}"),
        }
    }

    /// A day's tasks done, after `day_open`, e.g. `2 done` / `已完成 2`
    pub fn day_done(&self, count: usize) -> String {
        match self.lang {
            Lang::En => format!("{count} done"),
            Lang::ZhTw => format!("已完成 {count}"),
        }
    }

    /// The hint on the line below a month when its items do not fit, e.g. `23 more` / `還有 23 件`
    pub fn more_items(&self, count: usize) -> String {
        match self.lang {
            Lang::En => format!("{count} more"),
            Lang::ZhTw => format!("還有 {count} 件"),
        }
    }

    /// The note at the bottom right (`Toast`), e.g. `已複製 11 個字`
    pub fn toast(&self, toast: Toast) -> String {
        match (self.lang, toast) {
            (Lang::En, Toast::Copied(1)) => "Copied 1 char".into(),
            (Lang::En, Toast::Copied(count)) => format!("Copied {count} chars"),
            (Lang::ZhTw, Toast::Copied(count)) => format!("已複製 {count} 個字"),
            (Lang::En, Toast::CopyFailed) => "Could not copy to the clipboard".into(),
            (Lang::ZhTw, Toast::CopyFailed) => "沒辦法複製到剪貼簿".into(),
        }
    }

    /// The notice that briefly replaces the bottom row (the result of writing the file),
    /// e.g. `寫不進任務檔（permission denied）`
    pub fn notice(&self, notice: &Notice) -> String {
        match (self.lang, notice) {
            (Lang::En, Notice::Reloaded) => {
                " The task file changed elsewhere: reloaded, nothing written".into()
            }
            (Lang::ZhTw, Notice::Reloaded) => {
                " 任務檔在別的地方改過了：已重新載入，這次沒寫".into()
            }
            (Lang::En, Notice::Failed(kind)) => format!(" Could not write the task file ({kind})"),
            (Lang::ZhTw, Notice::Failed(kind)) => format!(" 寫不進任務檔（{kind}）"),
            (Lang::En, Notice::NotATask) => " An event has no box to check".into(),
            (Lang::ZhTw, Notice::NotATask) => " 行程沒有框，不能打勾".into(),
            (Lang::En, Notice::Mistakes(count)) => {
                format!(
                    " The task file has {count} mistake(s): press 3 to see them on the tasks page"
                )
            }
            (Lang::ZhTw, Notice::Mistakes(count)) => {
                format!(" 任務檔有 {count} 處寫錯：按 3 到任務頁看是哪幾行")
            }
            (Lang::En, Notice::Undone(title)) => format!(" Undone: {title}"),
            (Lang::ZhTw, Notice::Undone(title)) => format!(" 已復原：{title}"),
            (Lang::En, Notice::NothingToUndo) => " Nothing to undo".into(),
            (Lang::ZhTw, Notice::NothingToUndo) => " 沒有可以復原的".into(),
            (Lang::En, Notice::SettingsFailed(kind)) => {
                format!(" Could not save the settings to the config file ({kind})")
            }
            (Lang::ZhTw, Notice::SettingsFailed(kind)) => {
                format!(" 設定存不回設定檔（{kind}）")
            }
            (Lang::En, Notice::NoEditor(name)) => {
                format!(" Could not start the editor {name}: set $EDITOR, e.g. export EDITOR=nvim")
            }
            (Lang::ZhTw, Notice::NoEditor(name)) => {
                format!(" 開不了編輯器 {name}：設定 $EDITOR，例：export EDITOR=nvim")
            }
            (Lang::En, Notice::NotesFailed(kind)) => format!(" Could not save the notes ({kind})"),
            (Lang::ZhTw, Notice::NotesFailed(kind)) => format!(" 筆記存不進去（{kind}）"),
            (Lang::En, Notice::NotesUnreadable(kind)) => {
                format!(" Could not read the notes file ({kind}): notes typed now are not saved")
            }
            (Lang::ZhTw, Notice::NotesUnreadable(kind)) => {
                format!(" 讀不到筆記檔（{kind}）：這次打的筆記不會存")
            }
        }
    }

    /// Right of the tasks page header: how many mistakes the task file has, e.g. `1 處寫錯` / `1 mistake(s)`
    pub fn mistakes(&self, count: usize) -> String {
        match self.lang {
            Lang::En => format!("{count} mistake(s) "),
            Lang::ZhTw => format!("{count} 處寫錯 "),
        }
    }

    /// The tasks page's bottom row: what is wrong with the chosen line, e.g. ` 第 44 行：@2026-13-01：沒有這一天`
    pub fn tasks_mistake(&self, line: usize, kind: &WarningKind) -> String {
        match self.lang {
            Lang::En => format!(" Line {line}: {}", self.mistake(kind)),
            Lang::ZhTw => format!(" 第 {line} 行：{}", self.mistake(kind)),
        }
    }

    /// The tasks page's bottom row: the chosen line's line number in the file and its original text,
    /// e.g. ` 第 6 行  - [ ] Implement the refund API @2026-10-14`
    pub fn tasks_detail(&self, line: usize, text: &str) -> String {
        match self.lang {
            Lang::En => format!(" Line {line}  {text}"),
            Lang::ZhTw => format!(" 第 {line} 行  {text}"),
        }
    }

    /// The title on the editor's top border when editing an item: ` 編輯事項 ` / ` Edit item `
    pub fn edit_title(&self) -> &'static str {
        match self.lang {
            Lang::En => " Edit item ",
            Lang::ZhTw => " 編輯事項 ",
        }
    }

    /// The title on the editor's top border when adding: ` 新增事項 ` / ` 新增子任務 `
    pub fn add_title(&self, subtask: bool) -> &'static str {
        match (self.lang, subtask) {
            (Lang::En, false) => " New item ",
            (Lang::En, true) => " New subtask ",
            (Lang::ZhTw, false) => " 新增事項 ",
            (Lang::ZhTw, true) => " 新增子任務 ",
        }
    }

    /// The editor's bottom border: how to save, how to cancel (what can be typed is on the hint row inside);
    /// an item's editor (`rows`) also says `Tab` goes through the rows under the typed line
    pub fn editor_keys(&self, rows: bool) -> &'static str {
        match (self.lang, rows) {
            (Lang::En, true) => " Tab fields  Enter save  Esc cancel ",
            (Lang::ZhTw, true) => " Tab 換欄  Enter 存檔  Esc 取消 ",
            (Lang::En, false) => " Enter save  Esc cancel ",
            (Lang::ZhTw, false) => " Enter 存檔  Esc 取消 ",
        }
    }

    /// When an item is, e.g. `2026/10/16（五） 17:30`, `2026/10/20（二）～2026/10/25（日）`, `沒有日期`
    pub fn when(&self, item: &Item) -> String {
        match item.date {
            None => match self.lang {
                Lang::En => "no date".to_string(),
                Lang::ZhTw => "沒有日期".to_string(),
            },
            Some(date) => {
                let mut when = self.date_title(date);
                if let Some(time) = item.time {
                    when.push_str(&format!(" {}", time.strftime("%H:%M")));
                }
                if let Some(end) = item.end {
                    when.push_str(&format!("～{}", self.date_title(end)));
                }
                when
            }
        }
    }

    /// What is wrong with the line typed in the editor (it cannot be saved), e.g. `@2026-13-01：沒有這一天`
    pub fn problem(&self, problem: &Problem) -> String {
        match (self.lang, problem) {
            (Lang::En, Problem::NotAnItem) => {
                " Start with \"- [ ] \" for a task, \"- \" for an event".into()
            }
            (Lang::ZhTw, Problem::NotAnItem) => " 開頭寫「- [ ] 」是任務，寫「- 」是行程".into(),
            (Lang::En, Problem::EmptyTitle) => " The title is empty".into(),
            (Lang::ZhTw, Problem::EmptyTitle) => " 標題是空的".into(),
            (Lang::En, Problem::EmptyName) => " The name is empty".into(),
            (Lang::ZhTw, Problem::EmptyName) => " 名字是空的".into(),
            (Lang::En, Problem::NameTaken) => " There is already a calendar with this name".into(),
            (Lang::ZhTw, Problem::NameTaken) => " 已經有這個名字的日曆了".into(),
            (_, Problem::Mistake(kind)) => format!(" {}", self.mistake(kind)),
            (Lang::En, Problem::NotRead(Part::Title)) => {
                " The title has a word that reads as a date, a priority or a field".into()
            }
            (Lang::ZhTw, Problem::NotRead(Part::Title)) => {
                " 標題裡有字會被讀成日期、優先度或欄位".into()
            }
            (Lang::En, Problem::NotRead(Part::Date)) => {
                " Not a date: 2026-10-14, 2026-10-14 10:00 or 2026-10-14..2026-10-16".into()
            }
            (Lang::ZhTw, Problem::NotRead(Part::Date)) => {
                " 不是日期：2026-10-14、2026-10-14 10:00 或 2026-10-14..2026-10-16".into()
            }
            (Lang::En, Problem::NotRead(Part::Priority)) => " A priority is !, !! or !!!".into(),
            (Lang::ZhTw, Problem::NotRead(Part::Priority)) => " 優先度是 !、!! 或 !!!".into(),
            (Lang::En, Problem::NotRead(Part::Field { .. })) => {
                " A field's value is one word, without spaces".into()
            }
            (Lang::ZhTw, Problem::NotRead(Part::Field { .. })) => {
                " 欄位的值是一個字，不能有空白".into()
            }
        }
    }

    /// A mistake in the task file, e.g. `@2026-13-01：沒有這一天` / `@2026-13-01: no such day`
    pub fn mistake(&self, kind: &WarningKind) -> String {
        match (self.lang, kind) {
            (Lang::En, WarningKind::NoSuchDate(token)) => format!("{token}: no such day"),
            (Lang::ZhTw, WarningKind::NoSuchDate(token)) => format!("{token}：沒有這一天"),
            (Lang::En, WarningKind::NoSuchTime(token)) => format!("{token}: no such time"),
            (Lang::ZhTw, WarningKind::NoSuchTime(token)) => format!("{token}：沒有這個時間"),
            (Lang::En, WarningKind::EndBeforeStart(token)) => {
                format!("{token}: ends before it starts")
            }
            (Lang::ZhTw, WarningKind::EndBeforeStart(token)) => format!("{token}：結束在開始之前"),
        }
    }

    /// After `Space` / `x` on an open task, the confirm box asks whether to check off `title`
    pub fn confirm_check(&self, title: &str) -> Confirm {
        let (question, yes) = match self.lang {
            Lang::En => ("Mark done?", "Done"),
            Lang::ZhTw => ("標成完成？", "完成"),
        };
        Confirm {
            question,
            subject: title.to_string(),
            detail: None,
            yes,
        }
    }

    /// After `d`, the confirm box asks whether to delete `title` and the `count` items that removes (with
    /// subtasks), e.g. 「刪除？」 / `Write the design doc` / 「和底下 2 件子任務」
    pub fn confirm_delete(&self, title: &str, count: usize) -> Confirm {
        let detail = match (self.lang, count.saturating_sub(1)) {
            (_, 0) => None,
            (Lang::En, 1) => Some("and its subtask".to_string()),
            (Lang::En, n) => Some(format!("and its {n} subtasks")),
            (Lang::ZhTw, n) => Some(format!("和底下 {n} 件子任務")),
        };
        let (question, yes) = match self.lang {
            Lang::En => ("Delete?", "Delete"),
            Lang::ZhTw => ("刪除？", "刪除"),
        };
        Confirm {
            question,
            subject: title.to_string(),
            detail,
            yes,
        }
    }

    /// After `R` on the settings page, the confirm box asks whether to reset every setting
    pub fn confirm_reset_all(&self) -> Confirm {
        let (question, subject, detail, yes) = match self.lang {
            Lang::En => (
                "Reset all settings?",
                "Every setting goes back to its default",
                "The intro plays again on the next start",
                "Reset",
            ),
            Lang::ZhTw => (
                "全部還原成預設？",
                "每一個設定都回到預設值",
                "下次打開會再播開場動畫",
                "還原",
            ),
        };
        Confirm {
            question,
            subject: subject.to_string(),
            detail: Some(detail.to_string()),
            yes,
        }
    }

    /// After `d` in the calendar list, the confirm box asks whether to delete the calendar `name` and the
    /// `count` items in it, e.g. 「刪除日曆？」 / `Moving` / 「和裡面的 4 件事」
    pub fn confirm_delete_calendar(&self, name: &str, count: usize) -> Confirm {
        let detail = match (self.lang, count) {
            (_, 0) => None,
            (Lang::En, 1) => Some("and its item".to_string()),
            (Lang::En, n) => Some(format!("and its {n} items")),
            (Lang::ZhTw, n) => Some(format!("和裡面的 {n} 件事")),
        };
        let (question, yes) = match self.lang {
            Lang::En => ("Delete the calendar?", "Delete"),
            Lang::ZhTw => ("刪除日曆？", "刪除"),
        };
        Confirm {
            question,
            subject: name.to_string(),
            detail,
            yes,
        }
    }

    /// While rescheduling (after `r`), the hint on the bottom row,
    /// e.g. ` 改期「Send the weekly update」：移到新的日期  Enter 確定  Esc 取消`
    pub fn moving(&self, title: &str) -> String {
        match self.lang {
            Lang::En => {
                format!(" Reschedule \"{title}\": move to the new day  Enter done  Esc cancel")
            }
            Lang::ZhTw => format!(" 改期「{title}」：移到新的日期  Enter 確定  Esc 取消"),
        }
    }

    /// Below the description on the settings page, when the chosen setting changes nothing on screen now:
    /// where it is used, e.g. `這個畫面用不到：2 大月曆`, `這個畫面用不到：日曆清單`
    pub fn setting_elsewhere(&self, places: &[Place]) -> String {
        let name = |place: &Place| match (self.lang, place) {
            (Lang::En, Place::View(View::Planner)) => "1 calendar",
            (Lang::En, Place::View(View::Month)) => "2 month grid",
            (Lang::En, Place::View(View::Tasks)) => "3 tasks page",
            (Lang::En, Place::View(View::Week)) => "4 week",
            (Lang::En, Place::View(View::Day)) => "5 day",
            (Lang::En, Place::CalendarList) => "calendar list",
            (Lang::En, Place::DayPopup) => "day popup",
            (Lang::En, Place::SideRoom) => "a terminal 120+ wide",
            (Lang::ZhTw, Place::View(View::Planner)) => "1 月曆",
            (Lang::ZhTw, Place::View(View::Month)) => "2 大月曆",
            (Lang::ZhTw, Place::View(View::Tasks)) => "3 任務頁",
            (Lang::ZhTw, Place::View(View::Week)) => "4 週",
            (Lang::ZhTw, Place::View(View::Day)) => "5 當天",
            (Lang::ZhTw, Place::CalendarList) => "日曆清單",
            (Lang::ZhTw, Place::DayPopup) => "那天的事",
            (Lang::ZhTw, Place::SideRoom) => "120 格寬以上",
        };
        let names: Vec<&str> = places.iter().map(name).collect();
        match self.lang {
            Lang::En => format!("Only in {}", names.join(", ")),
            Lang::ZhTw => format!("這個畫面用不到：{}", names.join("、")),
        }
    }

    /// Where the keyboard is, after the short help page's title: `roh-cal ∙ 按鍵 ∙ 任務頁`
    pub fn help_place(&self, focus: Focus) -> &'static str {
        match (self.lang, focus) {
            (Lang::En, Focus::Calendar) => "calendar",
            (Lang::En, Focus::Agenda) => "agenda",
            (Lang::En, Focus::Day) => "day popup",
            (Lang::En, Focus::Side) => "calendar list",
            (Lang::En, Focus::Tasks) => "tasks page",
            (Lang::En, Focus::Cell) => "items",
            (Lang::En, Focus::Notes) => "notes",
            (Lang::ZhTw, Focus::Calendar) => "月曆",
            (Lang::ZhTw, Focus::Agenda) => "事項",
            (Lang::ZhTw, Focus::Day) => "那天的事",
            (Lang::ZhTw, Focus::Side) => "日曆清單",
            (Lang::ZhTw, Focus::Tasks) => "任務頁",
            (Lang::ZhTw, Focus::Cell) => "事項",
            (Lang::ZhTw, Focus::Notes) => "筆記",
        }
    }

    /// Bottom of the settings page: what the chosen row does
    pub fn setting_description(&self, row: Row) -> &'static str {
        match (self.lang, row) {
            (Lang::En, Row::Theme) => "Theme: l the next, h the previous",
            (Lang::ZhTw, Row::Theme) => "顏色：l 換下一套 theme，h 換上一套",
            (Lang::En, Row::CrossOutDone) => "Done tasks: a line through the title",
            (Lang::ZhTw, Row::CrossOutDone) => "做完的任務：標題畫刪除線",
            (Lang::En, Row::TabBar) => "Top row: a tab for each view",
            (Lang::ZhTw, Row::TabBar) => "最上面一列：每個版型一個分頁",
            (Lang::En, Row::WeeklyIntro) => "Intro: on the first start of a week",
            (Lang::ZhTw, Row::WeeklyIntro) => "開場動畫：每週第一次打開時播",
            (Lang::En, Row::RelativeWeeks) => "Weeks: count from the selected week",
            (Lang::ZhTw, Row::RelativeWeeks) => "週數欄：其他週寫跟選取那週差幾週",
            (Lang::En, Row::FirstDayOfWeek) => "Weeks: start on Sunday or Monday",
            (Lang::ZhTw, Row::FirstDayOfWeek) => "月曆：一週從星期日或星期一開始",
            (Lang::En, Row::Dots) => "Calendar: a dot per item that day",
            (Lang::ZhTw, Row::Dots) => "月曆：日期右邊一件事一個點點",
            (Lang::En, Row::GridLines) => "Month grid: lines between the cells",
            (Lang::ZhTw, Row::GridLines) => "大月曆：格子之間畫淡淡的格線",
            (Lang::En, Row::CenterCursor) => "Month grid: centers the selected week",
            (Lang::ZhTw, Row::CenterCursor) => "大月曆：選取的那週固定在正中間",
            (Lang::En, Row::Overflow) => "Month grid: long titles spill over",
            (Lang::ZhTw, Row::Overflow) => "大月曆：太長的字延伸到空的格子",
            (Lang::En, Row::ListWidth) => "List width: h -1, l +1, r auto",
            (Lang::ZhTw, Row::ListWidth) => "日曆清單寬度：h 窄、l 寬、r 自動",
            (Lang::En, Row::HideDone) => "Hide done tasks everywhere",
            (Lang::ZhTw, Row::HideDone) => "做完的任務藏起來（日曆清單也能切）",
            (Lang::En, Row::Hidden) => "Hide the calendar list (s too)",
            (Lang::ZhTw, Row::Hidden) => "日曆清單藏起來（s 也能切）",
            (Lang::En, Row::ByCalendar) => "Day popup: items under their calendar",
            (Lang::ZhTw, Row::ByCalendar) => "那天的事：照日曆分組",
            (Lang::En, Row::ListPercent) => "Day page: % for the items, h -5, l +5",
            (Lang::ZhTw, Row::ListPercent) => "當天頁左邊佔幾 %：h 窄、l 寬",
            (Lang::En, Row::Color(_)) => "Color: l next, e custom, r reset",
            (Lang::ZhTw, Row::Color(_)) => "顏色：l 換下一個，e 自訂，r 還原",
        }
    }

    /// The selected date (on the right of the agenda's header), e.g. `Sat Oct 17, 2026` / `2026/10/17（六）`
    pub fn date_title(&self, date: Date) -> String {
        // Monday = 0, Sunday = 6
        let weekday = date.weekday().to_monday_zero_offset() as usize;
        match self.lang {
            Lang::En => format!(
                "{} {} {}, {}",
                EN_WEEKDAYS[weekday],
                EN_MONTHS[month_index(date)],
                date.day(),
                date.year()
            ),
            Lang::ZhTw => format!(
                "{}/{}/{}（{}）",
                date.year(),
                date.month(),
                date.day(),
                self.weekdays[weekday]
            ),
        }
    }

    /// Today's date written out in full under the intro's tagline, e.g. `Tuesday, October 20, 2026` /
    /// `2026 年 10 月 20 日 星期二`
    pub fn splash_date(&self, date: Date) -> String {
        // Monday = 0, Sunday = 6
        let weekday = date.weekday().to_monday_zero_offset() as usize;
        match self.lang {
            Lang::En => format!(
                "{}, {} {}, {}",
                EN_WEEKDAYS_FULL[weekday],
                EN_MONTHS_FULL[month_index(date)],
                date.day(),
                date.year()
            ),
            Lang::ZhTw => format!(
                "{} 年 {} 月 {} 日 星期{}",
                date.year(),
                date.month(),
                date.day(),
                self.weekdays[weekday]
            ),
        }
    }
}

/// The month's index in an array: months are 1-12, turned into 0-11 (`month()` is i8; it must become
/// usize to be used as an index)
fn month_index(date: Date) -> usize {
    usize::try_from(date.month() - 1).unwrap_or(0)
}

#[cfg(test)]
mod tests;
