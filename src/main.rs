//! Entry point for the `yalda-calendar` binary.

use std::process::ExitCode;

use yalda_calendar::cli::{execute_command, parse_args, CliCommand};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = match parse_args(&args) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("yalda-calendar: {err}");
            return ExitCode::from(1);
        }
    };

    match cmd {
        CliCommand::Interactive => {
            if let Err(err) = yalda_calendar::tui::run() {
                eprintln!("yalda-calendar error: {err}");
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
                eprintln!("yalda-calendar: {err}");
                ExitCode::from(1)
            }
        },
    }
}
