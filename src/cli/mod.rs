//! Non-interactive CLI one-shot commands (`today`, `convert`, `events`, `month`).

pub mod args;
pub mod compact;
pub mod json;
pub mod version;

use std::io::IsTerminal;

use ratatui::style::Style;
use unicode_width::UnicodeWidthStr;

use crate::calendar::{
    parse_jump_date, today, CalendarMode, DualDate, GregorianDate, JalaliDate, MonthGrid,
    ViewSettings, Weekday,
};
use crate::events::EventStore;
use crate::theme::{paint_ansi, ColorCapability, ResolvedTheme, ThemeSettings};

pub use args::{
    help_for_topic, help_text, long_help_text, parse_args, short_help_text, subcommand_help_text,
    version_text, CliCommand, CompactOptions, DisplayMode, HelpTopic, OutputFormat, SubcommandHelp,
};

struct CliColorizer {
    use_color: bool,
    theme: ResolvedTheme,
}

impl CliColorizer {
    fn from_env(is_tty: bool) -> Self {
        let cap = if is_tty {
            ColorCapability::detect_from_env()
        } else {
            ColorCapability::Monochrome
        };
        let theme = ThemeSettings::load_default(cap).resolved;
        Self {
            use_color: is_tty && cap != ColorCapability::Monochrome,
            theme,
        }
    }

    fn paint(&self, style: Style, text: &str) -> String {
        if self.use_color {
            paint_ansi(style, text)
        } else {
            text.to_owned()
        }
    }
}

/// Executes a non-interactive [`CliCommand`] and returns formatted stdout output.
///
/// # Errors
///
/// Returns a short, friendly English error message if arguments, dates, or ranges are invalid.
pub fn execute_command(cmd: CliCommand) -> Result<String, String> {
    let is_tty = std::io::stdout().is_terminal();
    execute_command_with_tty(cmd, is_tty)
}

/// Executes a [`CliCommand`] with an explicit `is_tty` flag (unit/integration-test friendly).
///
/// # Errors
///
/// Returns a short, friendly English error message on invalid input.
pub fn execute_command_with_tty(cmd: CliCommand, is_tty: bool) -> Result<String, String> {
    let colorizer = CliColorizer::from_env(is_tty);
    match cmd {
        CliCommand::Interactive | CliCommand::FullScreen | CliCommand::InlineInteractive(_) => {
            Err("Interactive mode cannot run as a one-shot command".to_owned())
        }
        CliCommand::Compact(opts) => {
            let cap = if is_tty {
                ColorCapability::detect_from_env()
            } else {
                ColorCapability::Monochrome
            };
            let settings = crate::theme::AppSettings::load_default(cap);
            for w in &settings.warnings {
                eprintln!("{w}");
            }
            let local_today = today().map_err(|e| e.to_string())?;
            let (events, event_warnings) = EventStore::load_default();
            for w in &event_warnings {
                eprintln!("{w}");
            }
            let width = compact::resolve_output_width(opts.width_override, is_tty);
            compact::render_compact_with(&opts, &settings, local_today, &events, width, is_tty)
        }
        CliCommand::Help(topic) => Ok(help_for_topic(topic).to_owned()),
        CliCommand::Version => {
            if colorizer.use_color {
                Ok(version::render_version_banner())
            } else {
                Ok(version_text())
            }
        }
        CliCommand::Today { format } => {
            let d = today().map_err(|e| e.to_string())?;
            Ok(format_dual_date(d, format, &colorizer))
        }
        CliCommand::Convert {
            calendar,
            date,
            format,
        } => {
            let d = parse_jump_date(&date, calendar)?;
            Ok(format_dual_date(d, format, &colorizer))
        }
        CliCommand::Events { from, days, format } => {
            let start = match from {
                Some(raw) => parse_jump_date(&raw, CalendarMode::GregorianPrimary)?,
                None => today().map_err(|e| e.to_string())?,
            };
            let (store, _) = EventStore::load_default();
            let occs = store.upcoming_events(start, days);
            match format {
                OutputFormat::Json => Ok(json::events_json(start, days, &occs)),
                OutputFormat::Text => {
                    if occs.is_empty() {
                        return Ok(format!(
                            "No events between {:04}-{:02}-{:02} and +{} days.",
                            start.gregorian.year(),
                            start.gregorian.month(),
                            start.gregorian.day(),
                            days
                        ));
                    }
                    let mut lines = Vec::with_capacity(occs.len());
                    for occ in &occs {
                        let g = occ.date.gregorian;
                        let j = occ.date.jalali;
                        let j_name = JalaliDate::month_name(j.month()).map_or("", |n| n.en);
                        let g_part = colorizer.paint(
                            colorizer.theme.gregorian_text,
                            &format!("{:04}-{:02}-{:02}", g.year(), g.month(), g.day()),
                        );
                        let j_part = colorizer.paint(
                            colorizer.theme.jalali_text,
                            &format!("{:02} {}", j.day(), j_name),
                        );
                        let cat_part = colorizer.paint(
                            colorizer.theme.category_style(occ.event.category),
                            &format!("[{}]", occ.event.category.label()),
                        );
                        let fa_suffix = occ
                            .event
                            .name_fa
                            .as_deref()
                            .map_or_else(String::new, |fa| format!(" ({fa})"));
                        lines.push(format!(
                            "{g_part} / {j_part}  {cat_part} {}{fa_suffix}",
                            occ.event.name_en
                        ));
                    }
                    Ok(lines.join("\n"))
                }
            }
        }
        CliCommand::Month {
            calendar,
            month,
            format,
        } => {
            let cap = if is_tty {
                ColorCapability::detect_from_env()
            } else {
                ColorCapability::Monochrome
            };
            let app_settings = crate::theme::AppSettings::load_default(cap);
            for w in &app_settings.warnings {
                eprintln!("{w}");
            }
            let now = today().map_err(|e| e.to_string())?;
            let effective_cal = calendar.or(app_settings.primary_calendar);
            let (mode, year, m) = resolve_month_target(effective_cal, month.as_deref(), now)?;
            let mut settings = ViewSettings::default();
            if let Some(ws) = app_settings.week_start {
                settings.gregorian_week_start = ws;
            }
            if app_settings.persian_digits {
                settings.digit_style = crate::calendar::DigitStyle::Persian;
            }
            let grid = match mode {
                CalendarMode::GregorianPrimary => {
                    MonthGrid::build_gregorian(year, m, now, &settings)
                        .map_err(|e| e.to_string())?
                }
                CalendarMode::JalaliPrimary => {
                    MonthGrid::build_jalali(year, m, now, &settings).map_err(|e| e.to_string())?
                }
            };
            match format {
                OutputFormat::Json => Ok(json::month_json(&grid)),
                OutputFormat::Text => {
                    let (store, event_warnings) = EventStore::load_default();
                    for w in &event_warnings {
                        eprintln!("{w}");
                    }
                    Ok(format_static_month(&grid, &store, &colorizer))
                }
            }
        }
    }
}

