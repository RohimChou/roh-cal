"""Recompute the expected screens of every screen test in `src/ui/tests.rs` with `tools/expected_screen.py`,
and rewrite `src/ui/tests.rs` in place

Usage (from the repo root): python3 tools/regen_ui_screens.py
Run it once after changing the screen, then use `git diff src/ui/tests.rs` to see what changed in the expected
screens and whether that is what you want.
When you add a screen test, add an entry to `PLAN` below (test name → arguments of each expected screen,
in the order they appear in the test).
"""
import os
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GENERATOR = ROOT / "tools" / "expected_screen.py"
AGENDA = (ROOT / "testdata" / "agenda.md").read_text()
UI = ROOT / "src" / "ui" / "tests.rs"

# test name → [(expected_screen.py arguments,
#   task file (True = testdata/agenda.md, a file name = that file in testdata/, False = none), env vars)]
PLAN = {
    "calendar_from_this_month_down_with_a_thick_line_between_years": [(["zh", "42", "29", "2026-10-17"], False, {})],
    "calendar_in_english": [(["en", "42", "11", "2026-10-17"], False, {})],
    "selection_brackets_and_the_month_on_top": [(["en", "42", "9", "2026-11-09"], False, {}), (["zh", "42", "9", "2027-01-02", "2026-12", "6"], False, {})],
    "calendar_scrolls_down_only_when_the_selection_gets_close_to_the_bottom": [(["en", "42", "12", "2026-11-07", "2026-10", "4"], False, {}), (["en", "42", "12", "2026-10-31", "2026-10", "2"], False, {})],
    "calendar_scrolls_up_into_earlier_months": [(["zh", "42", "11", "2026-10-10", "2026-09", "6"], False, {})],
    "agenda_lists_each_months_items_next_to_it": [(["zh", "77", "23", "2026-10-17"], True, {"WINDOW": "2"})],
    "the_calendar_without_dots": [(["zh", "77", "23", "2026-10-17"], True, {"NO_DOTS": "1", "WINDOW": "2"})],
    "the_agenda_stays_one_column_when_wide": [(["en", "102", "15", "2026-10-17"], True, {"WINDOW": "2"})],
    "agenda_focus_highlights_the_chosen_item": [(["zh", "77", "24", "2026-10-17"], True, {"CHOSEN": "5", "WINDOW": "1"})],
    "a_busy_month_scrolls_inside_while_choosing_items": [(["zh", "77", "12", "2026-10-20"], True, {"CHOSEN": "7", "WINDOW": "2"})],
    "the_agenda_follows_the_calendar": [(["zh", "77", "12", "2026-10-20"], True, {"WINDOW": "2"})],
    "a_hint_tells_how_many_more_items_a_month_has": [(["zh", "77", "14", "2026-10-05", "2026-09", "6"], True, {})],
    "side_menu_lists_the_calendars_when_wide": [(["zh", "128", "15", "2026-10-17"], True, {"WINDOW": "2"}), (["zh", "128", "15", "2026-10-17"], True, {"SIDE_HIDDEN": "1", "WINDOW": "2"})],
    "archived_calendars_get_their_own_part_at_the_bottom_of_the_side_menu": [(["zh", "128", "21", "2026-10-17"], "archived.md", {}), (["en", "128", "21", "2026-10-17"], "archived.md", {"HIDDEN": "4,5,6"})],
    "unchecked_calendars_hide_their_items": [(["en", "128", "15", "2026-10-17"], True, {"HIDDEN": "1", "MONDAY": "1"})],
    "multi_day_items_are_listed_once_per_month": [(["zh", "77", "31", "2026-10-17"], "ranges.md", {"MONDAY": "1"}), (["zh", "77", "31", "2026-11-02", "2026-10", "6"], "ranges.md", {"CHOSEN": "4", "MONDAY": "1"})],
    "the_agenda_header_keeps_the_whole_date_when_narrow": [(["zh", "63", "10", "2026-10-17"], False, {}), (["zh", "64", "10", "2026-10-17"], False, {})],
    "month_view_fills_the_space_with_six_equal_weeks": [(["zh", "80", "30", "2026-10-17"], False, {"LAYOUT": "2"}), (["en", "80", "28", "2026-10-17"], False, {"LAYOUT": "2"})],
    "month_view_lists_each_days_items_in_its_cell": [(["zh", "80", "31", "2026-10-17"], "month.md", {"LAYOUT": "2"}), (["en", "80", "25", "2026-10-17"], "month.md", {"LAYOUT": "2"}), (["zh", "80", "17", "2026-10-17"], "month.md", {"LAYOUT": "2"})],
    "month_view_with_the_side_menu_hides_unchecked_calendars": [(["zh", "121", "23", "2026-10-17"], "month.md", {"LAYOUT": "2", "MONDAY": "1"}), (["zh", "121", "23", "2026-10-17"], "month.md", {"LAYOUT": "2", "HIDDEN": "1", "MONDAY": "1"})],
    "month_view_without_grid_lines_gives_the_cells_more_room": [(["zh", "80", "25", "2026-10-17"], "month.md", {"LAYOUT": "2", "NO_GRID": "1", "MONDAY": "1"})],
    "month_view_keeps_the_selected_week_in_the_middle": [(["zh", "80", "17", "2026-10-17"], False, {"LAYOUT": "2", "CENTER": "1"}), (["zh", "80", "17", "2026-11-02"], False, {"LAYOUT": "2", "CENTER": "1"})],
    "weeks_start_on_monday_when_set": [(["zh", "42", "15", "2026-10-17"], False, {"MONDAY": "1"}), (["en", "80", "17", "2026-10-17"], False, {"LAYOUT": "2", "MONDAY": "1"})],
    "relative_week_numbers_in_both_layouts": [(["zh", "42", "15", "2026-10-17"], False, {"RELATIVE": "1"}), (["zh", "80", "17", "2026-10-17"], False, {"LAYOUT": "2", "RELATIVE": "1"})],
    "month_view_lists_a_multi_day_item_on_each_of_its_days": [(["zh", "80", "31", "2026-10-17"], "ranges.md", {"LAYOUT": "2", "MONDAY": "1"})],
    "tasks_page_lists_the_file_as_a_tree": [(["zh", "70", "30", "2026-10-17"], "tasks.md", {"LAYOUT": "3"}), (["en", "70", "16", "2026-10-17"], "tasks.md", {"LAYOUT": "3", "EXPANDED": "6,59,60", "CHOSEN_LINE": "61"})],
    "tasks_page_points_at_format_mistakes": [(["zh", "70", "17", "2026-10-17"], "tasks.md", {"LAYOUT": "3", "CHOSEN_LINE": "43"})],
    "tasks_page_lists_calendars_inside_calendars_as_a_tree": [(["en", "60", "23", "2026-10-17"], "calendars.md", {"LAYOUT": "3"})],
    "tasks_page_with_collapsed_calendars": [(["en", "60", "22", "2026-10-17"], "calendars.md", {"LAYOUT": "3", "COLLAPSED": "Work > SFAP,Personal"})],
    "tasks_page_with_the_side_menu": [(["zh", "121", "16", "2026-10-17"], "tasks.md", {"LAYOUT": "3", "HIDDEN": "0,1"})],
    "month_view_puts_the_week_across_the_new_year_on_one_row": [(["en", "80", "31", "2027-01-01"], False, {"LAYOUT": "2"})],
    "month_view_without_grid_lines_draws_only_the_months_edges": [(["zh", "80", "25", "2027-01-01"], False, {"LAYOUT": "2", "NO_GRID": "1"})],
    "month_view_scrolls_a_row_at_a_time": [(["en", "80", "17", "2026-11-16", "2026-09-28"], False, {"LAYOUT": "2"}), (["zh", "80", "17", "2026-09-20", "2026-10-12"], False, {"LAYOUT": "2"})],
    "week_view_lists_each_days_items_one_per_line": [(["zh", "80", "25", "2026-10-12"], "month.md", {"LAYOUT": "4"}), (["en", "80", "17", "2026-10-12"], "month.md", {"LAYOUT": "4"})],
    "week_view_lists_a_multi_day_item_on_each_of_its_days": [(["en", "80", "17", "2026-10-28"], "ranges.md", {"LAYOUT": "4"})],
    "week_view_with_the_side_menu_hides_unchecked_calendars": [(["zh", "121", "23", "2026-10-12"], "month.md", {"LAYOUT": "4"}), (["zh", "121", "23", "2026-10-12"], "month.md", {"LAYOUT": "4", "HIDDEN": "1"})],
    "week_view_has_a_small_calendar_in_the_8th_box": [(["zh", "100", "30", "2026-10-28"], "ranges.md", {"LAYOUT": "4"}), (["en", "100", "30", "2026-10-28"], "ranges.md", {"LAYOUT": "4", "MONDAY": "1", "RELATIVE": "1"})],
    "week_view_items_scroll_in_their_box_while_chosen": [(["zh", "80", "21", "2026-10-16", "2026-10-12"], "month.md", {"LAYOUT": "4", "CHOSEN": "3", "CELL_TOP": "2"}), (["zh", "80", "21", "2026-10-16", "2026-10-12"], "month.md", {"LAYOUT": "4", "CHOSEN": "1", "CELL_TOP": "0"})],
    "month_view_items_can_be_chosen_in_their_cell": [(["zh", "80", "31", "2026-10-16"], "month.md", {"LAYOUT": "2", "CHOSEN": "2"}), (["zh", "80", "31", "2026-10-16"], "month.md", {"LAYOUT": "2", "CHOSEN": "0"})],
    "while_items_are_chosen_no_box_says_enter_shows_all": [(["en", "80", "17", "2026-10-12", "2026-10-12"], "month.md", {"LAYOUT": "4", "CHOSEN": "0", "CELL_TOP": "0"})],
    "the_agenda_shows_the_owner_and_the_body_mark_after_a_title": [(["en", "80", "18", "2026-10-08", "2026-09", "6"], "fields.md", {})],
    "the_week_view_shows_the_owner_and_the_body_mark_after_a_title": [(["en", "80", "25", "2026-10-11"], "fields.md", {"LAYOUT": "4"})],
    "the_tasks_page_shows_the_owner_and_the_body_mark_after_a_title": [(["en", "70", "22", "2026-10-17"], "fields.md", {"LAYOUT": "3", "EXPANDED": "2"})],
    "the_week_view_writes_each_calendars_short_name_before_its_items": [(["en", "100", "29", "2026-10-12"], "short.md", {"LAYOUT": "4"})],
    "the_agenda_writes_each_calendars_short_name_after_the_date": [(["en", "96", "18", "2026-10-12"], "short.md", {})],
    "the_agenda_lists_a_days_numbered_items_first_with_their_number": [(["en", "80", "24", "2026-10-17"], "order.md", {})],
    "the_month_grid_lists_a_days_numbered_items_first_with_their_number": [(["en", "100", "31", "2026-10-17"], "order.md", {"LAYOUT": "2"})],
    "the_week_view_lists_a_days_numbered_items_first_with_their_number": [(["en", "80", "41", "2026-10-17"], "order.md", {"LAYOUT": "4"})],
    "the_week_view_slides_a_day_at_its_edges": [(["en", "80", "17", "2026-10-11", "2026-10-11"], "month.md", {"LAYOUT": "4"}), (["en", "80", "17", "2026-10-18", "2026-10-12"], "month.md", {"LAYOUT": "4"}), (["en", "80", "17", "2026-10-25", "2026-10-19"], "month.md", {"LAYOUT": "4"})],
}


