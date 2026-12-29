#![forbid(unsafe_code)]

mod programmes;
mod situation;

#[cfg(test)]
mod tests;

use contrats::{Budget, Moteur, Programme};
use situation::Situation;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;
use vm::Vm;

const ENTETE: &[u8; 8] = b"PBC1\x01\x00\x00\x00";

fn fichier(code: &[u8]) -> io::Result<Vec<u8>> {
    if code.is_empty() || code.len() > 65535 {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "Longueur de code invalide",
        ));
    }
    let mut octets = ENTETE.to_vec();
    octets.extend_from_slice(&(code.len() as u32).to_be_bytes());
    octets.extend_from_slice(code);
    Ok(octets)
}

fn dossier() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../agents")
}

fn lire_agent(nom: &str, code: &[u8]) -> io::Result<Programme> {
    let fichier_pbc = dossier().join(format!("{nom}.pbc"));
    let octets = fs::read(fichier_pbc)?;
    if octets != fichier(code)? {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("Régénérer {nom}.pbc avec --generer"),
        ));
    }
    Ok(Programme {
        constantes: vec![],
        code: octets[12..].to_vec(),
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let generer = match arguments.as_slice() {
        [] => false,
        [option] if option == "--generer" => true,
        _ => return Err("Usage : cargo run -p vm --example agents [-- --generer]".into()),
    };

    for (nom, code) in programmes::agents() {
        if generer {
            let sortie = dossier();
            fs::create_dir_all(&sortie)?;
            let octets = fichier(&code)?;
            fs::write(sortie.join(format!("{nom}.pbc")), &octets)?;
            println!("{nom}.pbc | {} octets", octets.len());
            continue;
        }
        let programme = lire_agent(nom, &code)?;
        let mut env = if nom == "smart" {
            Situation {
                obstacles: 0b0001,
                voisins_occupes: 0b0010,
                ressources_voisines: 0b0110,
                ..Situation::default()
            }
        } else {
            Situation {
                quantite: 3,
                ..Situation::default()
            }
        };
        let bilan = Vm.executer(&programme, [0; 256], Budget::try_from(1000_u16)?, &mut env)?;
        println!(
            "{nom} | appels {:?} | gaz {} | trace {:?}",
            env.appels, bilan.gas_used, bilan.trace
        );
        if let Some(faute) = bilan.fault {
            return Err(format!("{nom} a provoqué {faute:?}").into());
        }
    }
    Ok(())
}
