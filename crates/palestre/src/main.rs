#![forbid(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
    eprintln!("Palestre est en cours de développement. Les commandes exec et match ne sont pas encore disponibles.");
    ExitCode::FAILURE
}
