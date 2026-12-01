//! roh-cal: a terminal calendar that reads a plain-text task file

mod app;
mod calendar;
mod clipboard;
mod config;
mod edit;
mod external_editor;
mod files;
mod paths;
mod sample;
mod search;
mod tasks;
#[cfg(test)]
mod test_utils;
mod texts;
mod theme;
mod ui;

use app::App;
use app::Notes;
use app::Notice;
use clap::{Parser, builder::PossibleValuesParser};
use color_eyre::{
    Result,
    eyre::{OptionExt, WrapErr},
};
use jiff::{
    Zoned,
    civil::{Date, Weekday},
};
use ratatui::crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
};
use std::io::{ErrorKind, stdout};
use std::path::{Path, PathBuf};
use texts::Lang;

/// Reads the command-line arguments, task file, and config file, then runs the TUI until quit. If the config
/// file or the task file given by `--tasks` cannot be read, prints what is wrong (without starting the TUI)
fn main() -> Result<()> {
    // On errors, print a readable error message and backtrace
    color_eyre::install()?;
    // Read the command-line arguments: bad arguments, --help, --version print here and exit (before the TUI)
    let args = Args::parse();
    // Language: --lang → the system language → English
    let lang = args.lang.unwrap_or_else(Lang::from_system);
    // Today: the date in the system time zone
    let today = Zoned::now().date();
    let sample = args.sample;
    // Task file: --sample writes a fresh copy of the built-in sample and opens it; one given by --tasks must
    // be readable; at the default location, missing means no tasks
    let (path, required) = match (sample, args.tasks) {
        (true, _) => (Some(write_sample(paths::sample_file(), today)?), true),
        (false, Some(path)) => (Some(path), true),
        (false, None) => (paths::tasks_file(), false),
    };
    let text = match &path {
        Some(path) => load_tasks(path, required)?,
        None => String::new(),
    };
    // Config file: if missing, use all defaults; if it has a mistake, print which line here (before the TUI)
    let config_path = paths::config_file();
    let mut settings = match &config_path {
        Some(path) => config::load(path)?,
        None => config::Settings::default(),
    };
    // --theme beats the config file for this run only: closing the settings page saves only what changed on
    // the page, so --theme is not written to the config file
    if let Some(theme) = args.theme {
        settings.set_theme(&theme);
    }
    // Enter TUI mode (raw mode + alternate screen); the terminal is restored when the closure ends
    ratatui::run(|terminal| {
        // The mouse is on meanwhile: _mouse is dropped when the closure ends, which turns the mouse off
        let _mouse = MouseCapture::enable()?;
        let mut app = App::new(lang, today, Vec::new());
        // Items, mistakes and calendars from the task file
        app.show_tasks(text);
        app.settings = settings;
        app.apply_theme();
        // Changes made on the settings page are saved back to this same file
        // (if it does not exist yet, it is created only when something changed)
        app.config_path = config_path;
        // The day page's notes: `notes.md` next to the task file (read now, written once something is typed)
        if let Some(path) = &path {
            let (notes, error) = Notes::open(paths::notes_file(path));
            app.notes = notes;
            if let Some(kind) = error {
                app.notice = Some(Notice::NotesUnreadable(kind));
            }
        }
        // Checking and editing write back to this same file (the default file is kept even if it does not exist
        // yet; adding an item creates it)
        app.tasks_path = path;
        // Mistakes in the task file: say so on the bottom row right away (the tasks page shows which lines)
        if !app.warnings.is_empty() {
            app.notice = Some(Notice::Mistakes(app.warnings.len()));
        }
        // Open on the layout last used (after the settings: layout 2's week on row 2 needs the week's first
        // day), and keep each switch for next time
        app.restore_view(paths::last_view_file());
        // The intro plays on the first start of each week (only the very first one with `weekly_intro =
        // false`), and with every --sample; resetting all settings deletes the marker, so it plays again on
        // the next start
        let marker = paths::splash_seen_file();
        let (first, weekly) = (app.first_day_of_week(), app.settings.weekly_intro);
        if plays_intro(sample, marker.as_deref(), today, first, weekly) {
            app.play_splash();
        }
        app.splash_marker = marker;
        app.run(terminal)
    })
}

/// Reads the task file's text. `required` = the user named this file (`--tasks`), so a missing file is
/// an error; a missing file at the default location just means no tasks (empty)
fn load_tasks(path: &Path, required: bool) -> Result<String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(error) if !required && error.kind() == ErrorKind::NotFound => Ok(String::new()),
        Err(error) => {
            Err(error).wrap_err_with(|| format!("cannot read task file: {}", path.display()))
        }
    }
}

