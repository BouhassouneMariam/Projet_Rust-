#![forbid(unsafe_code)]

use palestre::cli::{analyser, Commande, AIDE};
use std::{env, process::ExitCode};

fn main() -> ExitCode {
    match analyser(&env::args_os().skip(1).collect::<Vec<_>>()) {
        Ok(Commande::Aide) => {
            println!("{AIDE}");
            return ExitCode::SUCCESS;
        }
        Ok(Commande::Exec(_)) => {
            eprintln!("exec indisponible tant que le chargeur PBC n’est pas raccordé.")
        }
        Ok(Commande::Match { .. }) => eprintln!(
            "match indisponible tant que le chargeur PBC et l’arène ne sont pas raccordés."
        ),
        Err(erreur) => {
            eprintln!("{erreur}\n\n{AIDE}");
            return ExitCode::from(2);
        }
    }
    ExitCode::FAILURE
}
