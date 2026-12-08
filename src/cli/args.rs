//! Zero-dependency CLI argument parser and help/version text for `yalda-calendar`.

use crate::calendar::CalendarMode;
pub use crate::theme::{CompactLayout, DisplayMode};

/// Resolved or CLI-supplied options for compact and inline modes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CompactOptions {
    /// Explicit layout override (`-d`/`-m`/`-s`), if any.
    pub layout: Option<CompactLayout>,
    /// Explicit primary calendar override (`-g`/`-j`), if any.
    pub primary_calendar: Option<CalendarMode>,
    /// Show previous, current, and next months (`-3`).
    pub three_months: bool,
    /// Show whole-year view (`-y`).
    pub whole_year: bool,
    /// Include month events below the grid (`-e`).
    pub show_events: Option<bool>,
    /// Print one-line today summary above the grid (`-t`).
    pub show_today_line: bool,
    /// Forced output width (`-w N`), if any.
    pub width_override: Option<u16>,
    /// Raw date target tokens (`12`, `azar 1405`, `next 2`, etc.).
    pub target_tokens: Vec<String>,
}

/// Output format for non-interactive CLI subcommands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputFormat {
    /// Human-readable text (colored on a TTY, plain when piped).
    #[default]
    Text,
    /// Plain machine-readable JSON with zero ANSI escape codes.
    Json,
}

/// Topic for CLI help output (`-h`, `--help`, or `<subcommand> --help`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpTopic {
    /// Concise ~20-line summary (`-h`).
    Short,
    /// Full grouped option reference (`--help` / `help`).
    Long,
    /// Focused help for a specific subcommand (`<subcommand> --help`).
    Subcommand(SubcommandHelp),
}

/// Subcommands with dedicated `--help` output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubcommandHelp {
    Events,
    Month,
    Convert,
    Today,
    Full,
}

/// Parsed top-level command for `yalda-calendar` and `ycal`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliCommand {
    /// No arguments supplied: resolve default mode from settings / executable name.
    Interactive,
    /// Explicit or flag-triggered full-screen TUI mode (`-f` / `--full` / `f` / `full`).
    FullScreen,
    /// Non-interactive compact calendar mode (`-c` / `--compact` / compact flags or targets).
    Compact(CompactOptions),
    /// Compact inline interactive mode (`-i` / `--inline`).
    InlineInteractive(CompactOptions),
    /// Print today's date in both calendars.
    Today { format: OutputFormat },
    /// Convert an explicit Gregorian or Jalali date to the other calendar.
    Convert {
        calendar: CalendarMode,
        date: String,
        format: OutputFormat,
    },
    /// List events in chronological order over `[from, from + days]`.
    Events {
        from: Option<String>,
        days: u16,
        format: OutputFormat,
    },
    /// Print a static, non-interactive dual-calendar month grid.
    Month {
        calendar: Option<CalendarMode>,
        month: Option<String>,
        format: OutputFormat,
    },
    /// Print CLI usage help and exit `0`.
    Help(HelpTopic),
    /// Print version string and exit `0`.
    Version,
}

/// Returns concise English short CLI help (`-h`, <= 22 lines).
#[must_use]
pub fn short_help_text() -> &'static str {
    concat!(
        "Yalda Calendar - Dual Gregorian & Jalali terminal calendar\n\n",
        "Usage: ycal [OPTIONS] [TARGET]\n",
        "       ycal <COMMAND> [ARGS]\n\n",
        "Commands:\n",
        "  today, t   events, e   month, m   full, f   convert\n\n",
        "Options:\n",
        "  -j, --jalali     Jalali primary      -g, --gregorian  Gregorian primary\n",
        "  -3               3-month view        -y, --year       Whole-year view\n",
        "  -e, --events     Show events         -f, --full       Full-screen TUI\n",
        "      --json       JSON output         -h, --help       Print help\n",
        "  -V, --version    Print version\n\n",
        "Examples:\n",
        "  ycal -3e           3-month view with events\n",
        "  ycal azar 1405     Jump to Azar 1405\n\n",
        "See 'man ycal' for more."
    )
}

