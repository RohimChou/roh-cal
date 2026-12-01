"""Compute the screens of layout 1 (side menu + calendar on the left + agenda on the right),
layout 2 (side menu + month grid) and the tasks page on their own, as the expected values
of the screen tests in `src/ui/tests.rs`.

Written apart from the Rust code (weeks come from Python's `calendar`, week numbers use a different formula,
the task file is read with a simple regex); a result only counts as right when both sides agree. Do not copy
what Rust draws back in here.

Usage (from the repo root):
python3 tools/expected_screen.py zh|en WIDTH HEIGHT SELECTED_DAY [TOP_MONTH SKIP_ROWS] < TASK_FILE
(TOP_MONTH = YYYY-MM of the month block at the top; SKIP_ROWS = how many rows to skip)
Example: python3 tools/expected_screen.py zh 70 23 2026-10-17 < testdata/agenda.md
Layout 2 (env var LAYOUT=2):
python3 tools/expected_screen.py zh|en WIDTH HEIGHT SELECTED_DAY [TOP_ROW] < TASK_FILE
(A row is one whole week, from its first day on. TOP_ROW = YYYY-MM-DD of a day in the top week. Not given = just
opened: the week with the selected month's 1st; scroll if the selected week is not within the 6 weeks)
Week view (env var LAYOUT=4):
python3 tools/expected_screen.py zh|en WIDTH HEIGHT SELECTED_DAY [FIRST_DAY] < TASK_FILE
(FIRST_DAY = YYYY-MM-DD of the first of the 7 days on screen; not given = the selected day; with CHOSEN, the
selected day's items have the keyboard: CHOSEN = which of them is chosen, CELL_TOP = the first one its box shows)
Tasks page (env var LAYOUT=3):
python3 tools/expected_screen.py zh|en WIDTH HEIGHT SELECTED_DAY < TASK_FILE
(the tasks page does not use SELECTED_DAY, but it must still be given; events before today are left out, unless an
open task is under them);
EXPANDED = line numbers of the items whose subtasks are expanded, comma-separated;
CHOSEN_LINE = line number of the chosen item (not given = the first item)
Env vars: CHOSEN = index of the chosen item in the sorted agenda (keyboard in the agenda); in layout 2, which
of the selected day's items in its cell (from the top, bars included) has the keyboard;
WINDOW = how many rows the selected month's agenda is scrolled;
SIDE_HIDDEN = `s` was pressed and the side menu is hidden (the side menu only exists at 120+ cells wide);
NO_GRID = layout 2 draws no grid lines (config `[month] grid_lines = false`);
CENTER = layout 2 keeps the selected row on row 3 (`center_cursor = true`; the top-row argument is not needed);
RELATIVE = week-number column in layouts 1 and 2: the selected week shows its week number, other weeks show
how many weeks away they are (`[calendar] relative_weeks = true`);
NO_DOTS = layout 1's calendar draws no dots right of the dates (`[calendar] dots = false`);
MONDAY = weeks start on Monday in layouts 1 and 2 (`[calendar] first_day_of_week = "monday"`; not given = on
Sunday, the default);
HIDDEN = indexes of the unchecked calendars in the side menu, comma-separated (e.g. `1,3`); their items
are not shown (not given = the archived calendars, unchecked at start); COLLAPSED = calendars collapsed on the tasks page, comma-separated paths (e.g.
`Recurring,Personal > Moving`); LAYOUT = 2 is layout 2, 3 is the tasks page, 4 the week view
The top row is always the tab bar (the views `1` `2` `3` `4` `5`, the one LAYOUT draws lit); HEIGHT counts it.
Today is always 2026-10-17.
"""
import calendar
import datetime
import os
import re
import sys
import unicodedata

TODAY = datetime.date(2026, 10, 17)
TEXTS = {
    "en": dict(hints_tasks=" jk move | hl fold | Space check | e edit | a add | o editor | s calendars | ? help | , settings | q quit",
               tasks=" Tasks", detail=lambda n, t: f" Line {n}  {t}", mistakes=lambda n: f"{n} mistake(s) ",
               mistake=lambda n, kind, token: f" Line {n}: {token}: " + {"date": "no such day", "time": "no such time", "range": "ends before it starts"}[kind],
               hints=" hjkl[] move | Tab pane | t today | s calendars | ? help | , settings | q quit",
               side=" Calendars", hide_all="Hide all", hide_done="Hide done", archived="Archived", ungrouped="Ungrouped", hw=" Wk ",
               wd=["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"], items=" Agenda", more=lambda n: f"{n} more",
               year=lambda y: f"{y}", month=lambda m: calendar.month_abbr[m],
               date=lambda d: f"{d:%a %b} {d.day}, {d.year}",
               day_title=lambda d: f"{calendar.day_abbr[d.weekday()]} {d.month}/{d.day}", today="today",
               day_more=lambda n: f"{n} more, Enter shows all", day_above=lambda n: f"{n} more above",
               day_below=lambda n: f"{n} more below"),
    "zh": dict(hints_tasks=" jk 移動 | hl 收合 | Space 打勾 | e 編輯 | a 新增 | o 編輯器 | s 日曆 | ? 說明 | , 設定 | q 離開",
               tasks=" 任務", detail=lambda n, t: f" 第 {n} 行  {t}", mistakes=lambda n: f"{n} 處寫錯 ",
               mistake=lambda n, kind, token: f" 第 {n} 行：{token}：" + {"date": "沒有這一天", "time": "沒有這個時間", "range": "結束在開始之前"}[kind],
               hints=" hjkl[] 移動 | Tab 切換 | t 今天 | s 日曆 | ? 說明 | , 設定 | q 離開",
               side=" 日曆", hide_all="隱藏全部", hide_done="隱藏做完的", archived="已封存", ungrouped="未分組", hw=" 週 ",
               wd=list("一二三四五六日"), items=" 重要事項", more=lambda n: f"還有 {n} 件",
               year=lambda y: f"{y}年", month=lambda m: f"{m}月",
               date=lambda d: f"{d.year}/{d.month}/{d.day}（{'一二三四五六日'[d.weekday()]}）",
               day_title=lambda d: f"{d.month}/{d.day}（{'一二三四五六日'[d.weekday()]}）", today="今天",
               day_more=lambda n: f"還有 {n} 件，Enter 看全部", day_above=lambda n: f"上面還有 {n} 件",
               day_below=lambda n: f"下面還有 {n} 件"),
}
CHOSEN = int(os.environ["CHOSEN"]) if "CHOSEN" in os.environ else None
WINDOW = int(os.environ.get("WINDOW", "0"))
CELL_TOP = int(os.environ.get("CELL_TOP", "0"))
SIDE_HIDDEN = "SIDE_HIDDEN" in os.environ
NO_GRID = "NO_GRID" in os.environ
CENTER = "CENTER" in os.environ
RELATIVE = "RELATIVE" in os.environ
NO_DOTS = "NO_DOTS" in os.environ
# The first day of the week as Python counts weekdays (Monday = 0 … Sunday = 6); `calendar.monthcalendar` follows it
FIRST = 0 if "MONDAY" in os.environ else 6
calendar.setfirstweekday(FIRST)
HIDDEN = {int(i) for i in os.environ.get("HIDDEN", "").split(",") if i}
ARCHIVED = set()  # paths of the archived calendars (set after reading the task file)
RUNNING_MAX = 30  # the most rows the running calendars take when archived calendars are listed below them
SIDE_MIN, SIDE_MAX = 22, 38  # side menu min / max width (borders included) when [calendar_list] width is
                             # left out (auto); width follows the longest calendar


# A check box and the no-break space after it (see `check_box` in src/ui.rs: a plain space would let the
# terminal draw a borrowed `◌` two cells wide)
BOX_ON, BOX_OFF = "✓\u00a0", "◌\u00a0"


def width(s):
    return sum(2 if unicodedata.east_asian_width(c) in "WF" else 1 for c in s)


def rjust(s, n):
    return " " * (n - width(s)) + s


def ljust(s, n):
    return s + " " * (n - width(s))


