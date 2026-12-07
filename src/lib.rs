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

use std::io::IsTerminal;
use std::path::Path;
use std::process::ExitCode;

use cli::{execute_command, parse_args, CliCommand, CompactOptions, DisplayMode};
use theme::{AppSettings, ColorCapability};

/// Shared binary entry point for both `yalda-calendar` and `ycal`.
pub fn run_app() -> ExitCode {
    let mut raw_args = std::env::args();
    let argv0 = raw_args.next().unwrap_or_default();
    let prog_name = Path::new(&argv0)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("yalda-calendar");
    let args: Vec<String> = raw_args.collect();
    let is_tty = std::io::stdout().is_terminal();
    run_with_prog_name(prog_name, &args, is_tty)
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
            for w in &settings.warnings {
                eprintln!("{w}");
            }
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
                println!("{output}");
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
