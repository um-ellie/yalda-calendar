//! Entry point for the `ycal` short-alias binary.

use std::process::ExitCode;

fn main() -> ExitCode {
    yalda_calendar::run_app()
}
