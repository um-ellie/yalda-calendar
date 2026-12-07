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
    Help,
    /// Print version string and exit `0`.
    Version,
}

/// Returns concise English CLI usage help (<= 24 lines for single-screen `ycal --help`).
#[must_use]
pub fn help_text() -> &'static str {
    concat!(
        "Yalda Calendar (ycal / yalda-calendar) - Dual Gregorian & Jalali calendar\n\n",
        "QUICK START:\n",
        "  ycal                 Compact calendar for this month (yalda-calendar: full-screen)\n",
        "  ycal -3e             3-month view with events        ycal -j     Jalali-primary\n",
        "  ycal azar 1405       Jump to Azar 1405               ycal next   Next month\n",
        "  ycal t | e | m | f   Short aliases for today / events / month / full\n\n",
        "MODES & FLAGS (last conflicting flag wins for mode, layout, and calendar):\n",
        "  -c, --compact        Non-interactive scrollback calendar\n",
        "  -f, --full           Full-screen interactive TUI\n",
        "  -i, --inline         Compact inline interactive mode (~10-12 lines)\n",
        "  -d / -m / -s         Force dual, merged, or single layout\n",
        "  -g / -j              Gregorian or Jalali primary calendar\n",
        "  -3 / -y / -e / -t    3-month / whole-year / events / today summary\n",
        "  -w <N>               Force output width in columns\n\n",
        "COMMANDS:\n",
        "  today (t) [--json]   events (e) [--from D] [--days N] [--json]\n",
        "  month (m) [-g|-j] [<TARGET>] [--json]    full (f)\n",
        "  -h, --help           Show this help        -V, --version   Show version\n",
        "  convert (-g|-j) <YYYY-MM-DD> [--json]    Convert a date between calendars"
    )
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
        "--help" | "-h" | "help" => Ok(CliCommand::Help),
        "--version" | "-V" => Ok(CliCommand::Version),
        "today" | "t" => parse_today(&args[1..]),
        "convert" => parse_convert(&args[1..]),
        "events" | "e" => parse_events(&args[1..]),
        "month" | "m" => parse_month(&args[1..]),
        "full" | "f" => {
            if args.len() > 1 {
                Err(format!(
                    "Unexpected argument '{}' after '{}'. Try --help.",
                    args[1], args[0]
                ))
            } else {
                Ok(CliCommand::FullScreen)
            }
        }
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
            "--help" | "-h" => return Ok(CliCommand::Help),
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
                        'h' => return Ok(CliCommand::Help),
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
            "--help" | "-h" => return Ok(CliCommand::Help),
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
            "--help" | "-h" => return Ok(CliCommand::Help),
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
            "--help" | "-h" => return Ok(CliCommand::Help),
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
            "--help" | "-h" => return Ok(CliCommand::Help),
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
        assert_eq!(parse_args(&s(&["--help"])).unwrap(), CliCommand::Help);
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

        // Help fits on one standard 80x24 screen and lists convert last
        let help = help_text();
        assert!(
            help.lines().count() <= 24,
            "help has {} lines",
            help.lines().count()
        );
        assert!(help.contains("QUICK START"));
        let convert_pos = help.find("convert").unwrap();
        let month_pos = help.find("month").unwrap();
        assert!(convert_pos > month_pos);
    }
}