/// Whether the intro plays this run (`today`, weeks start on `first`, `weekly` = the `weekly_intro`
/// setting): when it is due (`intro_due`), and with every `--sample` (`sample`), a fresh start like its task
/// file
fn plays_intro(
    sample: bool,
    marker: Option<&Path>,
    today: Date,
    first: Weekday,
    weekly: bool,
) -> bool {
    // `intro_due` comes first, so the marker is written either way: a run with --sample counts as this
    // week's, and the next run without it does not play
    intro_due(marker, today, first, weekly) || sample
}

/// Whether the intro is due: `weekly` = it has not played yet this week (the week of `today`, starting on
/// `first`): the marker file `marker` (`paths::splash_seen_file`) holds the date it last played, and is
/// missing, cannot be read as a date (e.g. an empty marker from older versions) or is from before this
/// week's first day; not `weekly` = only the very first run (no marker at all). Today's date is written right
/// away, so the next run this week does not play (if it cannot be written, the next run plays again).
/// Without a marker path (no HOME) it never plays: there is nowhere to remember it, and it would play every
/// time
fn intro_due(marker: Option<&Path>, today: Date, first: Weekday, weekly: bool) -> bool {
    let Some(marker) = marker else {
        return false;
    };
    let last = std::fs::read_to_string(marker)
        .ok()
        .and_then(|text| text.trim().parse::<Date>().ok());
    let seen = if weekly {
        last.is_some_and(|last| last >= calendar::week_start(today, first))
    } else {
        marker.exists()
    };
    if seen {
        return false;
    }
    let _ = files::write_atomically(marker, &format!("{today}\n"));
    true
}

/// Writes a fresh copy of the built-in sample task file, its dates moved to the week of `today`, to `path`
/// (`paths::sample_file`) and returns it, so every `--sample` starts from the original: what was checked off
/// or deleted in the last copy is gone. `None` = no HOME to put it in
fn write_sample(path: Option<PathBuf>, today: Date) -> Result<PathBuf> {
    let path = path.ok_or_eyre("cannot write the sample task file: HOME is not set")?;
    files::write_atomically(&path, &sample::text(today))
        .wrap_err_with(|| format!("cannot write the sample task file: {}", path.display()))?;
    Ok(path)
}

/// Keeps mouse events on while it lives; drop turns them off (on a normal exit, an error, or a panic alike)
///
/// `ratatui::run` only restores raw mode and the alternate screen; we must turn the mouse off ourselves,
/// or the terminal keeps receiving mouse escape codes after we exit
struct MouseCapture;

impl MouseCapture {
    /// Turns on mouse events (wheel, clicks)
    fn enable() -> Result<Self> {
        execute!(stdout(), EnableMouseCapture)?;
        Ok(Self)
    }
}

impl Drop for MouseCapture {
    /// Turns off mouse events
    fn drop(&mut self) {
        // drop cannot return an error, and nothing more can be done if turning it off fails, so ignore it
        let _ = execute!(stdout(), DisableMouseCapture);
    }
}

/// Command-line arguments, e.g. `roh-cal --lang zh-TW --tasks ~/notes/tasks.md`; clap generates `--help`.
/// The English that `--help` prints: the first line is `description` in `Cargo.toml` (`about` has no value),
/// and the argument texts are in `help`. clap uses `///` as help by default, but these `///` are for people
/// reading the code
#[derive(Debug, Default, PartialEq, Parser)]
#[command(
    version,
    disable_version_flag = true,
    about,
    long_about = None
)]
struct Args {
    /// `--lang`: if not given, follow the system language
    #[arg(
        long,
        value_name = "en|zh-TW",
        value_parser = parse_lang,
        help = "Screen language [default: the system language, else en]"
    )]
    lang: Option<Lang>,
    /// `--theme`: which built-in theme to use (only names in `theme::BUILTIN`; clap lists them in `--help`);
    /// if not given, use the config file's
    #[arg(
        long,
        value_name = "NAME",
        value_parser = PossibleValuesParser::new(theme::names()),
        help = "Color theme [default: the config file's, else nord-bright]"
    )]
    theme: Option<String>,
    /// `--tasks`: path of the task file; if not given, use the default location
    #[arg(
        long,
        value_name = "PATH",
        help = "Task file to show [default: ~/.local/share/roh-cal/tasks.md]"
    )]
    tasks: Option<PathBuf>,
    /// `--sample`: show a fresh copy of the built-in sample task file instead (cannot go with `--tasks`)
    #[arg(
        long,
        conflicts_with = "tasks",
        help = "Show a fresh copy of the built-in sample task file"
    )]
    sample: bool,
    /// `-v` / `-V` / `--version`: print the version and exit. clap's built-in version flag only takes `-V`,
    /// so the built-in one is turned off (`disable_version_flag`) and this one also takes lowercase `-v`
    /// (`-V` is not shown in `--help`)
    #[arg(
        short = 'v',
        short_alias = 'V',
        long,
        action = clap::ArgAction::Version,
        help = "Print version"
    )]
    version: (),
}

