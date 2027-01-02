use super::{Connexion, Refus};
use crate::rappels::{nom_action, nom_faute, Interruption, Rappels};
use crate::trame::{Erreur, Message};
use contrats::{Bilan, Budget, Chargeur, Memoire, Moteur};
use serde_json::{json, Value};
use std::io::{Read, Write};

struct Demande {
    session: String,
    memoire: Memoire,
    budget: Budget,
}

impl Demande {
    fn lire(charge: &[u8]) -> Result<Self, Refus> {
        let v: Value = serde_json::from_slice(charge).map_err(|_| Refus::Cadrage)?;
        let session = v["session"].as_str().ok_or(Refus::Cadrage)?;
        if !(1..=64).contains(&session.len())
            || !session
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
        {
            return Err(Refus::Cadrage);
        }
        let cellules = v["mem"].as_array().ok_or(Refus::Cadrage)?;
        let mut memoire = [0; 256];
        if cellules.len() != memoire.len() {
            return Err(Refus::Memoire);
        }
        for (case, valeur) in memoire.iter_mut().zip(cellules) {
            *case = valeur.as_i64().ok_or(Refus::Cadrage)?;
        }
        let nombre = v["budget"].as_number().ok_or(Refus::Cadrage)?;
        let budget = nombre
            .as_u64()
            .and_then(|n| u16::try_from(n).ok())
            .and_then(Budget::new)
            .ok_or(Refus::Budget)?;
        Ok(Self {
            session: session.to_owned(),
            memoire,
            budget,
        })
    }
}

fn resultat(bilan: Bilan) -> Value {
    let tentative = bilan
        .act
        .map(|a| json!({"kind":nom_action(a.kind),"arg":a.arg,"ok":a.ok}));
    json!({"mem":bilan.mem.as_slice(),"gas_used":bilan.gas_used,
        "fault":bilan.fault.map(nom_faute),"act":tentative,"trace":bilan.trace})
}

impl<R: Read, W: Write> Connexion<'_, R, W> {
    /// Sert les commandes jusqu'à la fin du flux ou une erreur fatale.
    pub fn servir(
        &mut self,
        chargeur: &impl Chargeur,
        moteur: &mut impl Moteur,
    ) -> Result<(), Erreur> {
        while let Some(charge) = self.prochaine_execution(chargeur)? {
            let demande = match Demande::lire(&charge) {
                Ok(d) => d,
                Err(refus) => return self.refuser(refus),
            };
            let Some(programme) = self.programmes.get(&demande.session) else {
                self.refuser(Refus::SessionInconnue)?;
                continue;
            };
            let mut client = Rappels::nouveaux(self.entree, self.sortie);
            match moteur.executer(programme, demande.memoire, demande.budget, &mut client) {
                Ok(bilan) => self.repondre(Message::Result, resultat(bilan))?,
                Err(Interruption::Invalide) => return self.refuser(Refus::Cadrage),
                Err(Interruption::Inattendu) => return self.refuser(Refus::Inattendu),
                Err(Interruption::Coupure) => {
                    self.fermee = true;
                    return Ok(());
                }
                Err(Interruption::Transport(e)) => {
                    self.fermee = true;
                    return Err(e);
                }
            }
        }
        Ok(())
    }
}
