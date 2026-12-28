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

fn demonstrations() -> Result<(), String> {
    println!("\nDémonstrations avec un plateau simulé.");
    for (titre, exemple) in [
        ("Moteur de la VM", "moteur"),
        ("Quatre agents PBC", "agents"),
    ] {
        lancer(
            titre,
            &[
                "run",
                "--release",
                "--quiet",
                "--locked",
                "-p",
                "vm",
                "--example",
                exemple,
            ],
        )?;
    }
    Ok(())
}

fn reproduire() -> Result<(), String> {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    match arguments.as_slice() {
        [] => {
            verifier()?;
            demonstrations()?;
        }
        [mode] if mode == "tests" => verifier()?,
        [mode] if mode == "demo" => demonstrations()?,
        [mode] if mode == "--help" || mode == "-h" => {
            println!("cargo reproduire        Compilation, tests et démonstrations");
            println!("cargo reproduire tests  Compilation et tests du projet");
            println!("cargo reproduire demo   Moteur et agents sur plateau simulé");
            return Ok(());
        }
        _ => return Err("Usage : cargo reproduire [tests|demo]".into()),
    }
    println!("\nToutes les étapes demandées ont réussi.");
    Ok(())
}

fn main() -> ExitCode {
    match reproduire() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