/// Returns full grouped English CLI help (`--help`).
#[must_use]
pub fn long_help_text() -> &'static str {
    concat!(
        "Yalda Calendar - Dual Gregorian & Jalali terminal calendar\n\n",
        "Usage: ycal [OPTIONS] [TARGET]\n",
        "       ycal <COMMAND> [ARGS]\n\n",
        "Commands:\n",
        "  today, t    Print today's date in both calendars\n",
        "  events, e   List upcoming cultural and civic events\n",
        "  month, m    Print a static dual-calendar month grid\n",
        "  full, f     Launch full-screen interactive TUI\n",
        "  convert     Convert a date between Gregorian and Jalali\n",
        "  help        Print this help (or 'help <COMMAND>')\n\n",
        "Mode:\n",
        "  -c, --compact      Non-interactive scrollback calendar (default for ycal)\n",
        "  -f, --full         Full-screen interactive TUI (default for yalda-calendar)\n",
        "  -i, --inline       Compact inline interactive mode\n\n",
        "Layout:\n",
        "  -d, --dual         Dual layout: side-by-side Gregorian and Jalali grids\n",
        "  -m, --merged       Merged layout: single grid with secondary dates in each cell\n",
        "  -s, --single       Single layout: primary calendar grid only\n\n",
        "Calendar:\n",
        "  -g, --gregorian    Use Gregorian as the primary calendar\n",
        "  -j, --jalali       Use Jalali (Persian) as the primary calendar\n\n",
        "Range:\n",
        "  -3                 Show three months (previous, current, and next)\n",
        "  -y, --year         Show the full 12-month year view\n\n",
        "Other:\n",
        "  -e, --events       Show events below the calendar\n",
        "  -t, --today        Print a one-line today summary above the calendar\n",
        "  -w, --width <N>    Force output width in columns\n",
        "      --json         Output JSON (supported by today, events, month, convert)\n",
        "  -h, --help         Print short ('-h') or full ('--help') help\n",
        "  -V, --version      Print version information\n\n",
        "Examples:\n",
        "  ycal -3e           3-month view with events\n",
        "  ycal azar 1405     Jump to Azar 1405\n",
        "  ycal events --days 14 --json\n\n",
        "See 'man ycal' for more."
    )
}

/// Returns focused English help for a specific subcommand (`<COMMAND> --help`).
#[must_use]
pub fn subcommand_help_text(sub: SubcommandHelp) -> &'static str {
    match sub {
        SubcommandHelp::Events => concat!(
            "List upcoming cultural and civic events\n\n",
            "Usage: ycal events [OPTIONS]\n\n",
            "Aliases: e\n\n",
            "Options:\n",
            "      --from <DATE>  Start date (default: today; e.g. 2026-12-07)\n",
            "      --days <N>     Number of days to include, 0..=3650 (default: 30)\n",
            "      --json         Output machine-readable JSON\n",
            "  -h, --help         Print help"
        ),
        SubcommandHelp::Month => concat!(
            "Print a static dual-calendar month grid\n\n",
            "Usage: ycal month [OPTIONS] [TARGET]\n\n",
            "Aliases: m\n\n",
            "Arguments:\n",
            "  [TARGET]  Month or date target (e.g. 2026-12, 1405-09, azar 1405)\n\n",
            "Options:\n",
            "  -g, --gregorian  Use Gregorian as the primary calendar\n",
            "  -j, --jalali     Use Jalali (Persian) as the primary calendar\n",
            "      --json       Output machine-readable JSON\n",
            "  -h, --help       Print help"
        ),
        SubcommandHelp::Convert => concat!(
            "Convert a date between Gregorian and Jalali calendars\n\n",
            "Usage: ycal convert (-g | -j) <DATE> [--json]\n\n",
            "Arguments:\n",
            "  <DATE>  Date to convert (e.g. 1405-09-16, or g:/j: prefix)\n\n",
            "Options:\n",
            "  -g, --gregorian  Interpret <DATE> as Gregorian\n",
            "  -j, --jalali     Interpret <DATE> as Jalali\n",
            "      --json       Output machine-readable JSON\n",
            "  -h, --help       Print help"
        ),
        SubcommandHelp::Today => concat!(
            "Print today's date in both Gregorian and Jalali calendars\n\n",
            "Usage: ycal today [OPTIONS]\n\n",
            "Aliases: t\n\n",
            "Options:\n",
            "      --json  Output machine-readable JSON\n",
            "  -h, --help  Print help"
        ),
        SubcommandHelp::Full => concat!(
            "Launch the full-screen interactive calendar TUI\n\n",
            "Usage: ycal full\n\n",
            "Aliases: f\n\n",
            "Options:\n",
            "  -h, --help  Print help"
        ),
    }
}

