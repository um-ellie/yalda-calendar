//! TOML event file loading, config-directory seeding, and validation.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::calendar::{GregorianDate, JalaliDate};

use super::model::{CalendarEvent, DateRule, EventLoadReport};

/// Default shipped Jalali events TOML embedded as a seed template.
pub const DEFAULT_JALALI_TOML: &str = include_str!("../../data/events/jalali.toml");

/// Default shipped Gregorian events TOML embedded as a seed template.
pub const DEFAULT_GREGORIAN_TOML: &str = include_str!("../../data/events/gregorian.toml");

#[derive(Debug, Deserialize)]
struct EventFile {
    #[serde(default)]
    events: Vec<toml::Value>,
}

/// Returns the user events directory (`$XDG_CONFIG_HOME/yalda-calendar/events`
/// or `~/.config/yalda-calendar/events`).
#[must_use]
pub fn default_events_dir() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return Some(PathBuf::from(xdg).join("yalda-calendar").join("events"));
        }
    }
    std::env::var_os("HOME").map(|home| {
        PathBuf::from(home)
            .join(".config")
            .join("yalda-calendar")
            .join("events")
    })
}

/// Ensures `dir` exists and seeds default `jalali.toml` / `gregorian.toml`
/// if either file is missing.
///
/// # Errors
///
/// Returns an `io::Error` if creating the directory or writing seed files fails.
pub fn seed_default_events_dir(dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    let jalali_path = dir.join("jalali.toml");
    if !jalali_path.exists() {
        fs::write(&jalali_path, DEFAULT_JALALI_TOML)?;
    }
    let gregorian_path = dir.join("gregorian.toml");
    if !gregorian_path.exists() {
        fs::write(&gregorian_path, DEFAULT_GREGORIAN_TOML)?;
    }
    Ok(())
}

/// Loads all `.toml` event files from `dir`, collecting valid events and
/// friendly non-fatal error messages for any malformed file or entry.
#[must_use]
pub fn load_events_from_dir(dir: &Path) -> EventLoadReport {
    let mut report = EventLoadReport::default();

    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(err) => {
            report.warnings.push(format!(
                "Could not read events directory {}: {err}",
                dir.display()
            ));
            return report;
        }
    };

    let mut paths: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("toml"))
        .collect();
    paths.sort();

    for path in paths {
        let filename = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("events.toml");
        match fs::read_to_string(&path) {
            Ok(content) => parse_toml_into_report(filename, &content, &mut report),
            Err(err) => report
                .warnings
                .push(format!("Could not read {filename}: {err}")),
        }
    }

    report
}

/// Parses a single TOML string into `report`, validating each `[[events]]` entry
/// independently so one malformed entry does not discard valid siblings.
pub fn parse_toml_into_report(source_name: &str, content: &str, report: &mut EventLoadReport) {
    let parsed: EventFile = match toml::from_str(content) {
        Ok(f) => f,
        Err(err) => {
            report
                .warnings
                .push(format!("Invalid TOML in {source_name}: {err}"));
            return;
        }
    };

    for (idx, raw) in parsed.events.into_iter().enumerate() {
        let entry_num = idx + 1;
        match raw.try_into::<CalendarEvent>() {
            Ok(mut ev) => {
                sanitize_event(&mut ev);
                match validate_event(&ev) {
                    Ok(()) => report.events.push(ev),
                    Err(msg) => report.warnings.push(format!(
                        "Skipped event #{entry_num} ('{}') in {source_name}: {msg}",
                        ev.name_en
                    )),
                }
            }
            Err(err) => report.warnings.push(format!(
                "Skipped malformed event #{entry_num} in {source_name}: {err}"
            )),
        }
    }
}

fn sanitize_terminal_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        if ch == '\n' || ch == '\r' || ch == '\t' {
            out.push(' ');
        } else if !ch.is_control() {
            out.push(ch);
        }
    }
    out.trim().to_owned()
}

fn sanitize_event(ev: &mut CalendarEvent) {
    ev.name_en = sanitize_terminal_text(&ev.name_en);
    ev.name_fa = ev
        .name_fa
        .as_deref()
        .map(sanitize_terminal_text)
        .filter(|s| !s.is_empty());
    ev.description = sanitize_terminal_text(&ev.description);
}

fn validate_event(ev: &CalendarEvent) -> Result<(), String> {
    if ev.name_en.trim().is_empty() {
        return Err("name_en must not be empty".to_owned());
    }
    if ev.description.trim().is_empty() {
        return Err("description must not be empty".to_owned());
    }
    match ev.rule {
        DateRule::FixedJalali { month, day } => {
            // Validate against a leap Jalali year (1403) so 30 Esfand is allowed if configured.
            let max_day = JalaliDate::days_in_month(1403, month).map_err(|e| e.to_string())?;
            if day < 1 || day > max_day {
                return Err(format!("invalid Jalali day {day} for month {month}"));
            }
        }
        DateRule::FixedGregorian { month, day } => {
            // Validate against a leap Gregorian year (2024) so Feb 29 is allowed if configured.
            let max_day = GregorianDate::days_in_month(2024, month).map_err(|e| e.to_string())?;
            if day < 1 || day > max_day {
                return Err(format!("invalid Gregorian day {day} for month {month}"));
            }
        }
        DateRule::NthWeekdayGregorian { month, nth, .. } => {
            if !(1..=12).contains(&month) {
                return Err(format!("invalid month {month}: expected 1..=12"));
            }
            if !(1..=5).contains(&nth) {
                return Err(format!("invalid nth {nth}: expected 1..=5"));
            }
        }
        DateRule::LastWeekdayGregorian { month, .. } => {
            if !(1..=12).contains(&month) {
                return Err(format!("invalid month {month}: expected 1..=12"));
            }
        }
        DateRule::Computed { .. } => {}
    }
    Ok(())
}