fn format_dual_date(dual: DualDate, format: OutputFormat, colorizer: &CliColorizer) -> String {
    if format == OutputFormat::Json {
        return json::dual_date_json(dual);
    }
    let g = dual.gregorian;
    let j = dual.jalali;
    let g_month = GregorianDate::month_name(g.month()).unwrap_or("");
    let j_names = JalaliDate::month_name(j.month());
    let j_en = j_names.as_ref().map_or("", |n| n.en);
    let j_fa = j_names.as_ref().map_or("", |n| n.fa);
    let w = dual.weekday.name().en;

    let g_str = colorizer.paint(
        colorizer.theme.gregorian_text,
        &format!(
            "{w}, {:04}-{:02}-{:02} ({g_month} {})",
            g.year(),
            g.month(),
            g.day(),
            g.day()
        ),
    );
    let j_str = colorizer.paint(
        colorizer.theme.jalali_text,
        &format!(
            "{:04}-{:02}-{:02} ({} {j_en} / {j_fa})",
            j.year(),
            j.month(),
            j.day(),
            j.day()
        ),
    );
    format!("{g_str}  |  {j_str}")
}

fn resolve_month_target(
    calendar: Option<CalendarMode>,
    raw_month: Option<&str>,
    now: DualDate,
) -> Result<(CalendarMode, i32, u8), String> {
    let Some(raw) = raw_month else {
        let mode = calendar.unwrap_or(CalendarMode::GregorianPrimary);
        return Ok(match mode {
            CalendarMode::GregorianPrimary => (mode, now.gregorian.year(), now.gregorian.month()),
            CalendarMode::JalaliPrimary => (mode, now.jalali.year(), now.jalali.month()),
        });
    };

    let trimmed = raw.trim();
    let (mode, ym) = if let Some(rest) = trimmed
        .strip_prefix("g:")
        .or_else(|| trimmed.strip_prefix("G:"))
    {
        if calendar == Some(CalendarMode::JalaliPrimary) {
            return Err("Conflicting calendar: --jalali flag with g: prefix".to_owned());
        }
        (CalendarMode::GregorianPrimary, rest.trim())
    } else if let Some(rest) = trimmed
        .strip_prefix("j:")
        .or_else(|| trimmed.strip_prefix("J:"))
    {
        if calendar == Some(CalendarMode::GregorianPrimary) {
            return Err("Conflicting calendar: --gregorian flag with j: prefix".to_owned());
        }
        (CalendarMode::JalaliPrimary, rest.trim())
    } else {
        (calendar.unwrap_or(CalendarMode::GregorianPrimary), trimmed)
    };

    let normalized = ym.replace('/', "-");
    let parts: Vec<&str> = normalized.split('-').collect();
    if parts.len() != 2 {
        return Err("Expected YYYY-MM (e.g. 2026-12 or -j 1405-09)".to_owned());
    }
    let year: i32 = parts[0]
        .parse()
        .map_err(|_| format!("Invalid year '{}'", parts[0]))?;
    let month: u8 = parts[1]
        .parse()
        .map_err(|_| format!("Invalid month '{}'", parts[1]))?;
    Ok((mode, year, month))
}