/// Returns the rendered help text for a [`HelpTopic`].
#[must_use]
pub fn help_for_topic(topic: HelpTopic) -> &'static str {
    match topic {
        HelpTopic::Short => short_help_text(),
        HelpTopic::Long => long_help_text(),
        HelpTopic::Subcommand(sub) => subcommand_help_text(sub),
    }
}

/// Returns full English CLI usage help (alias for [`long_help_text`]).
#[must_use]
pub fn help_text() -> &'static str {
    long_help_text()
}

/// Returns the application version line.
#[must_use]
pub fn version_text() -> String {
    format!("yalda-calendar {}", env!("CARGO_PKG_VERSION"))
}

/// Parses command-line arguments (excluding `argv[0]`).
///
/// # Errors
///
/// Returns a short, friendly English error message for unknown flags, missing values,
/// or ambiguous `convert` inputs.
pub fn parse_args(args: &[String]) -> Result<CliCommand, String> {
    if args.is_empty() {
        return Ok(CliCommand::Interactive);
    }

    match args[0].as_str() {
        "--help" => Ok(CliCommand::Help(HelpTopic::Long)),
        "-h" => Ok(CliCommand::Help(HelpTopic::Short)),
        "help" => match args.get(1).map(String::as_str) {
            Some("events" | "e") => Ok(CliCommand::Help(HelpTopic::Subcommand(
                SubcommandHelp::Events,
            ))),
            Some("month" | "m") => Ok(CliCommand::Help(HelpTopic::Subcommand(
                SubcommandHelp::Month,
            ))),
            Some("convert") => Ok(CliCommand::Help(HelpTopic::Subcommand(
                SubcommandHelp::Convert,
            ))),
            Some("today" | "t") => Ok(CliCommand::Help(HelpTopic::Subcommand(
                SubcommandHelp::Today,
            ))),
            Some("full" | "f") => Ok(CliCommand::Help(HelpTopic::Subcommand(
                SubcommandHelp::Full,
            ))),
            _ => Ok(CliCommand::Help(HelpTopic::Long)),
        },
        "--version" | "-V" => Ok(CliCommand::Version),
        "today" | "t" => parse_today(&args[1..]),
        "convert" => parse_convert(&args[1..]),
        "events" | "e" => parse_events(&args[1..]),
        "month" | "m" => parse_month(&args[1..]),
        "full" | "f" => match args.get(1).map(String::as_str) {
            Some("--help" | "-h") => Ok(CliCommand::Help(HelpTopic::Subcommand(
                SubcommandHelp::Full,
            ))),
            Some(other) => Err(format!(
                "Unexpected argument '{other}' after '{}'. Try --help.",
                args[0]
            )),
            None => Ok(CliCommand::FullScreen),
        },
        _ => parse_compact_or_mode_flags(args),
    }
}