def _box_table():
    """Box-drawing characters by the weight of each arm, read from their Unicode names (e.g. 「BOX DRAWINGS
    LEFT UP HEAVY AND RIGHT DOWN LIGHT」 = ╃): {(up, down, left, right): char}, each arm "L", "H" or None"""
    arms = {"UP": ["up"], "DOWN": ["down"], "LEFT": ["left"], "RIGHT": ["right"],
            "VERTICAL": ["up", "down"], "HORIZONTAL": ["left", "right"]}
    table = {}
    for code in range(0x2500, 0x2550):
        name = unicodedata.name(chr(code))[len("BOX DRAWINGS "):]
        if any(word in name for word in ("DASH", "DOUBLE", "ARC", "DIAGONAL")):
            continue
        weight, found = None, {}
        for part in name.split(" AND "):
            words = part.split()
            if words[0] in ("LIGHT", "HEAVY"):
                weight, words = words[0], words[1:]
            elif words[-1] in ("LIGHT", "HEAVY"):
                weight, words = words[-1], words[:-1]
            for word in words:
                for arm in arms[word]:
                    found[arm] = weight[0]
        table[tuple(found.get(arm) for arm in ("up", "down", "left", "right"))] = chr(code)
    return table


BOX = _box_table()


def box(up=None, down=None, left=None, right=None):
    """The box-drawing character with these arms: True = thick, False = thin, None = no arm"""
    weight = lambda arm: None if arm is None else ("H" if arm else "L")
    return BOX[(weight(up), weight(down), weight(left), weight(right))]


def cut(s, n):
    """At most n cells; a wide character that does not fit is left out entirely"""
    out = ""
    for c in s:
        if width(out + c) > n:
            break
        out += c
    return out


def tab_row(lang, w, shown):
    """The tab bar on the top row: 「 ┃ 1 calendar   2 month   3 tasks   4 week   5 day」 with view `shown` (1-5) lit.
    Every tab is a cell for the bar (┃ on the shown one, else blank) and then 「 N name 」"""
    names = {"en": ["calendar", "month", "tasks", "week", "day"], "zh": ["月曆", "大月曆", "任務", "週", "當天"]}[lang]
    row = " " + "".join(("┃" if n == shown else " ") + f" {n} {name} " for n, name in enumerate(names, 1))
    return ljust(cut(row, w), w)


def week_start(d):
    """The first day of `d`'s week (a Sunday, or a Monday with MONDAY)"""
    return d - datetime.timedelta(days=(d.weekday() - FIRST) % 7)


def header_days(t):
    """The weekday names in column order: `wd` is Monday to Sunday, turned to start from the first day"""
    return t["wd"][FIRST:] + t["wd"][:FIRST]


def week_number(d, selected=None):
    # A different formula from the Rust code: (start of this day's week − start of 1/1's week) divided by 7
    if RELATIVE and selected and week_start(d) != week_start(selected):
        # Relative: how many weeks away from the selected week (before or after alike)
        return abs((week_start(d) - week_start(selected)).days) // 7
    return (week_start(d) - week_start(datetime.date(d.year, 1, 1))).days // 7 + 1


def archived_word(word):
    """Whether a heading word archives its calendar: `archived:` and a day that exists"""
    m = re.fullmatch(r"archived:(\d{4})-(\d{2})-(\d{2})", word)
    if not m:
        return False
    try:
        datetime.date(*map(int, m.groups()))
    except ValueError:
        return False
    return True


def short_word(word):
    """The short name a heading word gives its calendar (spec rule 4d): what follows `short:`, None when the
    word is something else or nothing follows"""
    return word[len("short:"):] or None if word.startswith("short:") else None


def archived_calendars(text):
    """Paths of the archived calendars: one of their headings has `archived:<date>`, or they are inside such a
    calendar"""
    paths, heading_lines = calendar_paths(text)
    lines = text.splitlines()
    tagged = {paths[n] for n in heading_lines if any(archived_word(w) for w in lines[n - 1].split())}
    return {p for p in paths.values() if p and any(p[:len(tag)] == tag for tag in tagged)}


def calendar_paths(text):
    """Which calendar each line is in: a tuple of names, outermost first (a heading is inside the nearest
    heading above it with fewer #), or None before the first heading; `type:holiday`, `archived:<date>` and
    `short:<name>` are not part of a name,
    and a heading inside a code block does not count.
    Returns ({line number from 1: path}, the set of the heading lines' numbers)"""
    by_line, heading_lines, outline, current, in_code = {}, set(), [], None, False
    for n, raw in enumerate(text.splitlines(), start=1):
        stripped = raw.lstrip()
        if stripped.startswith("```") or stripped.startswith("~~~"):
            in_code = not in_code
        elif not in_code:
            heading = re.match(r"(#{1,6}) (.*)", raw)
            if heading:
                level = len(heading.group(1))
                name = " ".join(w for w in heading.group(2).split()
                                if w != "type:holiday" and not archived_word(w) and not short_word(w))
                outline = [(lv, nm) for lv, nm in outline if lv < level] + [(level, name)]
                current = tuple(nm for _, nm in outline)
                heading_lines.add(n)
        by_line[n] = current
    return by_line, heading_lines


def calendar_shorts(text):
    """The short name of each line's calendar as the lists write it (spec rule 4d): the first `short:<name>`
    word among the headings with that line's path (a calendar with several headings shares it; the calendars
    inside it do not get it), cut to 8 cells; "" when the calendar has none.
    Returns {line number from 1: short name}"""
    paths, heading_lines = calendar_paths(text)
    lines = text.splitlines()
    first = {}
    for n in sorted(heading_lines):
        names = [short_word(w) for w in lines[n - 1].split() if short_word(w)]
        if names and paths[n] not in first:
            first[paths[n]] = cut(names[0], 8)
    return {n: first.get(path, "") for n, path in paths.items()}


def short_cells(shorts, index):
    """One item's cells in a list's short-name column: the short name of its calendar (`SHORT`), blanks up to
    the widest one among `shorts` (those of every item in the list) and one more; "" when none of them has
    one (no column)"""
    column = max((width(s) for s in shorts), default=0)
    return ljust(SHORT[index], column) + " " if column else ""


def is_hidden(path, hidden):
    """Whether a calendar's items are hidden: it is unchecked (the calendars it is inside do not matter)"""
    return path in hidden


# In front of an in-progress (`[/]`) item's title on every screen
IN_PROGRESS = "🚧 "
# Layout 1: the dots right of a date, for 0, 1, 2, 3 and 4 or more items that day
DOTS = [" ", "⠂", "⠒", "⠖", "⠶"]


def drop_priority(title):
    """The title without its priority: the first word that is exactly `!`, `!!` or `!!!` is not part of it"""
    words = title.split()
    marks = [k for k, w in enumerate(words) if w in ("!", "!!", "!!!")]
    if marks:
        del words[marks[0]]
    return " ".join(words)


# A `key:value` field word in an item's line (spec 2.1): not part of the title
FIELD = re.compile(r"[a-z][a-z0-9_-]+:[^:/].*")


def drop_fields(words):
    """The words without the `key:value` fields; a field whose value is `YYYY-MM-DD` takes a `HH:MM` word right
    after it with it"""
    out, i = [], 0
    while i < len(words):
        if FIELD.fullmatch(words[i]):
            if (re.fullmatch(r"[a-z][a-z0-9_-]+:\d{4}-\d{2}-\d{2}", words[i]) and i + 1 < len(words)
                    and re.fullmatch(r"\d\d:\d\d", words[i + 1])):
                i += 1
            i += 1
            continue
        out.append(words[i])
        i += 1
    return out


def fields_of(words):
    """The (key, value) of each `key:value` field among the words, in order; a field whose value is
    `YYYY-MM-DD` takes a `HH:MM` word right after it into its value"""
    out, i = [], 0
    while i < len(words):
        if FIELD.fullmatch(words[i]):
            key, value = words[i].split(":", 1)
            if (re.fullmatch(r"\d{4}-\d{2}-\d{2}", value) and i + 1 < len(words)
                    and re.fullmatch(r"\d\d:\d\d", words[i + 1])):
                value += " " + words[i + 1]
                i += 1
            out.append((key, value))
        i += 1
    return out


def order_of(words):
    """An item's place on its day (spec rule 7b): the number of its first `order:` field, None without one or
    when that one is not a whole number"""
    orders = [value for key, value in fields_of(words) if key == "order"]
    return int(orders[0]) if orders and re.fullmatch(r"[0-9]+", orders[0]) else None


def order_mark(order):
    """What the calendar views write in front of the time and title of an item with a place on its day: its
    number (a badge, drawn in reverse video: colors are not checked here) and a space; "" without one"""
    return "" if order is None else f"{order} "


def order_key(index):
    """Sorts a day's items with a place on their day first, smallest number first, then the events (no box,
    `MARKERS` is `∙ `) before the tasks (index = the item's line index)"""
    return (ORDER[index] is None, ORDER[index] or 0, MARKERS[index] != "∙ ")


