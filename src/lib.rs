//! Core library for Yalda Calendar.
//!
//! Provides pure, terminal-independent calendar date conversion,
//! validation, localization, month-grid computation, cultural/holiday
//! event loading and evaluation, and the terminal user interface.

pub mod calendar;
pub mod cli;
pub mod events;
pub mod theme;
pub mod tui;

use std::io::{IsTerminal, Write};
use std::path::Path;
use std::process::ExitCode;

use cli::{execute_command, parse_args, CliCommand, CompactOptions, DisplayMode};
use theme::{AppSettings, ColorCapability};

/// Writes `text` followed by a newline to stdout, treating `BrokenPipe` as a clean exit.
pub(crate) fn write_stdout_line(text: &str) -> std::io::Result<()> {
    let stdout = std::io::stdout();
    let mut handle = stdout.lock();
    match writeln!(handle, "{text}") {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::BrokenPipe => Ok(()),
        Err(err) => Err(err),
    }
}

/// Shared binary entry point for both `yalda-calendar` and `ycal`.
pub fn run_app() -> ExitCode {
    let mut raw_args = std::env::args();
    let argv0 = raw_args.next().unwrap_or_default();
    let prog_name = Path::new(&argv0)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("yalda-calendar");
    let args: Vec<String> = raw_args.collect();
    let stdout_tty = std::io::stdout().is_terminal();
    let stdin_tty = std::io::stdin().is_terminal();
    run_with_prog_name(prog_name, &args, stdout_tty && stdin_tty)
}

fn resolve_default_mode(
    prog_name: &str,
    settings_default: Option<DisplayMode>,
    is_tty: bool,
) -> DisplayMode {
    let mode = settings_default.unwrap_or_else(|| {
        if prog_name == "ycal" {
            DisplayMode::Compact
        } else {
            DisplayMode::FullScreen
        }
    });
    if !is_tty && mode != DisplayMode::Compact {
        DisplayMode::Compact
    } else {
        mode
    }
}

fn run_with_prog_name(prog_name: &str, args: &[String], is_tty: bool) -> ExitCode {
    let cmd = match parse_args(args) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("{prog_name}: {err}");
            return ExitCode::from(1);
        }
    };

    let effective = match cmd {
        CliCommand::Interactive => {
            let cap = if is_tty {
                ColorCapability::detect_from_env()
            } else {
                ColorCapability::Monochrome
            };
            let settings = AppSettings::load_default(cap);
            match resolve_default_mode(prog_name, settings.default_mode, is_tty) {
                DisplayMode::Compact => CliCommand::Compact(CompactOptions::default()),
                DisplayMode::FullScreen => CliCommand::FullScreen,
                DisplayMode::CompactInteractive => {
                    CliCommand::InlineInteractive(CompactOptions::default())
                }
            }
        }
        CliCommand::FullScreen if !is_tty => CliCommand::Compact(CompactOptions::default()),
        CliCommand::InlineInteractive(opts) if !is_tty => CliCommand::Compact(opts),
        other => other,
    };

    match effective {
        CliCommand::FullScreen => {
            if let Err(err) = tui::run() {
                eprintln!("{prog_name} error: {err}");
                return ExitCode::from(1);
            }
            ExitCode::SUCCESS
        }
        CliCommand::InlineInteractive(opts) => {
            if let Err(err) = tui::inline::run_inline(&opts) {
                eprintln!("{prog_name}: {err}");
                return ExitCode::from(1);
            }
            ExitCode::SUCCESS
        }
        other => match execute_command(other) {
            Ok(output) => {
                if let Err(err) = write_stdout_line(&output) {
                    eprintln!("{prog_name}: {err}");
                    return ExitCode::from(1);
                }
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("{prog_name}: {err}");
                ExitCode::from(1)
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_mode_respects_binary_name_settings_and_non_tty() {
        assert_eq!(
            resolve_default_mode("ycal", None, true),
            DisplayMode::Compact
        );
        assert_eq!(
            resolve_default_mode("yalda-calendar", None, true),
            DisplayMode::FullScreen
        );
        assert_eq!(
            resolve_default_mode("ycal", Some(DisplayMode::FullScreen), true),
            DisplayMode::FullScreen
        );
        assert_eq!(
            resolve_default_mode("yalda-calendar", Some(DisplayMode::Compact), true),
            DisplayMode::Compact
        );
        assert_eq!(
            resolve_default_mode("yalda-calendar", None, false),
            DisplayMode::Compact
        );
        assert_eq!(
            resolve_default_mode("ycal", Some(DisplayMode::FullScreen), false),
            DisplayMode::Compact
        );
    }
}
