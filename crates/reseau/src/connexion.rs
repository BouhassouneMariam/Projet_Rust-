//! Ouverture du protocole K.3–K.4 côté serveur.
use crate::trame::{self, Erreur, Message, Trame};
use serde_json::{json, Value};
use std::io::{self, Read, Write};

pub const SESSIONS_MAX: usize = 16;
const PROTO: u64 = 1;

pub struct Connexion<'a, R, W> {
    entree: &'a mut R,
    sortie: &'a mut W,
    fermee: bool,
}

enum Refus {
    Cadrage,
    Protocole,
    Inattendu,
}

impl<'a, R: Read, W: Write> Connexion<'a, R, W> {
    /// Rend une connexion uniquement après READY. Sur None ou erreur, fermer le flux.
    pub fn ouvrir(entree: &'a mut R, sortie: &'a mut W) -> Result<Option<Self>, Erreur> {
        let mut connexion = Self {
            entree,
            sortie,
            fermee: false,
        };
        let Some(trame) = connexion.recevoir()? else {
            return Ok(None);
        };
        if trame.message != Message::Open {
            connexion.refuser(Refus::Inattendu)?;
            return Ok(None);
        }
        if let Err(refus) = verifier_ouverture(&trame.charge) {
            connexion.refuser(refus)?;
            return Ok(None);
        }
        let reponse = json!({
            "proto": PROTO, "spec": "PBC1", "spec_version": "1.9.0",
            "sessions_max": SESSIONS_MAX
        });
        trame::ecrire(
            connexion.sortie,
            Message::Ready,
            reponse.to_string().as_bytes(),
        )?;
        Ok(Some(connexion))
    }

    /// Lit une commande en état Idle. Traiter sa charge avant la lecture suivante.
    /// Sur None ou erreur, le propriétaire doit fermer le flux.
    pub fn prochaine_commande(&mut self) -> Result<Option<Trame>, Erreur> {
        let Some(trame) = self.recevoir()? else {
            return Ok(None);
        };
        match trame.message {
            Message::Submit | Message::Exec => Ok(Some(trame)),
            _ => {
                self.refuser(Refus::Inattendu)?;
                Ok(None)
            }
        }
    }

    fn recevoir(&mut self) -> Result<Option<Trame>, Erreur> {
        if self.fermee {
            return Ok(None);
        }
        match trame::lire(self.entree) {
            Ok(Some(trame)) => return Ok(Some(trame)),
            Ok(None) => {}
            Err(Erreur::Transport(e)) if e.kind() == io::ErrorKind::UnexpectedEof => {}
            Err(e @ Erreur::Transport(_)) => {
                self.fermee = true;
                return Err(e);
            }
            Err(Erreur::TypeInconnu(_) | Erreur::ChargeTropGrande(_)) => {
                self.refuser(Refus::Cadrage)?;
            }
        }
        self.fermee = true;
        Ok(None)
    }

    fn refuser(&mut self, refus: Refus) -> Result<(), Erreur> {
        self.fermee = true;
        let (code, message) = match refus {
            Refus::Cadrage => ("bad_frame", "Trame ou contenu invalide"),
            Refus::Protocole => ("bad_proto", "Version de protocole incompatible"),
            Refus::Inattendu => ("unexpected_message", "Message interdit dans cet état"),
        };
        let reponse = json!({"code": code, "message": message});
        trame::ecrire(self.sortie, Message::Error, reponse.to_string().as_bytes())
    }
}

fn verifier_ouverture(charge: &[u8]) -> Result<(), Refus> {
    let valeur: Value = serde_json::from_slice(charge).map_err(|_| Refus::Cadrage)?;
    if valeur.get("client").is_some_and(|nom| !nom.is_string()) {
        return Err(Refus::Cadrage);
    }
    let version = valeur
        .get("proto")
        .and_then(Value::as_number)
        .ok_or(Refus::Cadrage)?;
    if !version.is_i64() && !version.is_u64() {
        return Err(Refus::Cadrage);
    }
    if version.as_u64() != Some(PROTO) {
        return Err(Refus::Protocole);
    }
    Ok(())
}
