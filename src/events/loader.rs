//! TOML event file loading, config-directory seeding, and validation.

use std::fs;
use std::io::{Read, Write};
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

/// Maximum permitted byte size for a single event TOML file (1 MiB).
pub const MAX_EVENT_FILE_BYTES: u64 = 1_048_576;

fn push_sanitized_warning(warnings: &mut Vec<String>, msg: String) {
    warnings.push(sanitize_terminal_text(&msg));
}

fn read_bounded_toml(path: &Path) -> Result<String, std::io::Error> {
    let file = fs::File::open(path)?;
    let mut buf = Vec::new();
    file.take(MAX_EVENT_FILE_BYTES + 1).read_to_end(&mut buf)?;
    if buf.len() as u64 > MAX_EVENT_FILE_BYTES {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "file exceeds 1 MiB size limit",
        ));
    }
    String::from_utf8(buf)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))
}

fn seed_file_if_missing(path: &Path, content: &str) -> std::io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(_) => return Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => return Err(err),
    }
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    file.write_all(content.as_bytes())
}

/// Ensures `dir` exists and seeds default `jalali.toml` / `gregorian.toml`
/// if either file is missing (without following or overwriting symlinks).
///
/// # Errors
///
/// Returns an `io::Error` if creating the directory or writing seed files fails.
pub fn seed_default_events_dir(dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    seed_file_if_missing(&dir.join("jalali.toml"), DEFAULT_JALALI_TOML)?;
    seed_file_if_missing(&dir.join("gregorian.toml"), DEFAULT_GREGORIAN_TOML)?;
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
            push_sanitized_warning(
                &mut report.warnings,
                format!("Could not read events directory {}: {err}", dir.display()),
            );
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
        match read_bounded_toml(&path) {
            Ok(content) => parse_toml_into_report(filename, &content, &mut report),
            Err(err) => push_sanitized_warning(
                &mut report.warnings,
                format!("Could not read {filename}: {err}"),
            ),
        }
    }

    report
}

/// Parses a single TOML string into `report`, validating each `[[events]]` entry
/// independently so one malformed entry does not discard valid siblings.
pub fn parse_toml_into_report(source_name: &str, content: &str, report: &mut EventLoadReport) {
    let safe_source = sanitize_terminal_text(source_name);
    let parsed: EventFile = match toml::from_str(content) {
        Ok(f) => f,
        Err(err) => {
            push_sanitized_warning(
                &mut report.warnings,
                format!("Invalid TOML in {safe_source}: {err}"),
            );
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
                    Err(msg) => push_sanitized_warning(
                        &mut report.warnings,
                        format!(
                            "Skipped event #{entry_num} ('{}') in {safe_source}: {msg}",
                            ev.name_en
                        ),
                    ),
                }
            }
            Err(err) => push_sanitized_warning(
                &mut report.warnings,
                format!("Skipped malformed event #{entry_num} in {safe_source}: {err}"),
            ),
        }
    }
}

/// Sanitizes a string for safe terminal output by replacing newlines/tabs with
/// spaces and stripping all other control characters and Unicode bidi overrides.
#[must_use]
pub fn sanitize_terminal_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        if ch == '\n' || ch == '\r' || ch == '\t' {
            out.push(' ');
        } else if !ch.is_control()
            && !('\u{202A}'..='\u{202E}').contains(&ch)
            && !('\u{2066}'..='\u{2069}').contains(&ch)
        {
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