def generate(args, data, extra):
    """Run expected_screen.py once and return each row (written as Rust strings, with outer whitespace stripped)"""
    # Pass only PATH and this screen's env vars, so anything set outside (e.g. a LAYOUT left over from
    # the last run) does not leak in
    env = {"PATH": os.environ["PATH"], **extra}
    if isinstance(data, str):
        text = (ROOT / "testdata" / data).read_text()
    else:
        text = AGENDA if data else ""
    out = subprocess.run(["python3", str(GENERATOR), *args], input=text,
                         capture_output=True, text=True, check=True, env=env).stdout
    return [line.strip() for line in out.splitlines()]


def main():
    src = UI.read_text()
    for name, screens in PLAN.items():
        start = src.index(f"\nfn {name}() {{")
        end = src.find("\n#[test]", start)
        end = len(src) if end < 0 else end
        lines = src[start:end].split("\n")
        # A run of string lines (`"...",`) = one expected screen
        blocks, i = [], 0
        while i < len(lines):
            text = lines[i].strip()
            if text.startswith('"') and text.endswith('",'):
                j = i
                while j < len(lines) and lines[j].strip().startswith('"') and lines[j].strip().endswith('",'):
                    j += 1
                blocks.append((i, j))
                i = j
            else:
                i += 1
        assert len(blocks) == len(screens), f"{name}: the test has {len(blocks)} screens, PLAN lists {len(screens)}"
        for (i, j), (args, data, extra) in reversed(list(zip(blocks, screens))):
            indent = lines[i][: len(lines[i]) - len(lines[i].lstrip())]
            lines[i:j] = [indent + line for line in generate(args, data, extra)]
        src = src[:start] + "\n".join(lines) + src[end:]
    UI.write_text(src)
    print(f"Recomputed {sum(len(v) for v in PLAN.values())} screens: {UI.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