def after_title(words, body):
    """What the lists put after an item's title (not the month grid): ` [owner]` for the first `owner` field,
    then ` »` when the item has a body"""
    owners = [value for key, value in fields_of(words) if key == "owner"]
    return (f" [{owners[0]}]" if owners else "") + (" »" if body else "")


def with_body(text):
    """Line indexes (from 0) of the items with a body (spec 2.2): a non-blank line under an item, indented
    deeper than it, that is not an item or a heading (fences and lines inside a code block are never items or
    headings); a non-blank line no deeper ends the item's body, and a heading does too"""
    out, owner, in_code = set(), None, False
    for i, raw in enumerate(text.splitlines()):
        stripped = raw.lstrip()
        if not stripped:
            continue
        indent = sum(4 if c == "\t" else 1 for c in raw[: len(raw) - len(stripped)])
        fence = stripped.startswith("```") or stripped.startswith("~~~")
        if fence:
            in_code = not in_code
        if not (fence or in_code):
            if re.match(r"#{1,6} ", raw):
                owner = None
                continue
            if stripped.startswith("- "):
                owner = (i, indent)
                continue
        if owner is not None and indent > owner[1]:
            out.add(owner[0])
        else:
            owner = None
    return out


AFTER = {}  # line index → what follows the item's title in the agenda, the week view (`read_items`)
MARKERS = {}  # line index → what the item's line starts with in the day popup and the week view (`read_items`)
SHORT = {}  # line index → the short name of the item's calendar, "" without one (`read_items`)
ORDER = {}  # line index → the item's place on its day (`order:N`), None without one (`read_items`)


def read_items(text, hidden):
    """Simple version: lines that start with `- ` and end with `@YYYY-MM-DD` or `@YYYY-MM-DD..YYYY-MM-DD`
    (a time may follow). Lines whose calendar is hidden (`hidden` = paths of the unchecked calendars,
    see `is_hidden`) are skipped.
    Returns (date, time, title, line index, last day of a multi-day item or None, in progress `[/]`), sorted.
    What each line starts with in the day popup (a check box for a task, `∙ ` for an event) goes in `MARKERS`"""
    items = []
    paths, _ = calendar_paths(text)
    body = with_body(text)
    shorts = calendar_shorts(text)
    for i, line in enumerate(text.splitlines()):
        m = re.match(r"\s*- (?:\[[ xX/]\] )?(.*?) @(\d{4}-\d{2}-\d{2})(?:\.\.(\d{4}-\d{2}-\d{2}))?(?: (\d{2}:\d{2}))?$", line)
        if m and not is_hidden(paths[i + 1], hidden):
            end = datetime.date.fromisoformat(m.group(3)) if m.group(3) else None
            in_progress = re.match(r"\s*- \[/\] ", line) is not None
            title = (IN_PROGRESS if in_progress else "") + drop_priority(" ".join(drop_fields(m.group(1).split())))
            check = re.match(r"\s*- \[(.)\] ", line)
            MARKERS[i] = "∙ " if check is None else (BOX_ON if check.group(1) in "xX" else BOX_OFF)
            AFTER[i] = after_title(m.group(1).split(), i in body)
            SHORT[i] = shorts[i + 1]
            ORDER[i] = order_of(m.group(1).split())
            items.append((datetime.date.fromisoformat(m.group(2)), m.group(4), title, i, end, in_progress))
    # By date, time (items without a time first), then file order
    items.sort(key=lambda it: (it[0], it[1] is not None, it[1] or "", it[3]))
    return items


def agenda_entries(items):
    """Each line of the agenda: (day it is listed on, whether it carries over from the previous month, the item).
    An item that crosses months gets one line in every month it touches; in the later months it is listed on
    the 1st, first in that day after the day's in-progress items. On a day, the items with a place on it
    (`order:N`) come before all of those, smallest number first, then the events, then the in-progress items"""
    entries = []
    for it in items:
        entries.append((it[0], False, it))
        if it[4]:
            y, m = it[0].year, it[0].month
            while True:
                y, m = (y + 1, 1) if m == 12 else (y, m + 1)
                first_day = datetime.date(y, m, 1)
                if first_day > it[4]:
                    break
                entries.append((first_day, True, it))
    entries.sort(key=lambda e: (e[0], order_key(e[2][3]), not e[2][5], not e[1], e[2][1] is not None, e[2][1] or "", e[2][3]))
    return entries


def range_text(it):
    """The agenda's date: `10/5`, multi-day `10/20~25`, across months `10/28~11/3`"""
    start, end = it[0], it[4]
    d = f"{start.month}/{start.day}"
    if end and (end.year, end.month) == (start.year, start.month):
        d += f"~{end.day}"
    elif end:
        d += f"~{end.month}/{end.day}"
    return d


def read_groups(text):
    """Groups (the side menu's calendars), a heading with no items under it included; returns
    [(path (None for items before any heading), number of items with a date)] in tree order: each calendar
    right after the one it is inside, calendars at the same level in order of first appearance
    (items read with read_tree: items in code blocks do not count, and a day that does not exist is not
    a date)"""
    groups = {}  # path -> count; dict keeps the order of first appearance
    items = {it["line"]: it for it in read_tree(text)[0]}
    paths, heading_lines = calendar_paths(text)
    for n in range(1, len(text.splitlines()) + 1):
        if n in heading_lines:
            groups.setdefault(paths[n], 0)
        if n in items:
            groups.setdefault(paths[n], 0)
            groups[paths[n]] += items[n]["date"] is not None
    first = list(groups)
    # Sort key: where each calendar along the path first appeared, outermost first
    def key(path):
        if path is None:
            return [first.index(None)]
        return [first.index(path[:k]) for k in range(1, len(path) + 1) if path[:k] in groups]
    tree = sorted(groups.items(), key=lambda group: key(group[0]))
    # The archived calendars after all the others, each part in tree order
    archived = archived_calendars(text)
    return [g for g in tree if g[0] not in archived] + [g for g in tree if g[0] in archived]


def group_label(t, path):
    """A side menu row's indent and name: 2 cells per level it is inside; 「未分組」 for items before any
    heading"""
    if path is None:
        return "", t["ungrouped"]
    if path in ARCHIVED:
        # In the archive part: only the archived calendars it is inside count
        return "  " * sum(path[:k] in ARCHIVED for k in range(1, len(path))), path[-1]
    return "  " * (len(path) - 1), path[-1]


def side_width(t, groups):
    """side menu width (borders included): the longest row 「 ✓ name count 」 (with its indent) plus borders,
    between SIDE_MIN and SIDE_MAX"""
    longest = max([width("".join(group_label(t, path))) + 3 + len(f" {count} ") for path, count in groups]
                  + [3 + width(t[k]) + 1 for k in ("hide_all", "hide_done")])  # the 「 ◌ 隱藏全部 」 rows on top
    return min(max(longest + 2, SIDE_MIN), SIDE_MAX)


def side_lines(t, h, groups):
    """Each row of the side menu column (top and bottom borders included, the hints line not):
    one row per calendar 「 ✓ name    count 」, indented 2 cells per level"""
    iw = side_width(t, groups) - 2
    rows = [ljust(t["side"], iw), "─" * iw]
    # Below the header (when at least 4 rows are left under it): the two switches and a rule; 「隱藏全部」 is
    # checked only when every calendar is unchecked
    if h - 3 - 2 >= 4:
        hide_all = " " + (BOX_ON if groups and len(HIDDEN) == len(groups) else BOX_OFF)
        rows += [ljust(hide_all + t["hide_all"], iw), ljust(" " + BOX_OFF + t["hide_done"], iw), "─" * iw]
    def calendar_row(i):
        path, count = groups[i]
        count = f" {count} "
        indent, name = group_label(t, path)
        left = indent + " " + (BOX_OFF if i in HIDDEN else BOX_ON) + name
        return ljust(cut(left, iw - len(count)), iw - len(count)) + count

    running = sum(path not in ARCHIVED for path, _ in groups)
    room = h - 3 - len(rows)  # rows left in the box for the calendars
    if running < len(groups) and room >= 3:
        # The running calendars (at most RUNNING_MAX, and leaving room for the archive part's rule and a row),
        # then the rule 「─── 已封存 ───」 with the name in the middle (the extra `─` on the right) and the
        # archived calendars (no scrolling here)
        rows += [calendar_row(i) for i in range(min(running, RUNNING_MAX, room - 2))]
        label = f" {t['archived']} "
        left = (iw - width(label)) // 2
        rows.append("─" * left + label + "─" * (iw - width(label) - left))
        rows += [calendar_row(i) for i in range(running, len(groups))]
    else:
        rows += [calendar_row(i) for i in range(len(groups))]
    rows = (rows + [" " * iw] * h)[: h - 3]
    return ["╭" + "─" * iw + "╮"] + ["│" + row + "│" for row in rows] + ["╰" + "─" * iw + "╯"]