fn parse_compact_or_mode_flags(args: &[String]) -> Result<CliCommand, String> {
    let mut mode: Option<DisplayMode> = None;
    let mut opts = CompactOptions::default();

    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "--help" => return Ok(CliCommand::Help(HelpTopic::Long)),
            "-h" => return Ok(CliCommand::Help(HelpTopic::Short)),
            "--version" | "-V" => return Ok(CliCommand::Version),
            "--compact" => mode = Some(DisplayMode::Compact),
            "--full" => mode = Some(DisplayMode::FullScreen),
            "--inline" => mode = Some(DisplayMode::CompactInteractive),
            "--dual" => opts.layout = Some(CompactLayout::Dual),
            "--merged" => opts.layout = Some(CompactLayout::Merged),
            "--single" => opts.layout = Some(CompactLayout::Single),
            "--gregorian" => opts.primary_calendar = Some(CalendarMode::GregorianPrimary),
            "--jalali" => opts.primary_calendar = Some(CalendarMode::JalaliPrimary),
            "--events" => opts.show_events = Some(true),
            "--today" => opts.show_today_line = true,
            "--year" => opts.whole_year = true,
            "--width" => {
                i += 1;
                let val = args
                    .get(i)
                    .ok_or_else(|| "Missing width after '--width'".to_owned())?;
                opts.width_override = Some(parse_positive_width(val)?);
            }
            _ if arg.starts_with("--width=") => {
                let val = &arg["--width=".len()..];
                opts.width_override = Some(parse_positive_width(val)?);
            }
            _ if arg.starts_with("--") => {
                return Err(format!("Unknown option '{arg}'. Try --help."));
            }
            _ if arg.starts_with('-') && arg.len() > 1 => {
                let mut chars = arg[1..].chars().peekable();
                while let Some(ch) = chars.next() {
                    match ch {
                        'c' => mode = Some(DisplayMode::Compact),
                        'f' => mode = Some(DisplayMode::FullScreen),
                        'i' => mode = Some(DisplayMode::CompactInteractive),
                        'd' => opts.layout = Some(CompactLayout::Dual),
                        'm' => opts.layout = Some(CompactLayout::Merged),
                        's' => opts.layout = Some(CompactLayout::Single),
                        'g' => opts.primary_calendar = Some(CalendarMode::GregorianPrimary),
                        'j' => opts.primary_calendar = Some(CalendarMode::JalaliPrimary),
                        '3' => opts.three_months = true,
                        'y' => opts.whole_year = true,
                        'e' => opts.show_events = Some(true),
                        't' => opts.show_today_line = true,
                        'h' => return Ok(CliCommand::Help(HelpTopic::Short)),
                        'V' => return Ok(CliCommand::Version),
                        'w' => {
                            let rest: String = chars.collect();
                            let val = if rest.is_empty() {
                                i += 1;
                                args.get(i)
                                    .ok_or_else(|| "Missing width after '-w'".to_owned())?
                                    .clone()
                            } else {
                                rest
                            };
                            opts.width_override = Some(parse_positive_width(&val)?);
                            break;
                        }
                        '0'..='9' => {
                            return Err(format!(
                                "Unknown option '-{ch}' in '{arg}' (use 'prev N' for relative months). Try --help."
                            ));
                        }
                        _ => return Err(format!("Unknown option '-{ch}' in '{arg}'. Try --help.")),
                    }
                }
            }
            "-" => return Err("Unknown option '-'. Try --help.".to_owned()),
            positional => opts.target_tokens.push(positional.to_owned()),
        }
        i += 1;
    }

    match mode {
        Some(DisplayMode::FullScreen) => Ok(CliCommand::FullScreen),
        Some(DisplayMode::CompactInteractive) => Ok(CliCommand::InlineInteractive(opts)),
        Some(DisplayMode::Compact) | None => Ok(CliCommand::Compact(opts)),
    }
}

fn parse_positive_width(raw: &str) -> Result<u16, String> {
    let w = raw
        .trim()
        .parse::<u16>()
        .map_err(|_| format!("Invalid width '{raw}'; expected positive integer."))?;
    if w == 0 {
        return Err("Width must be at least 1 column.".to_owned());
    }
    Ok(w)
}

