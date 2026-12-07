//! Zero-dependency CLI argument parser and help/version text for `yalda-calendar`.

use crate::calendar::CalendarMode;

/// Output format for non-interactive CLI subcommands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputFormat {
    /// Human-readable text (colored on a TTY, plain when piped).
    #[default]
    Text,
    /// Plain machine-readable JSON with zero ANSI escape codes.
    Json,
}

/// Parsed top-level command for `yalda-calendar`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliCommand {
    /// No arguments supplied: launch interactive TUI.
    Interactive,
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

/// Returns concise English CLI usage help.
#[must_use]
pub fn help_text() -> &'static str {
    concat!(
        "Yalda Calendar - Dual Gregorian & Jalali terminal calendar\n\n",
        "USAGE:\n",
        "  yalda-calendar                       Launch interactive TUI\n",
        "  yalda-calendar today [--json]        Print today's date in both calendars\n",
        "  yalda-calendar convert (-g|--gregorian | -j|--jalali) <YYYY-MM-DD> [--json]\n",
        "  yalda-calendar convert (g:|j:)<YYYY-MM-DD> [--json]\n",
        "  yalda-calendar events [--from <DATE>] [--days <N>] [--json]\n",
        "  yalda-calendar month [-g|--gregorian | -j|--jalali] [<YYYY-MM>] [--json]\n",
        "  yalda-calendar --help | -h           Show this help message\n",
        "  yalda-calendar --version | -V        Show version\n"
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
        "today" => parse_today(&args[1..]),
        "convert" => parse_convert(&args[1..]),
        "events" => parse_events(&args[1..]),
        "month" => parse_month(&args[1..]),
        other if other.starts_with('-') => Err(format!("Unknown option '{other}'. Try --help.")),
        other => Err(format!("Unknown command '{other}'. Try --help.")),
    }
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
}