def screen(lang, w, h, selected, first, skip, items, groups):
    t = TEXTS[lang]
    body_h = h - 5  # box top and bottom, header, header line, hints line
    sw = side_width(t, groups) if w >= 120 and not SIDE_HIDDEN else 0  # side menu width
    aw = w - sw - 42  # agenda box width (borders included); the calendar box is 42 wide
    iw = max(aw - 2, 0)  # width inside the agenda box
    n = 1  # number of columns: the agenda is always one column
    colw = (iw - 2 * (n - 1)) // n if iw else 0
    assert iw == 0 or colw * n + 2 * (n - 1) == iw, "pick a width that divides evenly"

    entries = agenda_entries(items)

    def on_day(day):
        """How many items are on `day` (a multi-day item counts on every day it covers)"""
        return sum(1 for it in items if it[0] <= day <= (it[4] or it[0]))

    def item_text(e):
        _, time, title, index, _, _ = e[2]
        d = range_text(e[2])
        rest = order_mark(ORDER[index]) + (time + " " if time else "") + title + AFTER[index]
        # The short-name column: as wide as the widest short name among the items listed in the same month
        month = [SHORT[other[2][3]] for other in entries if (other[0].year, other[0].month) == (e[0].year, e[0].month)]
        # The chosen item (CHOSEN) only gets a background, which these text rows do not show
        s = " " + rjust(d, 5) + " " + short_cells(month, index) + rest
        return ljust(cut(s, colw), colw)

    rule = lambda thick: ("━" * 10 + "┿" + "━" * 29) if thick else ("─" * 10 + "┼" + "─" * 29)
    # Each row: (calendar half, agenda half, year of this row's week (None when there is no date),
    # whether the right border is the scrollbar thumb)
    rows = []
    y, m = first
    hidden = 0  # how many of the previous month's items are not shown below it
    while len(rows) < skip + body_h:
        if rows:
            sym = "━" if m == 1 else "─"
            right = sym * iw
            # The previous month's items do not fit: the right end of the line says how many more
            # (muted, with one cell of line left at the end)
            if hidden:
                label = " " + t["more"](hidden) + " "
                if width(label) + 2 <= iw:
                    right = sym * (iw - width(label) - 1) + label + sym
            rows.append((rule(m == 1), right, None, False))
        weeks = calendar.monthcalendar(y, m)
        month_items = [e for e in entries if (e[0].year, e[0].month) == (y, m)]
        # Rows per column (no height limit, at least the block's rows), and the rows this block really
        # gets: always 6, the most weeks a month touches (fewer weeks: rows without dates at the bottom)
        height = 6
        layout = max(height, -(-len(month_items) // n))
        # How many rows the selected month's agenda is scrolled (may be past the end: blank rows below the
        # last item); other months start from the top
        offset = WINDOW if (y, m) == (selected.year, selected.month) else 0
        # After scrolling, how many items below are still out of view: count every column
        end = offset + height
        hidden = sum(max(0, min(max(len(month_items) - c * layout, 0), layout) - end) for c in range(n))
        # Scrollbar: only when things do not fit; thumb length = height × visible share (at least 1);
        # the thumb touches the bottom when scrolled to the end (or past it)
        if layout > height:
            length = max(1, height * height // layout)
            bar_start = min(offset, layout - height) * (height - length) // (layout - height)
            bar = range(bar_start, bar_start + length)
        else:
            bar = range(0)
        for i in range(height):
            label = ""
            if m == 1 and i == 0:
                label = t["year"](y)
            elif (m == 1 and i == 1) or (m != 1 and i == 0):
                label = t["month"](m)
            if i < len(weeks):
                week = weeks[i]
                # 4 cells a day: blanks, the date right-aligned in cells 2-3, then its dots (a blank with
                # NO_DOTS); one more blank after the week's last day
                def dot_count(d):
                    return 0 if NO_DOTS else on_day(datetime.date(y, m, d))
                days = list("".join(f"{d:>3}" + DOTS[min(dot_count(d), 4)] if d else "    "
                                    for d in week) + " ")
                for k, d in enumerate(week):
                    if d and datetime.date(y, m, d) == selected:
                        start = 4 * k + 3 - len(str(d))
                        days[start - 1] = "["
                        # `]` right after the date when it has no dots, else after its dots
                        days[4 * k + 3 + (1 if dot_count(d) else 0)] = "]"
                day = next(d for d in week if d)
                left = rjust(label, 6) + f"{week_number(datetime.date(y, m, day), selected):>3} " + "│" + "".join(days)
                year = y
            else:
                left = " " * 10 + "│" + " " * 29
                year = None
            cols = []
            for c in range(n):
                k = c * layout + offset + i
                cols.append(item_text(month_items[k]) if k < len(month_items) else " " * colw)
            right = "  ".join(cols) if iw else ""
            rows.append((left, right, year, i in bar))
        y, m = (y + 1, 1) if m == 12 else (y, m + 1)
    visible = rows[skip:skip + body_h]
    # The top-left corner always shows the year of the top week on screen
    month_header = t["year"](next(year for _, _, year, _ in visible if year is not None))
    header_left = rjust(month_header, 6) + rjust(t["hw"], 4) + "│" + ljust("".join(" " + d + " " for d in header_days(t)), 29)
    # Agenda header: 「重要事項」 on the left, the selected day on the right (one space after it);
    # when narrow the date stays whole and 「重要事項」 is cut, with at least one space between them
    date = t["date"](selected) + " "
    if iw:
        label = cut(t["items"], max(iw - width(date) - 1, 0))
        header_right = label + " " * (iw - width(label) - width(date)) + date
    else:
        header_right = ""
    inner = [(header_left, header_right, False), (rule(False), "─" * iw, False)]
    inner += [(l, r, bar) for l, r, _, bar in visible]

    def framed(left, right, thumb):
        line = "│" + left + "│"
        if aw:
            line += "│" + right + ("┃" if thumb else "│")
        return line

    lines = ["╭" + "─" * 40 + "╮" + ("╭" + "─" * iw + "╮" if aw else "")]
    lines += [framed(l, r, b) for l, r, b in inner]
    lines.append("╰" + "─" * 40 + "╯" + ("╰" + "─" * iw + "╯" if aw else ""))
    if sw:
        lines = [side + line for side, line in zip(side_lines(t, h, groups), lines)]
    # Hints line (has `s` whether wide or narrow)
    lines.append(t["hints"])
    # Lines wider than the screen (e.g. the hints line on a narrow screen) get cut
    return [ljust(cut(line, w), w) for line in lines]


class Canvas:
    """A cell-by-cell canvas: a wide character takes 2 cells and the second one holds None
    (skipped when printed, like `text_rows` in the Rust tests)"""

    def __init__(self, w, h):
        self.w = w
        self.rows = [[" "] * w for _ in range(h)]

    def put(self, x, y, s, limit=None):
        """Write s rightward from (x, y), up to cell x + limit
        (a wide character that does not fit is not written at all)"""
        end = min(self.w, x + (limit if limit is not None else self.w))
        if not 0 <= y < len(self.rows):
            return  # below the canvas (the part-week at the bottom of layout 2 is cut off)
        for c in s:
            cw = width(c)
            if x + cw > end:
                break
            self.rows[y][x] = c
            if cw == 2:
                self.rows[y][x + 1] = None
            x += cw

    def line(self, y):
        return "".join(c for c in self.rows[y] if c is not None)


def month_screen(lang, w, h, selected, top, items, groups):
    """Layout 2: side menu (only when wide enough) + month grid (6 rows, a whole week each) + hints line"""
    t = TEXTS[lang]
    sw = side_width(t, groups) if w >= 120 and not SIDE_HIDDEN else 0
    iw, ih = w - sw - 2, h - 3  # width and height inside the month grid box (minus the box and hints line)
    # Room taken by grid lines: with grid lines, 1 cell each between columns, under the header and
    # between weeks; without them 0 (the cells touch)
    gap = 0 if NO_GRID else 1
    # Columns: the week-number column is 5 cells; the days share the rest (minus the 7 vertical lines)
    # evenly, and the leftover cells go one per column starting from the first
    days_w = iw - 5 - 7 * gap
    widths = [5] + [days_w // 7 + (1 if k < days_w % 7 else 0) for k in range(7)]
    xs = [0]
    for k in range(1, 8):
        xs.append(xs[k - 1] + widths[k - 1] + gap)
    lines_x = [xs[k] + widths[k] for k in range(7)] if gap else []  # vertical lines: right of each column
                                                                    # (right of the last is the outer border)
    # The 6 weeks, and after them in the rows left over as many more as start above the bottom border (the
    # line before them, if any, and their first row fit), the last one cut off
    starts = [top + datetime.timedelta(weeks=i) for i in range(20)]  # each week's first day
    # A month's edge between week i and week i + 1: some day and the same weekday a week later are in
    # different months
    day_of = lambda i, k: starts[i] + datetime.timedelta(days=k)
    new_month = lambda a, b: (a.year, a.month) != (b.year, b.month)
    edge_after = [any(new_month(day_of(i, k), day_of(i + 1, k)) for k in range(7)) for i in range(19)]
    # The rows between weeks: with grid lines a line between every two weeks; without, only where a month
    # ends (its edge goes there)
    week_gaps = [1 if gap or edge_after[i] else 0 for i in range(19)]
    wh = (ih - 1 - gap - sum(week_gaps[:5])) // 6  # rows per week (leftover rows stay at the bottom;
                                                   # vertical lines still run down to the bottom border)
    week_y = lambda i: 1 + gap + i * wh + sum(week_gaps[:i])
    weeks = 6
    while wh > 0 and week_y(weeks) < ih:
        weeks += 1
    last = weeks - 1  # the last week drawn: the rows left below it belong to it
    c = Canvas(iw, ih)
    left, right = ["│"] * ih, ["│"] * ih  # left and right outer border of each row
    bottom_border = ["─"] * iw
    # Each stretch of grid line is thick where it lies between two years (Dec 31 | Jan 1); only the
    # characters are checked here, the colors (faint / border color at a month's edge) are not
    thick = lambda a, b: a.year != b.year
    # Vertical line j (0: right of the week-number column, never thick; j: between day j-1 and day j)
    v_thick = lambda i, j: j > 0 and thick(day_of(i, j - 1), day_of(i, j))
    # Horizontal stretch under column k (0: the week-number column, same as the first day) of week i
    h_thick = lambda i, k: thick(day_of(i, max(k, 1) - 1), day_of(i + 1, max(k, 1) - 1))
    if gap:
        for j, x in enumerate(lines_x):
            for i in range(weeks):
                to = ih if i == last else week_y(i) + wh
                for y in range(week_y(i), to):
                    c.rows[y][x] = "┃" if v_thick(i, j) else "│"
            bottom_border[x] = box(up=v_thick(last, j), left=False, right=False)
        c.rows[1] = ["─"] * iw
        for j, x in enumerate(lines_x):
            c.rows[1][x] = box(down=v_thick(0, j), left=False, right=False)
        left[1], right[1] = "├", "┤"
        for i in range(last):
            y = week_y(i) + wh
            for k in range(8):
                for x in range(xs[k], xs[k] + widths[k]):
                    c.rows[y][x] = "━" if h_thick(i, k) else "─"
            for j, x in enumerate(lines_x):
                c.rows[y][x] = box(up=v_thick(i, j), down=v_thick(i + 1, j), left=h_thick(i, j),
                                   right=h_thick(i, j + 1))
            left[y] = box(up=False, down=False, right=h_thick(i, 0))
            right[y] = box(up=False, down=False, left=h_thick(i, 7))
    # Header: 「  週 」, and each day's name at the left edge of its column
    c.put(0, 0, " " + t["hw"], 5)
    for k, name in enumerate(header_days(t)):
        c.put(xs[k + 1], 0, " " + name, widths[k + 1])
    month = (selected.year, selected.month)
    for i, start in enumerate(starts[:weeks]):
        days = [start + datetime.timedelta(days=k) for k in range(7)]
        # Week number: from a day of that week in the selected month; if there is none, from its first day
        numbered = next((d for d in days if (d.year, d.month) == month), start)
        c.put(0, week_y(i), f" {week_number(numbered, selected):>3} ", 5)
        # The week with a 1st: its month on the next line of the week-number column, in January the year
        # on the line after; right-aligned like the week numbers (ending in the 4th cell) when 3 cells or less
        firsts = [d for d in days if d.day == 1]
        if firsts:
            labels = [t["month"](firsts[0].month)] + ([str(firsts[0].year)] if firsts[0].month == 1 else [])
            for r, label in enumerate(labels[:max(wh - 1, 0)]):
                c.put(0, week_y(i) + 1 + r, " " + rjust(label, 3), 5)
        week_cells = []  # the lines of each of this row's 7 cells
        # Items on each day of the row (a multi-day item on each of its days): the ones with a place on the day
        # (`order:N`) first, then events, then in-progress ones, then
        # by start day and time (items are already sorted that way; sorted() keeps that order among equals)
        day_items = [sorted((it for it in items if it[0] <= d <= (it[4] or it[0])), key=lambda it: (order_key(it[3]), not it[5]))
                     for d in days]
        # Multi-day items get one line each for the whole row: [item, line, first column, last column];
        # going from the first day, the first one met gets the topmost line that is free on all its days
        bars = []
        for k in range(7):
            for it in day_items[k]:
                if not it[4] or any(b[0] is it for b in bars):
                    continue
                last = k
                while last + 1 < 7 and any(x is it for x in day_items[last + 1]):
                    last += 1
                lane = 0
                while any(b[1] == lane and b[2] <= last and k <= b[3] for b in bars):
                    lane += 1
                bars.append([it, lane, k, last])
        # Each day's lines under the date: its bars on their lines, one-day items filling the free lines
        # from the top, then below (None = a free line)
        slots = []
        for k in range(7):
            day = []
            for it, lane, first_k, last_k in bars:
                if first_k <= k <= last_k:
                    day += [None] * (lane + 1 - len(day))
                    day[lane] = ("bar", it)
            for it in day_items[k]:
                if it[4]:
                    continue
                if None in day:
                    day[day.index(None)] = ("item", it)
                else:
                    day.append(("item", it))
            slots.append(day)
        shown_by_day = []
        for k, d in enumerate(days):
            # The selected day has no brackets; its cell gets a background instead (colors are not checked here)
            first = " " + str(d.day) + " " + (t["month"](d.month) if d.day == 1 else "")
            count = len([s for s in slots[k] if s])
            if wh <= 1:
                # The cell has only 1 line: draw dots after the date (one per item, at most 4)
                cell = [first + ["", "⠂", "⠒", "⠖", "⠶"][min(count, 4)]]
                shown = 0
            else:
                # List them all if they fit; if not, list one fewer and put +N on the last line (free lines
                # do not count); a bar's line stays empty here, the bar is drawn over it below
                shown = len(slots[k]) if len(slots[k]) <= wh - 1 else wh - 2
                cell = [first]
                for s in slots[k][:shown]:
                    if s and s[0] == "item":
                        _, time, title, index, _, in_progress = s[1]
                        # An in-progress item's time is left out: its 🚧 already takes most of the cell
                        cell.append(" " + order_mark(ORDER[index]) + (time + " " if time and not in_progress else "") + title)
                    else:
                        cell.append("")
                if shown < len(slots[k]):
                    hidden = [s[1] for s in slots[k][shown:] if s]
                    listed = [s[1] for s in slots[k] if s]
                    # The selected day's chosen item (CHOSEN) is one of those: its line instead of +N
                    pick = listed[CHOSEN] if CHOSEN is not None and d == selected else None
                    if pick is not None and pick in hidden:
                        _, time, title, index, _, in_progress = pick
                        cell.append(" " + order_mark(ORDER[index]) + (time + " " if time and not in_progress else "") + title)
                    else:
                        cell.append(f" +{len(hidden)}")
            week_cells.append(cell)
            shown_by_day.append(shown)
        # Except on the first line, text may run right into the next cell as long as that whole cell is
        # empty: nothing that day, only its date (all the way to a day with something, even on another
        # line, the selected day's cell, a new month, or the end of the row). The selected day's own text only needs
        # the next cell to have nothing on that line (it may have things above it)
        for k, cell in enumerate(week_cells):
            for r, text in enumerate(cell):
                end = k
                most = r if days[k] == selected else 1  # how many lines the next cell may have
                while (r > 0 and end + 1 < 7 and len(week_cells[end + 1]) <= most
                       and days[end + 1] != selected and days[end + 1].month == days[k].month):
                    end += 1
                c.put(xs[k + 1], week_y(i) + r, text, xs[end + 1] + widths[end + 1] - xs[k + 1])
        # Bars, over the cells: one band per run of days in one month that show the bar's line, from the
        # run's first cell to its last (over the grid lines between, which disappear), the title written once
        # at the start; the time only where the item really starts
        for it, lane, first_k, last_k in bars:
            k = first_k
            while k <= last_k:
                if lane >= shown_by_day[k]:
                    k += 1
                    continue
                run = k
                while k < last_k and lane < shown_by_day[k + 1] and days[k + 1].month == days[run].month:
                    k += 1
                x, y = xs[run + 1], week_y(i) + 1 + lane
                band = xs[k + 1] + widths[k + 1] - x
                c.put(x, y, " " * band)
                _, time, title, index, _, _ = it
                starts = run == first_k and it[0] == days[run]
                c.put(x, y, " " + order_mark(ORDER[index]) + (time + " " if time and starts else "") + title, band)
                k += 1
    # Without grid lines: only a month's edge, drawn over the cells: the vertical stretch between the last
    # day and the 1st in the first column of the 1st's cell, the horizontal ones on the row between the
    # two weeks, corners where they meet
    v_edge = lambda i, j: j > 0 and new_month(day_of(i, j - 1), day_of(i, j))
    h_edge = lambda i, k: new_month(day_of(i, max(k, 1) - 1), day_of(i + 1, max(k, 1) - 1))
    if not gap:
        for i in range(weeks):
            for j in range(1, 7):
                if v_edge(i, j):
                    to = ih if i == last else week_y(i) + wh
                    for y in range(week_y(i), to):
                        c.rows[y][xs[j + 1]] = "┃" if v_thick(i, j) else "│"
                    if i == last:
                        bottom_border[xs[j + 1]] = box(up=v_thick(i, j), left=False, right=False)
        for i in range(last):
            if not edge_after[i]:
                continue
            y = week_y(i) + wh
            for k in range(8):
                if h_edge(i, k):
                    for x in range(xs[k], xs[k] + widths[k]):
                        c.rows[y][x] = "━" if h_thick(i, k) else "─"
            arm = lambda present, heavy: heavy if present else None
            for j in range(1, 7):
                if v_edge(i, j) or v_edge(i + 1, j):
                    c.rows[y][xs[j + 1]] = box(up=arm(v_edge(i, j), v_thick(i, j)),
                                               down=arm(v_edge(i + 1, j), v_thick(i + 1, j)),
                                               left=arm(h_edge(i, j), h_thick(i, j)),
                                               right=arm(h_edge(i, j + 1), h_thick(i, j + 1)))
            if h_edge(i, 0):
                left[y] = box(up=False, down=False, right=h_thick(i, 0))
            if h_edge(i, 7):
                right[y] = box(up=False, down=False, left=h_thick(i, 7))
    # Outer border: the selected day in the middle of the top border (an odd leftover cell goes to the right);
    # vertical lines meet the bottom border as ┴
    title = " " + t["date"](selected) + " "
    top_border = Canvas(iw, 1)
    top_border.rows[0] = ["─"] * iw
    top_border.put((iw - width(title)) // 2, 0, title)
    lines = ["╭" + top_border.line(0) + "╮"]
    lines += [left[y] + c.line(y) + right[y] for y in range(ih)]
    lines.append("╰" + "".join(bottom_border) + "╯")
    if sw:
        lines = [side + line for side, line in zip(side_lines(t, h, groups), lines)]
    lines.append(t["hints"])
    return [ljust(cut(line, w), w) for line in lines]


def even_split(total, parts):
    """`total` cells in `parts` pieces as even as can be, the first ones one bigger: [(start, length)]"""
    lengths = [total // parts + (1 if k < total % parts else 0) for k in range(parts)]
    return [(sum(lengths[:k]), lengths[k]) for k in range(parts)]


def week_screen(lang, w, h, first, selected, items, groups):
    """The week view: side menu (only when wide enough) + 4 rows of 2 boxes, the 7 days from `first` row by
    row (left, then right) and the small calendar in the 8th + hints line. A box: its date on the top border
    after 「─ 」 (and 「今天」 on today's), then one line per item 「 ◌ 10/16~18 09:00 title」 (the short name of
    its calendar after the check box when a calendar of that day's items has one, see `short_cells`) cut one cell
    before the right border; when they do not fit, the last line says how many more, right-aligned"""
    t = TEXTS[lang]
    sw = side_width(t, groups) if w >= 120 and not SIDE_HIDDEN else 0
    mw, mh = w - sw, h - 1
    rows, columns = even_split(mh, 4), even_split(mw, 2)
    canvas = [[" "] * mw for _ in range(mh)]

    def put(x, y, text):
        for c in text:
            canvas[y][x] = c
            if width(c) == 2:
                canvas[y][x + 1] = ""
                x += 2
            else:
                x += 1

    for k in range(7):
        day = first + datetime.timedelta(days=k)
        (y, bh), (x, bw) = rows[k // 2], columns[k % 2]
        iw, ih = bw - 2, bh - 2
        title = "─" + f" {t['day_title'](day)} " + (f"{t['today']} " if day == TODAY else "")
        title = cut(title, iw)
        put(x, y, "╭" + title + "─" * (iw - width(title)) + "╮")
        for r in range(1, bh - 1):
            put(x, y + r, "│" + " " * iw + "│")
        put(x, y + bh - 1, "╰" + "─" * iw + "╯")
        if ih <= 0:
            continue
        # The items with a place on the day (`order:N`) first, then events, then in-progress ones, then by start
        # day and time (sorted() keeps the file's order among equals)
        on_day = sorted((it for it in items if it[0] <= day <= (it[4] or it[0])), key=lambda it: (order_key(it[3]), not it[5]))
        n = len(on_day)
        # The selected day's items have the keyboard (CHOSEN): its box starts at item CELL_TOP; a note line on
        # top when scrolled, one at the bottom when the rest still does not fit (none with under 3 lines)
        keyboard = CHOSEN is not None and day == selected
        top = CELL_TOP if keyboard else 0
        notes = 2 if not keyboard or ih >= 3 else 0  # 0 = no note lines at all
        if n <= ih:
            listed, above, below = on_day, False, False
        elif not notes:
            listed, above, below = on_day[top:top + ih], False, False
        elif top == 0:
            listed, above, below = on_day[:ih - 1], False, True
        elif n - top <= ih - 1:
            listed, above, below = on_day[top:], True, False
        else:
            listed, above, below = on_day[top:top + ih - 2], True, True
        if above:
            put(x + 1, y + 1, rjust(cut(t["day_above"](top), iw - 1), iw - 1))
        for r, it in enumerate(listed):
            # The short-name column: as wide as the widest short name among that day's items
            short = short_cells([SHORT[other[3]] for other in on_day], it[3])
            line = (" " + MARKERS[it[3]] + short + (range_text(it) + " " if it[4] else "") + order_mark(ORDER[it[3]])
                    + (it[1] + " " if it[1] else "") + it[2] + AFTER[it[3]])
            put(x + 1, y + 1 + r + above, cut(line, iw - 1))
        if below:
            rest = n - top - len(listed)
            # While items have the keyboard (CHOSEN), Enter edits: every box says how many are below instead
            more = t["day_below"](rest) if CHOSEN is not None else t["day_more"](rest)
            put(x + 1, y + ih, rjust(cut(more, iw - 1), iw - 1))
    # The 8th box: a small calendar like layout 1's, laid out at 40 cells and cut to the box: the header
    # (the first day's year), then the weeks one after another from the week of `first`, a month's name on
    # the top week and on the week with its 1st (no breaks between months)
    (y, bh), (x, bw) = rows[3], columns[1]
    iw, ih = bw - 2, bh - 2
    put(x, y, "╭" + "─" * iw + "╮")
    for r in range(1, bh - 1):
        put(x, y + r, "│" + " " * iw + "│")
    put(x, y + bh - 1, "╰" + "─" * iw + "╯")
    on_day = lambda d: 0 if NO_DOTS else sum(1 for it in items if it[0] <= d <= (it[4] or it[0]))
    cal = [rjust(t["year"](first.year), 6) + rjust(t["hw"], 4) + "│" + ljust("".join(" " + d + " " for d in header_days(t)), 29)]
    top = week_start(first)
    for k in range(max(ih - 1, 0)):
        days = [top + datetime.timedelta(days=7 * k + j) for j in range(7)]
        firsts = [d for d in days if d.day == 1]
        label = t["month"](firsts[0].month) if firsts else (t["month"](first.month) if k == 0 else "")
        new_year = [d for d in days if (d.month, d.day) == (1, 1)]
        number = week_number(new_year[0] if new_year else days[0], selected)
        cells = list("".join(f"{d.day:>3}" + DOTS[min(on_day(d), 4)] for d in days) + " ")
        for j, d in enumerate(days):
            if d == selected:
                cells[4 * j + 3 - len(str(d.day)) - 1] = "["
                cells[4 * j + 3 + (1 if on_day(d) else 0)] = "]"
        cal.append(rjust(label, 6) + f"{number:>3} " + "│" + "".join(cells))
    for r, line in enumerate(cal[:ih]):
        put(x + 1, y + 1 + r, cut(line, iw))
    lines = ["".join(row) for row in canvas]
    if sw:
        lines = [side + line for side, line in zip(side_lines(t, h, groups), lines)]
    lines.append(t["hints"])
    return [ljust(cut(line, w), w) for line in lines]


def read_tree(text):
    """For the tasks page: read every item in the whole file (items without a date too); a separate,
    simple parser. Returns ([dict(line, text, indent, depth, parent, task, done, in_progress, title, date, end, time,
    group, after)]
    (in file order), mistakes [(line number, "date" / "time" / "range", the word)])"""
    items, stack, group, in_code, mistakes = [], [], None, False, []
    body = with_body(text)
    for n, raw in enumerate(text.splitlines(), start=1):
        stripped = raw.lstrip()
        if stripped.startswith("```") or stripped.startswith("~~~"):
            in_code = not in_code
            continue
        if in_code:
            continue
        heading = re.match(r"(#{1,6}) (.*)", raw)
        if heading:
            name = " ".join(w for w in heading.group(2).split() if w != "type:holiday")
            group, stack = (name, len(heading.group(1))), []
            continue
        if not stripped.startswith("- "):
            continue
        indent = sum(4 if c == "\t" else 1 for c in raw[: len(raw) - len(stripped)])
        rest = stripped[2:]
        box = re.match(r"\[([ xX/])\](?: |$)", rest)
        task = box is not None
        done = task and box.group(1) in "xX"
        in_progress = task and box.group(1) == "/"
        if task:
            rest = rest[3:]
        # Take out the first valid date (or range) and the time right after it, and the `key:value` fields; the
        # rest is the title. A ^id at the end of the line does not count either
        words, date, end, time = rest.split(), None, None, None
        out, i = [], 0
        while i < len(words):
            w = words[i]
            if FIELD.fullmatch(w):
                # A field; a field's date takes the time right after it too
                if (re.fullmatch(r"[a-z][a-z0-9_-]+:\d{4}-\d{2}-\d{2}", w) and i + 1 < len(words)
                        and re.fullmatch(r"\d\d:\d\d", words[i + 1])):
                    i += 1
                i += 1
                continue
            m = re.fullmatch(r"@(\d{4}-\d{2}-\d{2})(?:\.\.(\d{4}-\d{2}-\d{2}))?", w)
            if m and date is None:
                try:
                    first = datetime.date.fromisoformat(m.group(1))
                    last = datetime.date.fromisoformat(m.group(2)) if m.group(2) else first
                    ok = last >= first
                    if not ok:
                        mistakes.append((n, "range", w))
                except ValueError:
                    ok = False
                    mistakes.append((n, "date", w))
                if ok:
                    date, end = first, (last if last > first else None)
                    # A word right after the date that looks like a time: if that time exists it is the time;
                    # if not, it stays as text and a mistake is recorded
                    if i + 1 < len(words) and re.fullmatch(r"\d\d:\d\d", words[i + 1]):
                        if int(words[i + 1][:2]) < 24 and int(words[i + 1][3:]) < 60:
                            time = words[i + 1]
                            i += 1
                        else:
                            mistakes.append((n, "time", words[i + 1]))
                    i += 1
                    continue
            out.append(w)
            i += 1
        if out and re.fullmatch(r"\^[A-Za-z0-9-]+", out[-1]):
            out.pop()
        out = drop_priority(" ".join(out)).split()
        while stack and stack[-1][0] >= indent:
            stack.pop()
        parent = stack[-1][1] if stack else None
        items.append(dict(line=n, text=raw.strip(), indent=indent, depth=len(stack), parent=parent, task=task,
                          done=done, in_progress=in_progress,
                          title=(IN_PROGRESS if in_progress else "") + " ".join(out), date=date, end=end, time=time,
                          group=group, after=after_title(rest.split(), n - 1 in body)))
        stack.append((indent, len(items) - 1))
    return items, mistakes


def wrap(text, n):
    """Lines of at most n cells (at least one character each): a line breaks at spaces (which are dropped), before
    or after a wide character, and inside a word only when that word alone is wider than a line (it then starts
    on a new line); a continuation line does not start with spaces"""
    n = max(n, 1)
    # Tokens: runs of spaces, single wide characters, runs of other characters (a word)
    tokens = re.findall(r" +|[^ ]", text)
    merged = []
    for tok in tokens:
        if merged and tok != " " * len(tok) and width(tok) == 1 and merged[-1][-1] != " " and width(merged[-1][-1]) == 1:
            merged[-1] += tok
        else:
            merged.append(tok)
    lines = [""]
    for tok in merged:
        if tok.startswith(" "):
            if width(lines[-1] + tok) <= n:
                if lines[-1] or len(lines) == 1:
                    lines[-1] += tok
            else:
                lines.append("")
            continue
        if width(lines[-1] + tok) <= n:
            lines[-1] += tok
            continue
        if lines[-1].strip():
            lines[-1] = lines[-1].rstrip(" ")
            lines.append("")
        for c in tok:
            if lines[-1] and width(lines[-1] + c) > n:
                lines.append("")
            lines[-1] += c
    return [line.rstrip(" ") for line in lines]


def tasks_screen(lang, w, h, text, groups):
    """Tasks page: side menu (only when wide enough) + tasks box (header, each row of the tree, and at the
    bottom the original text of the chosen line)"""
    t = TEXTS[lang]
    items, mistakes = read_tree(text)
    hidden = {groups[i][0] for i in HIDDEN}

    def ancestors(k):
        # k, its parent, its parent's parent, ...
        while k is not None:
            yield k
            k = items[k]["parent"]

    def past(k):
        # An event whose last day is before today (an undated one never is), with no open task anywhere
        # under it
        it = items[k]
        if it["task"] or it["date"] is None or (it["end"] or it["date"]) >= TODAY:
            return False
        return not any(o["task"] and not o["done"] and k in ancestors(o["parent"]) for o in items)

    def gone(k):
        # Not listed: it, or an item it is under, is a past event
        return any(past(a) for a in ancestors(k))
    paths, heading_lines = calendar_paths(text)
    expanded = {int(n) for n in os.environ.get("EXPANDED", "").split(",") if n}
    collapsed = {tuple(p.split(" > ")) for p in os.environ.get("COLLAPSED", "").split(",") if p}

    def inside_count(own):
        # After a collapsed calendar's name: its top-level items and those of every calendar inside it,
        # dated or not, not in an unchecked calendar
        return sum(1 for k, it in enumerate(items) if it["parent"] is None and paths[it["line"]]
                   and paths[it["line"]][:len(own)] == own and not is_hidden(paths[it["line"]], hidden)
                   and not gone(k))
    # Calendars with anything inside: every calendar an item is in or inside, every calendar another one is
    # inside
    filled = set()
    for inner in [paths[it["line"]] for it in items] + [paths[n][:-1] for n in heading_lines]:
        if inner:
            filled.update(inner[:k] for k in range(1, len(inner) + 1))

    def collapsed_away(path):
        # What is in calendar `path` is hidden: it, or a calendar it is inside, is collapsed
        return any(path[:k] in collapsed for k in range(1, len(path) + 1))
    sw = side_width(t, groups) if w >= 120 and not SIDE_HIDDEN else 0
    iw, ih = w - sw - 2, h - 3
    body_h = ih - 4

    def visible(k):
        # Visible only when every level above it is expanded
        p = items[k]["parent"]
        while p is not None:
            if items[p]["line"] not in expanded:
                return False
            p = items[p]["parent"]
        return True

    # Calendars are a tree, like the side menu: a heading is indented 2 cells per calendar it is inside,
    # and so are its items (on top of their own subtask indent)
    rows, shown, last = [], (), object()

    def heading(path):
        # A calendar's heading row; first, the calendars it is inside get theirs, except those already right
        # above (the last heading listed was inside them too). No path = 「未分組」
        nonlocal shown
        if path is None:
            rows.append(("heading", None, 0, ()))
            shown = ()
            return
        keep = 0
        while keep < len(path) - 1 and keep < len(shown) and path[keep] == shown[keep]:
            keep += 1
        for depth in range(keep, len(path)):
            # Inside a collapsed calendar: no row
            if not collapsed_away(path[:depth]):
                rows.append(("heading", path[depth], depth, path[:depth + 1]))
        shown = path

    # Every heading line and every item, in file order: each heading of a checked calendar gets its row (one
    # with no items too); an item whose calendar has no heading row yet (before any heading) gets one first
    events = sorted([(n, -1) for n in heading_lines] + [(it["line"], k) for k, it in enumerate(items)])
    for n, k in events:
        path = paths[n]
        if k < 0:
            if not is_hidden(path, hidden):
                heading(path)
                last = path
            continue
        if is_hidden(path, hidden) or not visible(k) or gone(k) or (path and collapsed_away(path)):
            continue
        if path != last:
            heading(path)
            last = path
        rows.append(("item", k))
    item_rows = [r for r, row in enumerate(rows) if row[0] == "item"]
    chosen_line = int(os.environ["CHOSEN_LINE"]) if "CHOSEN_LINE" in os.environ else None
    cursor = next((r for r in item_rows if items[rows[r][1]]["line"] == chosen_line), item_rows[0] if item_rows else None)

    def date_label(it):
        # Text of the date column on the right; dates not in 2026 get the year in front
        if not it["date"]:
            return ""
        d = range_text((it["date"], None, None, None, it["end"]))
        return d if it["date"].year == 2026 else f"{it['date'].year}/" + d

    # Widths of the two right columns: date column = the longest date among the listed items;
    # time column = 6 if any item has a time, else 0
    listed = [items[row[1]] for row in rows if row[0] == "item"]
    date_w = max((width(date_label(it)) for it in listed), default=0)
    time_w = 6 if any(it["time"] for it in listed) else 0

    def item_lines(k):
        # An item's lines: the prefix and the title (with the subtask count) wrapped in the room left of the
        # date and time columns; the date and time only on the first line
        it = items[k]
        children = [c for c in items if c["parent"] == k]
        marker = " " if not children else ("▾" if it["line"] in expanded else "▸")
        # A task's check box (✓ once done; in progress stays ◌, its title has 🚧), an event's dot
        check = (BOX_ON if it["done"] else BOX_OFF) if it["task"] else "∙ "
        # One level under the calendar's heading, plus the calendars it is inside, plus its subtask depth
        levels = 1 + (len(paths[it["line"]]) - 1 if paths[it["line"]] else 0) + it["depth"]
        prefix = " " + "  " * levels + marker + " " + check
        text = it["title"] + it["after"]
        subtasks = [c for c in children if c["task"]]
        if subtasks:
            text += f"  {sum(c['done'] for c in subtasks)}/{len(subtasks)}"
        right = ""
        if it["date"]:
            time = " " + it["time"] if it["time"] else ""
            right = rjust(date_label(it), date_w) + ljust(time, time_w) + " "
        parts = wrap(text, iw - width(right) - 1 - width(prefix))
        first = prefix + parts[0]
        out = [first + " " * (iw - width(first) - width(right)) + right]
        out += [ljust(" " * width(prefix) + part, iw) for part in parts[1:]]
        return out

    # Every row's lines; the chosen item's lines stay on screen with up to 2 lines above and below (fewer when
    # the item is tall), scrolling down only as far as needed and never past the end
    row_lines = []
    for row in rows:
        if row[0] == "heading":
            _, name, depth, own = row
            # `▾` before a calendar's name, `▸` when collapsed (then how many items are inside); a blank for
            # 「未分組」 and for a calendar with nothing inside
            shut = own in filled and own in collapsed
            marker = " " if own not in filled else ("▸" if shut else "▾")
            label = t["ungrouped"] if name is None else name
            if shut:
                label += f"  {inside_count(own)}"
            row_lines.append([ljust(cut(" " + "  " * depth + marker + " " + label, iw), iw)])
        else:
            row_lines.append(item_lines(row[1]))
    all_lines = [line for lines in row_lines for line in lines]
    top = 0
    if cursor is not None:
        first = sum(len(lines) for lines in row_lines[:cursor])
        last = first + len(row_lines[cursor]) - 1
        margin = max(0, min(2, (body_h - (last - first + 1)) // 2))
        if last + margin >= top + body_h:
            top = last + margin + 1 - body_h
        if first - margin < top:
            top = first - margin
        top = max(0, min(top, len(all_lines) - body_h))
    body = all_lines[top:top + body_h]
    body += [" " * iw] * (body_h - len(body))
    detail = ""
    if cursor is not None:
        it = items[rows[cursor][1]]
        wrong = [m for m in mistakes if m[0] == it["line"]]
        detail = t["mistake"](*wrong[0]) if wrong else t["detail"](it["line"], it["text"])
    # Header: 「任務」 on the left, the number of mistakes on the right (if there are any)
    header = t["tasks"]
    if mistakes:
        count = t["mistakes"](len(mistakes))
        header = header + " " * (iw - width(header) - width(count)) + count
    inner = [ljust(header, iw), "─" * iw] + body + ["─" * iw, ljust(cut(detail, iw), iw)]
    lines = ["╭" + "─" * iw + "╮"] + ["│" + row + "│" for row in inner] + ["╰" + "─" * iw + "╯"]
    if sw:
        lines = [side + line for side, line in zip(side_lines(t, h, groups), lines)]
    lines.append(t["hints_tasks"])
    return [ljust(cut(line, w), w) for line in lines]


def month_top(selected, given):
    """The first day of the top week: the given day's week if any; if not given, the week with the selected
    month's 1st. If the selected week is not within these 6 weeks, scroll just enough to show it"""
    week = datetime.timedelta(weeks=1)
    top = week_start(datetime.date.fromisoformat(given) if given else selected.replace(day=1))
    row = week_start(selected)
    if CENTER:
        # Centered: the selected week is row 3 of the 6 (2 weeks above it)
        return row - 2 * week
    if row < top:
        top = row
    elif row > top + 5 * week:
        top = row - 5 * week
    return top


lang, w, h = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
selected = datetime.date.fromisoformat(sys.argv[4])
text = sys.stdin.read()
groups = read_groups(text)
ARCHIVED = archived_calendars(text)
if "HIDDEN" not in os.environ:
    HIDDEN = {i for i, (path, _) in enumerate(groups) if path in ARCHIVED}
# The top row is the tab bar; the rest of the screen is drawn one row shorter below it
shown = {"2": 2, "3": 3, "4": 4}.get(os.environ.get("LAYOUT"), 1)
h -= 1
if os.environ.get("LAYOUT") == "3":
    out = tasks_screen(lang, w, h, text, groups)
elif os.environ.get("LAYOUT") == "4":
    items = read_items(text, {groups[i][0] for i in HIDDEN})
    first = datetime.date.fromisoformat(sys.argv[5]) if len(sys.argv) > 5 else selected
    out = week_screen(lang, w, h, first, selected, items, groups)
elif os.environ.get("LAYOUT") == "2":
    items = read_items(text, {groups[i][0] for i in HIDDEN})
    top = month_top(selected, sys.argv[5] if len(sys.argv) > 5 else None)
    out = month_screen(lang, w, h, selected, top, items, groups)
else:
    items = read_items(text, {groups[i][0] for i in HIDDEN})
    if len(sys.argv) > 6:
        first = tuple(int(part) for part in sys.argv[5].split("-"))
        skip = int(sys.argv[6])
    else:
        first, skip = (selected.year, selected.month), 0
    out = screen(lang, w, h, selected, first, skip, items, groups)
out = [tab_row(lang, w, shown)] + out
for line in out:
    assert width(line) == w, (width(line), line)
    # The no-break space after a check box is written as `\u{a0}`, so the Rust test shows where it is
    print(f'            "{line.rstrip()}",'.replace("\u00a0", "\\u{a0}"))