fn parse_today(args: &[String]) -> Result<CliCommand, String> {
    let mut format = OutputFormat::Text;
    for arg in args {
        match arg.as_str() {
            "--help" | "-h" => {
                return Ok(CliCommand::Help(HelpTopic::Subcommand(
                    SubcommandHelp::Today,
                )))
            }
            "--json" => format = OutputFormat::Json,
            other => return Err(format!("Unknown option '{other}' for 'today'. Try --help.")),
        }
    }
    Ok(CliCommand::Today { format })
}

fn parse_convert(args: &[String]) -> Result<CliCommand, String> {
    let mut calendar: Option<CalendarMode> = None;
    let mut date: Option<String> = None;
    let mut format = OutputFormat::Text;

    for arg in args {
        match arg.as_str() {
            "--help" | "-h" => {
                return Ok(CliCommand::Help(HelpTopic::Subcommand(
                    SubcommandHelp::Convert,
                )))
            }
            "--json" => format = OutputFormat::Json,
            "--gregorian" | "-g" => {
                if calendar == Some(CalendarMode::JalaliPrimary) {
                    return Err("Cannot specify both --gregorian and --jalali".to_owned());
                }
                calendar = Some(CalendarMode::GregorianPrimary);
            }
            "--jalali" | "-j" => {
                if calendar == Some(CalendarMode::GregorianPrimary) {
                    return Err("Cannot specify both --gregorian and --jalali".to_owned());
                }
                calendar = Some(CalendarMode::JalaliPrimary);
            }
            other if other.starts_with('-') => {
                return Err(format!(
                    "Unknown option '{other}' for 'convert'. Try --help."
                ));
            }
            raw_date => {
                if date.is_some() {
                    return Err(format!("Unexpected extra argument '{raw_date}'"));
                }
                date = Some(raw_date.to_owned());
            }
        }
    }

    let raw = date.ok_or_else(|| {
        "Missing date for 'convert'. Example: yalda-calendar convert --jalali 1405-09-16".to_owned()
    })?;

    if let Some(rest) = raw.strip_prefix("g:").or_else(|| raw.strip_prefix("G:")) {
        if calendar == Some(CalendarMode::JalaliPrimary) {
            return Err("Conflicting calendar: --jalali flag with g: prefix".to_owned());
        }
        return Ok(CliCommand::Convert {
            calendar: CalendarMode::GregorianPrimary,
            date: rest.to_owned(),
            format,
        });
    }
    if let Some(rest) = raw.strip_prefix("j:").or_else(|| raw.strip_prefix("J:")) {
        if calendar == Some(CalendarMode::GregorianPrimary) {
            return Err("Conflicting calendar: --gregorian flag with j: prefix".to_owned());
        }
        return Ok(CliCommand::Convert {
            calendar: CalendarMode::JalaliPrimary,
            date: rest.to_owned(),
            format,
        });
    }

    let explicit_cal = calendar.ok_or_else(|| {
        "Source calendar must be explicit: use --gregorian (-g), --jalali (-j), or g:/j: prefix"
            .to_owned()
    })?;

    Ok(CliCommand::Convert {
        calendar: explicit_cal,
        date: raw,
        format,
    })
}

fn parse_events(args: &[String]) -> Result<CliCommand, String> {
    let mut from: Option<String> = None;
    let mut days: u16 = 30;
    let mut format = OutputFormat::Text;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                return Ok(CliCommand::Help(HelpTopic::Subcommand(
                    SubcommandHelp::Events,
                )))
            }
            "--json" => format = OutputFormat::Json,
            "--from" => {
                i += 1;
                let val = args
                    .get(i)
                    .ok_or_else(|| "Missing date after '--from'".to_owned())?;
                from = Some(val.clone());
            }
            "--days" => {
                i += 1;
                let val = args
                    .get(i)
                    .ok_or_else(|| "Missing number after '--days'".to_owned())?;
                let parsed: i64 = val.parse().map_err(|_| {
                    format!("Invalid --days value '{val}'; expected a positive integer")
                })?;
                if !(0..=3650).contains(&parsed) {
                    return Err("--days must be between 0 and 3650".to_owned());
                }
                days = parsed as u16;
            }
            other => {
                return Err(format!(
                    "Unknown argument '{other}' for 'events'. Try --help."
                ))
            }
        }
        i += 1;
    }

    Ok(CliCommand::Events { from, days, format })
}

