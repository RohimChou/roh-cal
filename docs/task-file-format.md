# Task file format (spec v0.9)
One plain-text file, **one item per line**, written with Markdown list syntax; the lines indented deeper right below an item (that are not items themselves) are its notes, its **body**. An item with a checkbox is a **task** you check off; one without is an **event** (a meeting, a holiday, a release date) that is simply over once its day has passed. The file is meant to be hand-edited in any editor, diffed in git and searched with `grep`; roh-cal reads it and writes it back (see [Writing](#writing)).

```markdown
# Payments API
- [ ] Estimate the v2.3 tickets @2026-10-12
- [ ] Follow up with Sarah on the retry policy !! @2026-10-12 14:00
- [ ] Build the refund API owner:Sam created:2026-10-01 09:12 !! @2026-10-14
      Refunds go through the ledger service, not the payments table.
      ref: mail "Refund flow v2" from Sarah
- [x] Fix duplicate rows in the CSV export @2026-10-06
  - [x] Found the cause: the query was missing a DISTINCT
- Code freeze @2026-10-19

# Personal
- [ ] Pay the credit card bill @2026-10-25
- Dentist appointment @2026-10-14 10:30
- [ ] Organize the bookshelf

# US holidays type:holiday
- Thanksgiving break @2026-11-26..2026-11-29

Notes, blank lines and anything else stay untouched.
```

A longer example: [`testdata/tasks.md`](../testdata/tasks.md).

## Rules
| # | Line | Meaning |
| :- | :- | :- |
| 1 | `- [ ] text` / `- [/] text` / `- [x] text` | **Task**, open / in progress / done (`[X]` also counts as done). `[/]` is the "in progress" of Obsidian's Tasks plugin and many themes, not standard Markdown; roh-cal draws its title in bold with 🚧 in front and lists it before the day's other tasks (the calendar views, after the numbered items of rule 7b and the events of rule 2; the tasks page keeps file order) |
| 2 | `- text` (no checkbox) | **Event**: an appointment, a holiday, a milestone. It cannot be checked off; once its day has passed it is over (shown grayed out, not crossed out). roh-cal's calendar views list a day's events before its tasks (after the numbered items of rule 7b) |
| 3 | `@YYYY-MM-DD` or `@YYYY-MM-DD HH:MM` anywhere in an item | The day (and 24-hour time) the item appears on the calendar. No date → the item is **unscheduled** |
| 3b | `@YYYY-MM-DD..YYYY-MM-DD` (optionally followed by `HH:MM`) | A **multi-day** item, from the first date to the last, both included (a trip, a training course). The time is the start time on the first day |
| 4 | `# Name` (any heading level) | Starts a **group** (project, calendar); applies to the items below until the next heading. A heading with no items under it is still a group (an empty calendar). Groups **nest by heading level**: a heading is inside the nearest heading above it with fewer `#` (`# Payments API` → `## Refunds`). A group is its whole path: `Work > SFAP` and `Personal > SFAP` are two groups, while a heading that repeats the same path (`# Work` again further down) continues the same group. Hiding a group hides the groups inside it |
| 4b | `type:holiday` anywhere in a heading | The group is a **holiday calendar**: the days of its items (every day of a multi-day item) are holidays, drawn like a weekend (a day off). The token is not part of the group's name. Write holidays as events (no box), e.g. `- Thanksgiving break @2026-11-26..2026-11-29` |
| 4c | `archived:YYYY-MM-DD` anywhere in a heading | The group is **archived** since that day (a project that is over); so are the groups inside it. roh-cal lists archived groups in their own part at the bottom of the calendar list and starts them hidden; check one to see its items again. The token is not part of the group's name; without a valid date (`archived:yes`) it is plain text |
| 4d | `short:name` anywhere in a heading | The group's **short name** (`## 2026 payments API rewrite short:API`): roh-cal's lists write it in front of the titles of the items right under that heading, so a line says which project it belongs to without the long name. One word (no spaces); roh-cal shows its first 8 cells (4 CJK characters). Only the first counts; a group with several headings needs it in one of them. Groups inside it do not get it. The token is not part of the group's name; `short:` with nothing after it is plain text |
| 5 | An item indented deeper than the previous item | **Child** of that item (subtask) |
| 6 | `!`, `!!` or `!!!` anywhere in an item, as a word of its own | **Priority**: low, medium, high; roh-cal colors the item by it (yellow, orange, red in the default theme) until it is done or over. Only the first counts, and it is removed from the displayed title; `!!!!` or a `!` stuck to a word (`Ship it!`) is plain text. Convention: put it before the date |
| 7 | `key:value` anywhere in an item, as a word of its own | A **field**, e.g. `owner:Sam`, `status:waiting`, `created:2026-10-01 09:12`. Any key counts (see [Fields](#fields)); an item can have several, and the same key more than once. Fields are not part of the displayed title; roh-cal's lists show the first `owner` after it (`[Sam]`). Convention: put them after the title, before the priority and the date |
| 7b | `order:N` in an item (a field, rule 7, whose value is a whole number: `order:1`) | The item's **place on its day**: roh-cal's calendar views list a day's items with a number first, smallest first, then the rest as usual (the same number twice: as usual between those two), and write the number in front of the item's time and title as a badge. The number is only compared with the other items of the same day, so each day has its own 1, 2, 3; a multi-day item's number counts on each of its days. Only the first `order:` counts; one that is not a whole number (only digits: not `order:soon`, `order:-1`) is an ordinary field. The tasks page keeps file order |
| 8 | Lines right below an item, indented deeper than it, not starting with `- ` | The item's **body**: notes, links, anything (see [Body](#body)). Its `key:value` words are plain text. Convention: line it up with the title's first letter (6 spaces deeper than a task's `-`, 2 deeper than an event's) |

Lines indented under an item are its body (rule 8), also kept byte-for-byte when writing. Everything else (blank lines, prose, code blocks, other Markdown) is ignored when reading and kept byte-for-byte when writing. So is front matter: when the first line is `---`, everything up to the next `---` (an Obsidian note's properties, e.g. a `tags:` list) is skipped.

## Details
| Topic | Rule |
| :- | :- |
| Item marker | Only `- ` starts an item (not `*` / `+`), so there is one way to write it |
| Date token | `@` + a valid date or range, separated by whitespace. The **first** date token is used; it is removed from the displayed title. Convention: put it at the end of the line |
| Not a date | `@` followed by anything that is not `YYYY-MM-DD` stays plain text (e.g. `@Kevin`). A date-shaped but invalid token (`@2026-13-01`) also stays text, and the parser reports a warning: roh-cal says how many there are when it opens, and the tasks page (`3`) marks those lines in red and says what is wrong. So does a range whose end is before its start (`@2026-10-25..2026-10-20`); a range from a day to the same day is just that day |
| Items without a date | Unscheduled; not shown on the calendar, but listed on the tasks page (`3`) |
| Children | Shown on the calendar only if they have their own date; otherwise they belong to the parent |
| Indentation | Any amount of spaces or tabs (a tab counts as 4 spaces); deeper than the parent = child (a `- ` line) or body (any other line) |
| Encoding | UTF-8; LF or CRLF, preserved on write |
| Block id | An Obsidian block id at the very end of an item (`^refund-01`: `^` + letters, digits, `-`) is not part of the title; it stays in the file so links to the line keep working |
| Fields | See [Fields](#fields). In a heading, only `type:holiday` (rule 4b), `archived:YYYY-MM-DD` (rule 4c) and `short:name` (rule 4d) mean something; other `key:value` words there are part of the name |

## Fields
An item's line is split into words at whitespace; a word is a field (rule 7) only when all of these hold:

| Part | Rule |
| :- | :- |
| Key | Starts with a lowercase letter `a-z`, then only `a-z`, `0-9`, `_`, `-`; **at least 2 characters** |
| Colon | A plain `:` right after the key (the first one in the word) |
| Value | At least 1 character, and **not starting with `:` or `/`**; the rest can be anything (other scripts, another colon) |

As a regular expression: `^[a-z][a-z0-9_-]+:[^:/].*$`. A value shaped like `YYYY-MM-DD` followed by a word shaped like `HH:MM` takes that time too, with one space between (`created:2026-10-01 09:12`). A field's date and time are not checked, and give no warning.

| In the line | Title | Fields |
| :- | :- | :- |
| `Fix export owner:Sam` | `Fix export` | `owner` = `Sam` |
| `Lunch at:12:30` | `Lunch` | `at` = `12:30` |
| `Call status:等回覆` | `Call` | `status` = `等回覆` |
| `See https://example.com` | the whole line | none (the value starts with `/`) |
| `Use std::fmt here` | the whole line | none (the value starts with `:`) |
| `Meeting 14:00`, `Re:invoice`, `Open c:\temp`, `@Kevin:ok` | the whole line | none (the key starts with a digit, has a capital, is one character, does not start with a letter) |
| `note: call Sam` | the whole line | none (nothing right after the colon) |

A word in the title that happens to look like a field (a lowercase `re:invoice`, `mailto:a@b.c`) is read as one; write it another way (`Re:invoice`) to keep it in the title.

## Body
After an item (indented by I), line by line:

| The line | Is |
| :- | :- |
| Blank | Part of the body only between two body lines (an empty line in it); right under the item or after the last body line it is nothing |
| Indented deeper than I, not starting with `- `, not a heading | Body |
| Starting with `- `, indented deeper than I | A subtask (rule 5); the body lines after it are the subtask's |
| Indented no deeper than I, not an item | Plain text, and the end of the body: deeper lines after it are not body either |
| A heading | The end of the body |

- Each body line is kept without the first body line's indent, so lines indented further (a list inside the notes) keep their extra indent; a line that does not start with that indent loses all of its own
- A code block (```` ``` ```` / `~~~`) indented deeper than I, fences included, is body; a `- ` line inside it is not an item, and a `#` line is never a heading when indented
- Limits: a body line starting with `- ` is read as a subtask. With the body lined up with the title (6 spaces), do not leave a blank line in it: standard Markdown draws the part after the blank line as a code block (roh-cal reads it fine)

## Where it is stored
Default `~/.local/share/roh-cal/tasks.md` (XDG data dir; `$XDG_DATA_HOME` respected). Point roh-cal at your own file — e.g. inside a notes vault or a git repo — with `--tasks <path>`.

## Writing

roh-cal writes the file when you check an item off, reschedule, edit, add or delete one, move one up or down in its day's order, indent, outdent or move one on the tasks page, and when you undo one of those. Every write follows these rules:

| Topic | Rule |
| :- | :- |
| What it writes | Check off a task: `[ ]` or `[/]` → `[x]`, `[x]` → `[ ]` (events have no box and are never toggled). Mark it in progress (`/`): `[ ]` or `[x]` → `[/]`, `[/]` → `[ ]`. Delete an item together with its block: the lines indented deeper below it (its body, subtasks and theirs, blank lines between them; not the blank lines after them), and further down any subtask the parser still counts as its own after a line of plain text that is not indented. Add an item: the typed line goes after the last item (and its body and subtasks) of the chosen item's group; from the calendar, the group of the selected day's first item, or the first calendar that is not a holiday calendar when that day has none (the end of the file when there is no such calendar). Switched to another calendar in the editor (`Tab`): after that calendar's last item (and its subtasks), or right under its heading when it has no items of its own. A subtask goes right after its parent, the parent's body and its subtasks, indented two spaces deeper. A missing file is created. When the file has no heading yet, a new item (not a subtask) goes into a new `# Default` calendar (`# 預設` with the Chinese interface) at the end, written together with it. Add a calendar: a `# name` heading becomes the file's last line, after a blank line. Rename a calendar: each of its heading lines (headings with the same name are one calendar) becomes its own `#`s plus the typed text. Delete a calendar: each of its headings goes together with every line under it, the calendars inside it too, up to the next heading with as many `#` or fewer (a `#` line inside a code block is not a heading) or the end of the file. Move a calendar in / out: its headings and those of the calendars inside it get one `#` more / fewer (in only below a calendar at the same level, at most six `#`; out only from two `#` or more). Archive a calendar: ` archived:YYYY-MM-DD` (today) goes at the end of each of its headings; bring it back: each `archived:YYYY-MM-DD` comes out of them with the space before it. Edit an item: the line becomes exactly what was typed in the one-line editor, fields included (its indentation kept; the body below stays as it is), except that a block id followed only by a priority, a date or a time moves behind them, to the end of the line; an edit that changes nothing leaves the line as it was. Reschedule an item: only its `@` date token changes (the time stays; a field's date such as `created:2026-10-01` does not change; a multi-day range keeps its length; an unscheduled item gets ` @YYYY-MM-DD` at the end, before a trailing block id). Move an item in its day's order (`K` / `J` in the calendar views): the day's numbered items listed there are numbered 1, 2, 3… in their new order, and only the lines whose number changes are rewritten, each only in its `order:` field: the first `order:` gets the new number; a line without one gets `order:N` in front of its first priority or date (after the title and the other fields), else at the end of the line, before a trailing block id; an item that leaves the numbered ones loses every `order:` field with the blank before it. Indent an item (`L`): its block moves under the item above it at the same level, two spaces deeper than that item; outdent (`H`): its block lines up with its parent, and the items below it at the same level become its subtasks (as in Obsidian); deeper lines in the block keep their extra indent. Move an item (`J` / `K`): its block (its body and subtasks too) swaps places with the next / previous block at the same level under the same heading; blank lines between them stay where they are, and each place keeps its indent |
| Checked before saving | The editor shows, while typing, how the line will be read (task or event, date, title). It refuses to save a line that is not one item (`- ` first), that has no title, or that has a mistake such as `@2026-13-01`, so nothing silently loses its date |
| Identity | No IDs. roh-cal remembers each item's line number and original text; before writing it re-reads the file, and if that line changed it reloads instead of overwriting |
| Changed elsewhere | roh-cal checks the file's modified time about once a second; when the content differs from what it shows, it reloads (no notice). It waits while the editor, rescheduling or a delete question is open |
| Only those lines | Only the changed line (or the deleted, re-indented or moved blocks) is touched; every other byte stays the same |
| Safe write | Write to a temp file in the same folder, then rename, so a crash never leaves a half-written file |
| Undo | roh-cal keeps the whole file from before each of its writes (the last 50). `u` puts it back only if the file is still exactly what roh-cal wrote; otherwise it reloads and forgets that history |

## Not in v0
Recurring items, due vs scheduled dates, inline `#tags`, time ranges within a day, reminders, multiple task files. Each can be added later as a `key:value` field or a new rule without breaking existing files.

Planned to revisit:
- **Completion dates** when checking a task off: you can write a `done:2026-10-11` field yourself (rule 7), but roh-cal does not write one yet

## Borrowed from
| Idea | From |
| :- | :- |
| One item per line, tiny spec, `key:value` extensions | [todo.txt](https://github.com/todotxt/todo.txt) |
| Projects as headings + indentation instead of repeating `+project` on every line; `@` marks metadata | [TaskPaper](https://www.taskpaper.com) |
| `- [ ]` / `- [x]` checkboxes | GitHub-flavored Markdown (renders in GitHub, Obsidian, most editors) |
| `!` / `!!` / `!!!` for low / medium / high priority | Apple Reminders |

## History
- v0 (2026-10-11): first version
- v0.1 (same day): no separate "event" kind; every item can be checked off
- v0.2 (2026-10-18): an item without a checkbox is an event again (rule 2), but without an extra color: an event still to come is shown like an open task, a past one is grayed out
- v0.2 (same day): multi-day items `@first..last` (rule 3b)
- v0.2 (same day): holiday calendars, `type:holiday` in a heading (rule 4b)
- v0.2 (same day): a trailing Obsidian block id is not part of the title
- v0.3 (same day): groups nest by heading level, and a group is its whole path (rule 4)
- v0.4 (same day): priorities `!` / `!!` / `!!!` (rule 6)
- v0.5 (2026-10-19): in progress `[/]` (rule 1)
- v0.6 (2026-10-26): archived groups, `archived:YYYY-MM-DD` in a heading (rule 4c)
- v0.7 (2026-11-18): `key:value` fields in an item's line (rule 7), any lowercase key; until now only the keys the spec defined were read
- v0.7 (same day): the lines indented under an item are its body (rule 8)
- v0.8 (2026-11-18): a group's short name, `short:name` in a heading (rule 4d)
- v0.9 (2026-11-18): an item's place on its day, `order:N` (rule 7b)
