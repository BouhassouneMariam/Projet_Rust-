#![forbid(unsafe_code)]
//! Essai des tours sans plateau, limité aux deux programmes de démonstration.
use aide_tests::{ChargeurSimule, EnvironnementSimule};
use contrats::{BadHeader, Budget, Chargeur, Lecture, Moteur, Programme};
use palestre::{
    cli::{analyser, Commande},
    match_local::preparer,
};
use std::io::{self, Write};
use vm::Vm;

struct AgentsDemo;
impl Chargeur for AgentsDemo {
    fn charger(&self, fichier: &[u8]) -> Result<Programme, BadHeader> {
        const WALKER: &[u8] = include_bytes!("../../../agents/walker.pbc");
        if fichier == WALKER {
            // Le marcheur fourni n'a pas de constantes en table.
            return Ok(Programme {
                constantes: vec![],
                code: WALKER[12..].to_vec(),
            });
        }
        ChargeurSimule.charger(fichier)
    }
}

fn jouer(agents: &[Programme; 2], tours: u32, mut sortie: impl Write) -> io::Result<()> {
    let budget = Budget::new(1000).ok_or_else(|| io::Error::other("Budget invalide"))?;
    let mut memoires = [[0; 256]; 2];
    let mut environnement = EnvironnementSimule {
        lecture: Lecture::Valeur(0),
        action_acceptee: true,
        tirage: 0,
        appels: vec![],
    };
    writeln!(
        sortie,
        "Simulation sans plateau ni classement. Au deuxième tour, le déplacement est refusé."
    )?;
    for tour in 1..=tours {
        environnement.action_acceptee = tour != 2;
        for (i, agent) in agents.iter().enumerate() {
            environnement.appels.clear();
            let Ok(bilan) = Vm.executer(agent, memoires[i], budget, &mut environnement);
            if bilan.fault.is_none() {
                memoires[i] = bilan.mem;
            }
            let action = match bilan.act {
                None => "aucune".to_owned(),
                Some(t) => {
                    let direction = match t.arg {
                        0 => "nord",
                        1 => "est",
                        2 => "sud",
                        _ => "ouest",
                    };
                    let issue = if t.ok { "accepté" } else { "refusé" };
                    format!("déplacement vers le {direction} ({issue})")
                        .replace("le est", "l’est")
                        .replace("le ouest", "l’ouest")
                }
            };
            writeln!(
                sortie,
                "Tour {tour} | agent {} | gaz {} | action {action} | faute {:?} | trace {:?}",
                i + 1,
                bilan.gas_used,
                bilan.fault,
                bilan.trace
            )?;
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let Ok(Commande::Match { agents, tours }) = analyser(&args) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Usage : match_simule match agents/idler.pbc agents/walker.pbc --turns 3",
        ));
    };
    jouer(
        &preparer(&agents, &AgentsDemo)?,
        tours.get(),
        io::stdout().lock(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trois_tours_reproductibles_et_deux_memoires() {
        let dossier = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../agents");
        let agents = preparer(
            &[dossier.join("idler.pbc"), dossier.join("walker.pbc")],
            &AgentsDemo,
        )
        .unwrap();
        let demo = || {
            let mut s = Vec::new();
            jouer(&agents, 3, &mut s).unwrap();
            String::from_utf8(s).unwrap()
        };
        let texte = demo();
        assert_eq!(texte, demo());
        assert_eq!(texte.matches("agent 1 | gaz 0 | action aucune").count(), 3);
        assert_eq!(texte.matches("agent 2 | gaz 32").count(), 3);
        assert!(texte.contains("nord (accepté)"));
        assert!(texte.contains("nord (refusé)"));
        assert!(texte.contains("est (accepté)"));
    }
}