/// Turns the `--lang` value into a `Lang`; an unsupported language returns an error (clap adds which
/// argument and which value in front)
fn parse_lang(code: &str) -> Result<Lang, String> {
    Lang::from_code(code).ok_or_else(|| "supported: en, zh-TW".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;
    use clap::error::ErrorKind;

    /// Parses a string like `"--lang en"` as arguments (for tests; the program name is added as argument 0)
    fn args(line: &str) -> Result<Args, clap::Error> {
        Args::try_parse_from(std::iter::once("roh-cal").chain(line.split_whitespace()))
    }

    #[test]
    fn args_definition_is_valid() {
        // The check clap recommends for every app: do the argument definitions conflict
        // (e.g. two arguments with the same name)
        Args::command().debug_assert();
    }

    #[test]
    fn parse_args_reads_lang_and_tasks() {
        let parsed = args("--tasks testdata/tasks.md --lang zh-TW").expect("valid args");
        assert_eq!(parsed.lang, Some(Lang::ZhTw));
        assert_eq!(parsed.tasks, Some(PathBuf::from("testdata/tasks.md")));
        assert_eq!(args("--lang en").expect("valid").lang, Some(Lang::En));
        assert_eq!(
            args("--theme terminal").expect("valid").theme.as_deref(),
            Some("terminal")
        );
        assert!(args("--sample").expect("valid").sample);
        assert_eq!(args("").expect("no args"), Args::default());
    }

    #[test]
    fn parse_args_rejects_mistakes() {
        for line in [
            "--lang",
            "--tasks",
            "--lang ja",
            "--foo bar",
            "--theme solarized",
            "--sample --tasks /tmp/tasks.md",
        ] {
            assert!(args(line).is_err(), "{line}");
        }
    }

    #[test]
    fn help_and_version_print_instead_of_running() {
        // --help / -h, --version / -v / -V: clap prints the help or version and exits
        // (reported as an Err; parse() in main prints it, then exits)
        for (line, kind) in [
            ("--help", ErrorKind::DisplayHelp),
            ("-h", ErrorKind::DisplayHelp),
            ("--version", ErrorKind::DisplayVersion),
            ("-v", ErrorKind::DisplayVersion),
            ("-V", ErrorKind::DisplayVersion),
        ] {
            assert_eq!(args(line).expect_err(line).kind(), kind, "{line}");
        }
        // The help comes from Cargo.toml's description and the `help` texts, never from the `///` comments
        // (those are for people reading the code)
        let help = Args::command().render_long_help().to_string();
        assert!(
            help.starts_with("A simple, keyboard-driven terminal calendar for plain-text tasks\n")
        );
        assert!(
            help.contains("Screen language")
                && help.contains("Task file to show")
                && help.contains("built-in sample task file")
        );
        assert!(
            !help.contains("follow the system language")
                && !help.contains("Command-line arguments")
        );
    }

    #[test]
    fn missing_task_file_is_an_error_only_when_asked_for() {
        // A file named with --tasks does not exist → error
        let missing = Path::new("testdata/no-such-file.md");
        assert!(load_tasks(missing, true).is_err());
        // The file at the default location does not exist → no tasks
        assert_eq!(load_tasks(missing, false).expect("no tasks"), "");
        // The sample file can be read (it has one date that is wrong on purpose)
        let text = load_tasks(Path::new("testdata/tasks.md"), true).expect("sample file");
        let parsed = tasks::parse(&text);
        assert_eq!((parsed.items.len(), parsed.warnings.len()), (57, 1));
    }

    #[test]
    fn the_intro_is_due_once_a_week() {
        use jiff::civil::{Weekday, date};
        let dir = files::test_dir("weekly-intro");
        let marker = dir.join("roh-cal").join("splash-seen");
        let due = |today, first| intro_due(Some(&marker), today, first, true);
        let written = || std::fs::read_to_string(&marker).expect("marker");
        // No marker yet (not even its folder): due, and today's date is written (2026-12-01 is a Tuesday)
        assert!(due(date(2026, 12, 1), Weekday::Sunday));
        assert_eq!(written(), "2026-12-01\n");
        // Again the same day, or later that week (Saturday 12/5): not due
        assert!(!due(date(2026, 12, 1), Weekday::Sunday));
        assert!(!due(date(2026, 12, 5), Weekday::Sunday));
        // Sunday 12/6 starts a new week: due again
        assert!(due(date(2026, 12, 6), Weekday::Sunday));
        assert_eq!(written(), "2026-12-06\n");
        // Monday 12/7: still the same week when weeks start on Sunday, a new one when they start on Monday
        assert!(!due(date(2026, 12, 7), Weekday::Sunday));
        assert!(due(date(2026, 12, 7), Weekday::Monday));
        // An empty marker (older versions wrote one) or a deleted one: due
        std::fs::write(&marker, "").expect("empty marker");
        assert!(due(date(2026, 12, 7), Weekday::Monday));
        std::fs::remove_file(&marker).expect("delete the marker");
        assert!(due(date(2026, 12, 7), Weekday::Monday));
        // No place for a marker (no HOME): never
        assert!(!intro_due(None, date(2026, 12, 7), Weekday::Monday, true));
        std::fs::remove_dir_all(&dir).expect("clean up");
    }

    #[test]
    fn with_weekly_intro_off_only_the_very_first_run_plays() {
        use jiff::civil::{Weekday, date};
        let dir = files::test_dir("intro-off");
        let marker = dir.join("roh-cal").join("splash-seen");
        let due = |today| intro_due(Some(&marker), today, Weekday::Sunday, false);
        // No marker yet: the very first run plays, and writes the marker
        assert!(due(date(2026, 12, 1)));
        assert_eq!(
            std::fs::read_to_string(&marker).expect("marker"),
            "2026-12-01\n"
        );
        // A new week (Sunday 12/6), or months later: not again
        assert!(!due(date(2026, 12, 6)));
        assert!(!due(date(2027, 3, 1)));
        // An empty marker from older versions counts as played too
        std::fs::write(&marker, "").expect("empty marker");
        assert!(!due(date(2027, 3, 1)));
        std::fs::remove_dir_all(&dir).expect("clean up");
    }

    #[test]
    fn every_sample_plays_the_intro_too() {
        use jiff::civil::{Weekday, date};
        let dir = files::test_dir("sample-intro");
        let marker = dir.join("roh-cal").join("splash-seen");
        let plays =
            |sample, marker| plays_intro(sample, marker, date(2026, 12, 1), Weekday::Sunday, true);
        // The first run of the week plays it
        assert!(plays(false, Some(&marker)));
        // From then on this week only --sample does, every time
        assert!(!plays(false, Some(&marker)));
        assert!(plays(true, Some(&marker)));
        assert!(plays(true, Some(&marker)));
        assert!(!plays(false, Some(&marker)));
        // A first run of the week with --sample writes the marker too: the next run without it does not play
        std::fs::remove_file(&marker).expect("delete the marker");
        assert!(plays(true, Some(&marker)));
        assert!(!plays(false, Some(&marker)));
        // No place for a marker (no HOME): only --sample
        assert!(plays(true, None) && !plays(false, None));
        std::fs::remove_dir_all(&dir).expect("clean up");
    }

    #[test]
    fn sample_is_written_fresh_every_time() {
        let dir = files::test_dir("sample");
        let path = dir.join("roh-cal").join("sample.md");
        let today = jiff::civil::date(2026, 10, 20);
        // The folder does not exist yet: it is created, and the copy is the sample moved to today's week
        assert_eq!(
            write_sample(Some(path.clone()), today).expect("write"),
            path
        );
        assert_eq!(
            std::fs::read_to_string(&path).expect("read"),
            sample::text(today)
        );
        // What was changed in the last copy is gone the next time
        std::fs::write(&path, "- [x] Checked off in the last copy\n").expect("change");
        write_sample(Some(path.clone()), today).expect("write again");
        assert_eq!(
            std::fs::read_to_string(&path).expect("read"),
            sample::text(today)
        );
        // No HOME → an error
        assert!(write_sample(None, today).is_err());
        std::fs::remove_dir_all(&dir).expect("clean up");
    }
}
