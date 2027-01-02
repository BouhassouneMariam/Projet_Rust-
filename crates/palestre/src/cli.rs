use std::{ffi::OsString, net::SocketAddr, num::NonZeroU32, path::PathBuf};

pub const AIDE: &str = "Utilisation
  palestre exec --listen <IP:port>
  palestre match <agent-a.pbc> <agent-b.pbc> [--turns <nombre>]

Exemples
  palestre exec --listen 127.0.0.1:9000
  palestre match agents/idler.pbc agents/walker.pbc --turns 3

Le match de démonstration prévoit trois tours par défaut.";

#[derive(Debug, PartialEq, Eq)]
pub enum Commande {
    Aide,
    Exec(SocketAddr),
    Match {
        agents: [PathBuf; 2],
        tours: NonZeroU32,
    },
}

/// Les arguments commencent après le nom du binaire.
pub fn analyser(args: &[OsString]) -> Result<Commande, &'static str> {
    match args {
        [a] if a == "--help" || a == "-h" => Ok(Commande::Aide),
        [cmd, a] if (cmd == "exec" || cmd == "match") && (a == "--help" || a == "-h") => {
            Ok(Commande::Aide)
        }
        [cmd, option, adresse] if cmd == "exec" && option == "--listen" => {
            let adresse = adresse
                .to_str()
                .and_then(|s| s.parse::<SocketAddr>().ok())
                .ok_or("Adresse IP et port attendus, par exemple 127.0.0.1:9000.")?;
            Ok(Commande::Exec(adresse))
        }
        [cmd, a, b, suite @ ..] if cmd == "match" => {
            if [a, b]
                .iter()
                .any(|p| p.is_empty() || p.as_encoded_bytes().starts_with(b"-"))
            {
                return Err("Deux chemins d’agents sont attendus.");
            }
            let nombre = match suite {
                [] => Some("3"),
                [option, n] if option == "--turns" => n.to_str(),
                _ => return Err("Option de match incorrecte."),
            };
            let tours = nombre
                .and_then(|s| s.parse().ok())
                .ok_or("Le nombre de tours doit être un entier strictement positif.")?;
            Ok(Commande::Match {
                agents: [a.into(), b.into()],
                tours,
            })
        }
        [cmd, ..] if cmd == "exec" => Err("exec attend --listen et une adresse."),
        [cmd, ..] if cmd == "match" => Err("match attend deux chemins d’agents."),
        [] => Err("Commande manquante."),
        _ => Err("Commande inconnue."),
    }
}
