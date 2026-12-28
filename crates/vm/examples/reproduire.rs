#![forbid(unsafe_code)]

use std::path::Path;
use std::process::{Command, ExitCode};

fn lancer(titre: &str, arguments: &[&str]) -> Result<(), String> {
    let commande = format!("cargo {}", arguments.join(" "));
    println!("\n{titre}\n> {commande}");
    let racine = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let statut = Command::new(env!("CARGO"))
        .current_dir(racine)
        .env("CARGO_INCREMENTAL", "0")
        .args(arguments)
        .status()
        .map_err(|erreur| format!("Impossible de lancer {commande} ({erreur})"))?;
    if !statut.success() {
        return Err(format!("Échec de {commande} ({statut})"));
    }
    Ok(())
}

fn verifier() -> Result<(), String> {
    lancer(
        "Compilation de Palestre",
        &["build", "--release", "--locked", "-p", "palestre"],
    )?;
    lancer("Tests du projet", &["test", "--workspace", "--locked"])
}

fn main() -> ExitCode {
    match verifier() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