fn format_static_month(grid: &MonthGrid, store: &EventStore, colorizer: &CliColorizer) -> String {
    const INNER_W: usize = 55;
    let border_top = colorizer.paint(
        colorizer.theme.border_header,
        &format!("╭{}╮", "─".repeat(INNER_W)),
    );
    let border_mid = colorizer.paint(
        colorizer.theme.border_grid,
        &format!("├{}┤", "─".repeat(INNER_W)),
    );
    let border_bot = colorizer.paint(
        colorizer.theme.border_grid,
        &format!("╰{}╯", "─".repeat(INNER_W)),
    );
    let vbar = colorizer.paint(colorizer.theme.border_grid, "│");

    let primary_line = center_pad(&grid.header.primary_title, INNER_W);
    let secondary_line = center_pad(&grid.header.secondary_overlap, INNER_W);

    let mut out = Vec::new();
    out.push(border_top);
    out.push(format!(
        "{vbar}{}{vbar}",
        colorizer.paint(colorizer.theme.header_primary, &primary_line)
    ));
    out.push(format!(
        "{vbar}{}{vbar}",
        colorizer.paint(colorizer.theme.header_secondary, &secondary_line)
    ));
    out.push(border_mid);

    let weekday_cells: Vec<String> = grid
        .weekdays
        .iter()
        .map(|w| {
            let short = match w {
                Weekday::Saturday => "Sat",
                Weekday::Sunday => "Sun",
                Weekday::Monday => "Mon",
                Weekday::Tuesday => "Tue",
                Weekday::Wednesday => "Wed",
                Weekday::Thursday => "Thu",
                Weekday::Friday => "Fri",
            };
            format!("  {short}  ")
        })
        .collect();
    let weekday_row = center_pad(&weekday_cells.join(" "), INNER_W);
    out.push(format!(
        "{vbar}{}{vbar}",
        colorizer.paint(colorizer.theme.weekday_header, &weekday_row)
    ));

    let (min_g_year, max_g_year) = grid
        .weeks
        .iter()
        .flatten()
        .filter_map(|c| c.dual.map(|d| d.gregorian.year()))
        .fold((i32::MAX, i32::MIN), |(lo, hi), y| (lo.min(y), hi.max(y)));
    let year_events = if min_g_year <= max_g_year {
        store.events_in_gregorian_year_range(min_g_year, max_g_year)
    } else {
        std::collections::HashMap::new()
    };
    for week in &grid.weeks {
        let mut cells = Vec::with_capacity(7);
        for cell in week {
            let Some(dual) = cell.dual else {
                cells.push("       ".to_owned());
                continue;
            };
            let (p_num, s_num) = match grid.mode {
                CalendarMode::GregorianPrimary => (dual.gregorian.day(), dual.jalali.day()),
                CalendarMode::JalaliPrimary => (dual.jalali.day(), dual.gregorian.day()),
            };
            let has_event = year_events
                .get(&dual.gregorian)
                .is_some_and(|v| !v.is_empty());
            let marker = if has_event { "•" } else { " " };
            let raw_cell = format!(" {p_num:>2} {s_num:>2}{marker}");
            let styled = if cell.is_today {
                colorizer.paint(colorizer.theme.day_today, &raw_cell)
            } else if !cell.in_current_month {
                colorizer.paint(colorizer.theme.day_dimmed, &raw_cell)
            } else if cell.is_weekend {
                colorizer.paint(colorizer.theme.day_weekend, &raw_cell)
            } else {
                colorizer.paint(colorizer.theme.day_normal, &raw_cell)
            };
            cells.push(styled);
        }
        let row_body = cells.join(" ");
        out.push(format!("{vbar}{row_body}{vbar}"));
    }

    out.push(border_bot);
    out.join("\n")
}

fn center_pad(text: &str, width: usize) -> String {
    let w = text.width();
    if w >= width {
        return text.to_owned();
    }
    let total = width - w;
    let left = total / 2;
    let right = total - left;
    format!("{}{}{}", " ".repeat(left), text, " ".repeat(right))
}
