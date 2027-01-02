//! Ouverture et sessions du protocole K.3–K.4 côté serveur.
use crate::trame::{self, Erreur, Message, Trame};
use contrats::{Chargeur, Programme};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::{self, Read, Write};

mod execution;

pub const SESSIONS_MAX: usize = 16;
const PROTO: u64 = 1;

pub struct Connexion<'a, R, W> {
    entree: &'a mut R,
    sortie: &'a mut W,
    fermee: bool,
    programmes: BTreeMap<String, Programme>,
}

enum Refus {
    Cadrage,
    Protocole,
    Inattendu,
    ProgrammeInvalide,
    CapaciteAtteinte,
    SessionInconnue,
    Memoire,
    Budget,
}

impl<'a, R: Read, W: Write> Connexion<'a, R, W> {
    /// Rend une connexion uniquement après READY. Sur None ou erreur, fermer le flux.
    pub fn ouvrir(entree: &'a mut R, sortie: &'a mut W) -> Result<Option<Self>, Erreur> {
        let mut connexion = Self {
            entree,
            sortie,
            fermee: false,
            programmes: BTreeMap::new(),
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
        connexion.repondre(Message::Ready, reponse)?;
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

    /// Traite les SUBMIT jusqu'à la prochaine charge EXEC ou à la fermeture.
    /// Le moteur doit traiter cette demande avant de reprendre la lecture.
    pub fn prochaine_execution(
        &mut self,
        chargeur: &impl Chargeur,
    ) -> Result<Option<Vec<u8>>, Erreur> {
        while let Some(commande) = self.prochaine_commande()? {
            if commande.message == Message::Exec {
                return Ok(Some(commande.charge));
            }
            self.deposer(chargeur, &commande.charge)?;
        }
        Ok(None)
    }

    /// Recherche exacte de la clé opaque sur cette connexion uniquement.
    pub fn programme(&self, session: &str) -> Option<&Programme> {
        self.programmes.get(session)
    }

    fn deposer(&mut self, chargeur: &impl Chargeur, fichier: &[u8]) -> Result<(), Erreur> {
        if self.programmes.len() >= SESSIONS_MAX {
            return self.refuser(Refus::CapaciteAtteinte);
        }
        let Ok(programme) = chargeur.charger(fichier) else {
            return self.refuser(Refus::ProgrammeInvalide);
        };
        // K.4 ne prévoit aucune suppression pendant la vie de la connexion.
        let session = (self.programmes.len() + 1).to_string();
        let reponse = json!({
            "session": session,
            "pbc_sha256": format!("{:x}", Sha256::digest(fichier)),
            "code_len": programme.code.len(),
        });
        self.programmes.insert(session, programme);
        self.repondre(Message::Session, reponse)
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
        self.fermee = !matches!(refus, Refus::CapaciteAtteinte | Refus::SessionInconnue);
        let (code, message) = match refus {
            Refus::Cadrage => ("bad_frame", "Trame ou contenu invalide"),
            Refus::Protocole => ("bad_proto", "Version de protocole incompatible"),
            Refus::Inattendu => ("unexpected_message", "Message interdit dans cet état"),
            Refus::SessionInconnue => ("no_such_session", "Session inconnue"),
            Refus::Memoire => ("bad_memory", "La mémoire doit contenir 256 valeurs"),
            Refus::Budget => ("bad_budget", "Le budget doit être compris entre 1 et 65535"),
            Refus::ProgrammeInvalide => ("bad_program", "Fichier PBC invalide"),
            Refus::CapaciteAtteinte => ("too_many_sessions", "Limite de sessions atteinte"),
        };
        self.repondre(Message::Error, json!({"code": code, "message": message}))
    }

    fn repondre(&mut self, message: Message, charge: Value) -> Result<(), Erreur> {
        let resultat = trame::ecrire(self.sortie, message, charge.to_string().as_bytes());
        if resultat.is_err() {
            self.fermee = true;
        }
        resultat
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