fn parse_month(args: &[String]) -> Result<CliCommand, String> {
    let mut calendar: Option<CalendarMode> = None;
    let mut month: Option<String> = None;
    let mut format = OutputFormat::Text;

    for arg in args {
        match arg.as_str() {
            "--help" | "-h" => {
                return Ok(CliCommand::Help(HelpTopic::Subcommand(
                    SubcommandHelp::Month,
                )))
            }
            "--json" => format = OutputFormat::Json,
            "--gregorian" | "-g" => {
                if calendar == Some(CalendarMode::JalaliPrimary) {
                    return Err("Cannot specify both --gregorian and --jalali".to_owned());
                }
                calendar = Some(CalendarMode::GregorianPrimary);
            }
            "--jalali" | "-j" => {
                if calendar == Some(CalendarMode::GregorianPrimary) {
                    return Err("Cannot specify both --gregorian and --jalali".to_owned());
                }
                calendar = Some(CalendarMode::JalaliPrimary);
            }
            other if other.starts_with('-') => {
                return Err(format!("Unknown option '{other}' for 'month'. Try --help."));
            }
            raw_month => {
                if month.is_some() {
                    return Err(format!("Unexpected extra argument '{raw_month}'"));
                }
                month = Some(raw_month.to_owned());
            }
        }
    }

    Ok(CliCommand::Month {
        calendar,
        month,
        format,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|x| (*x).to_owned()).collect()
    }

    #[test]
    fn empty_args_launch_interactive_and_help_version_work() {
        assert_eq!(parse_args(&s(&[])).unwrap(), CliCommand::Interactive);
        assert_eq!(
            parse_args(&s(&["-h"])).unwrap(),
            CliCommand::Help(HelpTopic::Short)
        );
        assert_eq!(
            parse_args(&s(&["--help"])).unwrap(),
            CliCommand::Help(HelpTopic::Long)
        );
        assert_eq!(
            parse_args(&s(&["help"])).unwrap(),
            CliCommand::Help(HelpTopic::Long)
        );
        assert_eq!(
            parse_args(&s(&["events", "--help"])).unwrap(),
            CliCommand::Help(HelpTopic::Subcommand(SubcommandHelp::Events))
        );
        assert_eq!(
            parse_args(&s(&["e", "-h"])).unwrap(),
            CliCommand::Help(HelpTopic::Subcommand(SubcommandHelp::Events))
        );
        assert_eq!(
            parse_args(&s(&["month", "--help"])).unwrap(),
            CliCommand::Help(HelpTopic::Subcommand(SubcommandHelp::Month))
        );
        assert_eq!(
            parse_args(&s(&["convert", "--help"])).unwrap(),
            CliCommand::Help(HelpTopic::Subcommand(SubcommandHelp::Convert))
        );
        assert_eq!(
            parse_args(&s(&["today", "--help"])).unwrap(),
            CliCommand::Help(HelpTopic::Subcommand(SubcommandHelp::Today))
        );
        assert_eq!(
            parse_args(&s(&["full", "--help"])).unwrap(),
            CliCommand::Help(HelpTopic::Subcommand(SubcommandHelp::Full))
        );
        assert_eq!(parse_args(&s(&["-V"])).unwrap(), CliCommand::Version);
    }

    #[test]
    fn convert_requires_explicit_calendar() {
        assert!(parse_args(&s(&["convert", "2026-12-07"])).is_err());
        assert_eq!(
            parse_args(&s(&["convert", "--jalali", "1405-09-16"])).unwrap(),
            CliCommand::Convert {
                calendar: CalendarMode::JalaliPrimary,
                date: "1405-09-16".to_owned(),
                format: OutputFormat::Text,
            }
        );
        assert_eq!(
            parse_args(&s(&["convert", "g:2026-12-07", "--json"])).unwrap(),
            CliCommand::Convert {
                calendar: CalendarMode::GregorianPrimary,
                date: "2026-12-07".to_owned(),
                format: OutputFormat::Json,
            }
        );
    }

    #[test]
    fn events_and_month_parse_options() {
        assert_eq!(
            parse_args(&s(&["events", "--from", "2026-12-07", "--days", "14"])).unwrap(),
            CliCommand::Events {
                from: Some("2026-12-07".to_owned()),
                days: 14,
                format: OutputFormat::Text,
            }
        );
        assert!(parse_args(&s(&["events", "--days", "-5"])).is_err());
        assert_eq!(
            parse_args(&s(&["month", "-j", "1405-09"])).unwrap(),
            CliCommand::Month {
                calendar: Some(CalendarMode::JalaliPrimary),
                month: Some("1405-09".to_owned()),
                format: OutputFormat::Text,
            }
        );
    }

    #[test]
    fn combinable_flags_last_wins_aliases_and_help_fit_one_screen() {
        assert_eq!(
            parse_args(&s(&["-3e", "-jy", "-w", "60", "azar", "1405"])).unwrap(),
            CliCommand::Compact(CompactOptions {
                layout: None,
                primary_calendar: Some(CalendarMode::JalaliPrimary),
                three_months: true,
                whole_year: true,
                show_events: Some(true),
                show_today_line: false,
                width_override: Some(60),
                target_tokens: s(&["azar", "1405"]),
            })
        );
        // Last conflicting flag wins for mode, layout, and calendar
        assert_eq!(
            parse_args(&s(&["-c", "-f"])).unwrap(),
            CliCommand::FullScreen
        );
        assert_eq!(
            parse_args(&s(&["-f", "-c", "-d", "-s", "-g", "-j"])).unwrap(),
            CliCommand::Compact(CompactOptions {
                layout: Some(CompactLayout::Single),
                primary_calendar: Some(CalendarMode::JalaliPrimary),
                ..CompactOptions::default()
            })
        );
        // Short subcommand aliases
        assert_eq!(
            parse_args(&s(&["t", "--json"])).unwrap(),
            CliCommand::Today {
                format: OutputFormat::Json
            }
        );
        assert_eq!(parse_args(&s(&["f"])).unwrap(), CliCommand::FullScreen);
        assert!(matches!(
            parse_args(&s(&["e"])).unwrap(),
            CliCommand::Events { .. }
        ));
        assert!(matches!(
            parse_args(&s(&["m"])).unwrap(),
            CliCommand::Month { .. }
        ));
        // Negative numeric shorthand like -2 is rejected
        assert!(parse_args(&s(&["-2"])).is_err());

        // Short help fits in <= 22 lines and includes required sections
        let short = short_help_text();
        assert!(
            short.lines().count() <= 22,
            "short help has {} lines",
            short.lines().count()
        );
        assert!(short.contains("Usage:"));
        assert!(short.contains("today, t"));
        assert!(short.contains("See 'man ycal' for more."));

        // Long help groups all options under Mode / Layout / Calendar / Range / Other
        let long = long_help_text();
        for group in ["Mode:", "Layout:", "Calendar:", "Range:", "Other:"] {
            assert!(long.contains(group), "missing group {group}");
        }
        assert!(long.contains("Dual layout:"));
        assert!(long.contains("Merged layout:"));
        assert!(long.contains("Single layout:"));
        let convert_pos = long.find("convert").unwrap();
        let month_pos = long.find("month").unwrap();
        assert!(convert_pos > month_pos);
    }
}
