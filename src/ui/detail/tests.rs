use super::*;
use crate::app::{Detail, Mode};
use crate::texts::Lang;
use crate::theme::Theme;
use crate::ui::tests::area_rows;
use jiff::civil::date;
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, style::Modifier};

/// An in-progress `!!` item with two fields and a body with a blank line in it, in `Work > Payments API`
const TEXT: &str = "# Work\n## Payments API\n- [/] Build the refund API owner:Sam created:2026-10-01 09:12 !! @2026-10-14\n      Refunds go through the ledger service, not the payments table.\n\n      ref: mail \"Refund flow v2\" from Sarah\n";

/// Draws `text` (today 2026/10/17) at `width` × `height` with the detail box open on the item on file
/// line `line`, scrolled `scroll` lines
fn draw(lang: Lang, text: &str, line: usize, scroll: u16, (width, height): (u16, u16)) -> Buffer {
    let mut app = App::new(lang, date(2026, 10, 17), Vec::new());
    app.set_items(crate::tasks::parse(text));
    app.screen = Rect::new(0, 0, width, height);
    let line_text = text.lines().nth(line - 1).expect("line").to_string();
    app.mode = Mode::Detail(Detail {
        line,
        text: line_text,
        scroll,
    });
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|frame| crate::ui::render(frame, &mut app))
        .unwrap();
    terminal.backend().buffer().clone()
}

/// The rows of `area`, trailing blanks removed
fn rows(buffer: &Buffer, area: Rect) -> Vec<String> {
    area_rows(buffer, area)
        .iter()
        .map(|row| row.trim_end().to_string())
        .collect()
}

#[test]
fn the_box_shows_the_title_when_the_fields_and_the_body() {
    // 80 × 20: 76 wide (2 cells from each side), 70 cells of text (2 blank cells inside each border);
    // 9 lines of text + a blank row above and below + the border = 13 tall, in the middle (the odd row
    // left over goes above it): x 2, y 4, the text from x 5, y 6
    let buffer = draw(Lang::En, TEXT, 3, 0, (80, 20));
    assert_eq!(
        rows(&buffer, Rect::new(5, 6, 70, 9)),
        [
            "🚧 Build the refund API",
            "Wed Oct 14, 2026  !!",
            "",
            "owner    Sam",
            "created  2026-10-01 09:12",
            "",
            "Refunds go through the ledger service, not the payments table.",
            "",
            "ref: mail \"Refund flow v2\" from Sarah",
        ]
    );
    // The calendar on the top border, the keys on the bottom one (at the right); blank rows inside
    let border = rows(&buffer, Rect::new(2, 4, 76, 13));
    assert_eq!(
        border[0],
        format!("╭ Work > Payments API {}╮", "─".repeat(53))
    );
    assert_eq!(border[1], format!("│{}│", " ".repeat(74)));
    assert_eq!(border[11], format!("│{}│", " ".repeat(74)));
    assert_eq!(
        border[12],
        format!(
            "╰{} jk scroll | e edit | o editor | Esc close ╯",
            "─".repeat(31)
        )
    );
    // Nothing of the screen under it shows in the ring around it
    assert_eq!(buffer[(1, 9)].symbol(), " ");
    assert_eq!(buffer[(78, 9)].symbol(), " ");
    // Colors: the title as in the lists (`!!` orange, bold while in progress), when it is gray and the
    // priority in its color, keys gray, values and the body in the text color, the calendar `label`
    let theme = Theme::default();
    let cell = |x: u16, y: u16| (buffer[(x, y)].fg, buffer[(x, y)].modifier);
    assert_eq!(cell(8, 6), (theme.priority_medium, Modifier::BOLD));
    assert_eq!(cell(5, 7).0, theme.muted);
    assert_eq!(cell(23, 7).0, theme.priority_medium);
    assert_eq!((cell(5, 9).0, cell(14, 9).0), (theme.muted, theme.text));
    assert_eq!(cell(5, 12).0, theme.text);
    assert_eq!(cell(4, 4).0, theme.label);
    assert_eq!(cell(2, 4).0, theme.focus);
}

#[test]
fn an_item_with_nothing_more_says_so_and_has_no_calendar_on_the_border() {
    // No fields, no body: one gray line after a blank one, no blank lines for the missing parts; not in a
    // calendar: no name on the top border. 4 lines → 8 tall, y 6
    for (lang, empty) in [
        (Lang::En, "No notes (o opens the editor to write some)"),
        (Lang::ZhTw, "沒有內容（按 o 開編輯器寫）"),
    ] {
        let buffer = draw(lang, "- [ ] Pack @2026-10-17\n", 1, 0, (80, 20));
        let border = rows(&buffer, Rect::new(2, 6, 76, 8));
        assert_eq!(border[0], format!("╭{}╮", "─".repeat(74)), "{lang:?}");
        assert_eq!(
            rows(&buffer, Rect::new(5, 8, 70, 4))[2..],
            [String::new(), empty.to_string()],
            "{lang:?}"
        );
        assert_eq!(buffer[(5, 11)].fg, Theme::default().muted);
    }
    // Only a body: no blank line for the fields
    let buffer = draw(
        Lang::En,
        "- [ ] Pack @2026-10-17\n  Socks\n",
        1,
        0,
        (80, 20),
    );
    assert_eq!(
        rows(&buffer, Rect::new(5, 8, 70, 4)),
        ["Pack", "Sat Oct 17, 2026", "", "Socks"]
    );
}

#[test]
fn a_small_screen_wraps_and_scrolls_with_a_scrollbar() {
    // 40 × 13: 36 wide (x 2), 30 cells of text (x 5); 9 tall (y 2), 5 lines show (y 4-8). The title and
    // a long field value wrap (the value under itself), so there are 14 lines: it scrolls 9
    let text = "- [ ] Write the integration tests for refunds owner:Sam link:https://wiki.example.com/payments/refunds/runbook @2026-10-17\n  one\n  two\n  three\n  four\n  five\n";
    let buffer = draw(Lang::En, text, 1, 0, (40, 13));
    assert_eq!(
        rows(&buffer, Rect::new(5, 4, 30, 5)),
        [
            "Write the integration tests",
            "for refunds",
            "Sat Oct 17, 2026",
            "",
            "owner  Sam",
        ]
    );
    // The scrollbar's thumb at the top of the right border
    assert_eq!(buffer[(37, 3)].symbol(), "┃");
    // Scrolled 4: the value wraps under itself
    let buffer = draw(Lang::En, text, 1, 4, (40, 13));
    assert_eq!(
        rows(&buffer, Rect::new(5, 4, 30, 5)),
        [
            "owner  Sam",
            "link   https://wiki.example.co",
            "       m/payments/refunds/runb",
            "       ook",
            "",
        ]
    );
}

#[test]
fn a_tab_inside_a_body_line_keeps_its_indent() {
    // The body is indented with tabs: the first line's tab is the body's indent, the second line's extra
    // tab stays, drawn as 4 cells
    let text = "- [ ] Pack @2026-10-17\n\tfirst\n\t\tnested\n";
    let buffer = draw(Lang::En, text, 1, 0, (60, 20));
    let rows = rows(&buffer, Rect::new(0, 0, 60, 20));
    let column = |word: &str| {
        rows.iter()
            .find_map(|row| row.find(word))
            .unwrap_or_else(|| panic!("{word} is not on screen"))
    };
    assert_eq!(column("nested"), column("first") + 4);
}
