//! Environnement distant synchrone de l'annexe K.6.
use crate::trame::{self, Erreur, Message};
use contrats::{Action, Environnement, Faute, Lecture};
use serde_json::{json, Value};
use std::io::{Read, Write};

#[derive(Debug)]
pub enum Interruption {
    Coupure,
    Inattendu,
    Invalide,
    Transport(Erreur),
}

pub struct Rappels<'a, R, W> {
    entree: &'a mut R,
    sortie: &'a mut W,
}

impl<'a, R: Read, W: Write> Rappels<'a, R, W> {
    pub fn nouveaux(entree: &'a mut R, sortie: &'a mut W) -> Self {
        Self { entree, sortie }
    }

    fn demander(
        &mut self,
        demande: Message,
        charge: Value,
        attendu: Message,
    ) -> Result<Value, Interruption> {
        trame::ecrire(self.sortie, demande, charge.to_string().as_bytes())
            .map_err(Interruption::Transport)?;
        let reponse = match trame::lire(self.entree) {
            Ok(Some(trame)) => trame,
            Ok(None) => return Err(Interruption::Coupure),
            Err(Erreur::Transport(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                return Err(Interruption::Coupure)
            }
            Err(e @ Erreur::Transport(_)) => return Err(Interruption::Transport(e)),
            Err(_) => return Err(Interruption::Invalide),
        };
        if reponse.message != attendu {
            return Err(Interruption::Inattendu);
        }
        serde_json::from_slice(&reponse.charge).map_err(|_| Interruption::Invalide)
    }
}

impl<R: Read, W: Write> Environnement for Rappels<'_, R, W> {
    type Erreur = Interruption;

    fn sense(&mut self, capteur: u8) -> Result<Lecture, Interruption> {
        let rep = self.demander(Message::Sense, json!({"k":capteur}), Message::Sensed)?;
        match (rep.get("value"), rep.get("fault")) {
            (Some(v), None) => v.as_i64().map(Lecture::Valeur),
            (None, Some(f)) => f.as_str().and_then(faute).map(Lecture::Faute),
            _ => None,
        }
        .ok_or(Interruption::Invalide)
    }

    fn act(&mut self, action: Action, argument: i64) -> Result<bool, Interruption> {
        let demande = json!({"kind":nom_action(action),"arg":argument});
        self.demander(Message::Act, demande, Message::Acted)?["ok"]
            .as_bool()
            .ok_or(Interruption::Invalide)
    }

    fn rand(&mut self) -> Result<i64, Interruption> {
        self.demander(Message::Rand, json!({}), Message::Drew)?["value"]
            .as_i64()
            .ok_or(Interruption::Invalide)
    }
}

pub(crate) fn nom_action(action: Action) -> &'static str {
    match action {
        Action::Move => "MOVE",
        Action::Take => "TAKE",
        Action::Drop => "DROP",
        Action::Eat => "EAT",
    }
}

// B.5 exclut BadHeader après le chargement.
pub(crate) fn nom_faute(f: Faute) -> &'static str {
    match f {
        Faute::BadConst => "BadConst",
        Faute::BadOpcode => "BadOpcode",
        Faute::Truncated => "Truncated",
        Faute::PcOutOfRange => "PcOutOfRange",
        Faute::BadJump => "BadJump",
        Faute::StackUnderflow => "StackUnderflow",
        Faute::StackOverflow => "StackOverflow",
        Faute::CallStackOverflow => "CallStackOverflow",
        Faute::CallStackUnderflow => "CallStackUnderflow",
        Faute::OutOfGas => "OutOfGas",
        Faute::DivByZero => "DivByZero",
        Faute::OutOfBounds => "OutOfBounds",
        Faute::BadSensor => "BadSensor",
        Faute::BadAction => "BadAction",
        Faute::AlreadyActed => "AlreadyActed",
    }
}

fn faute(nom: &str) -> Option<Faute> {
    use Faute::*;
    [
        BadConst,
        BadOpcode,
        Truncated,
        PcOutOfRange,
        BadJump,
        StackUnderflow,
        StackOverflow,
        CallStackOverflow,
        CallStackUnderflow,
        OutOfGas,
        DivByZero,
        OutOfBounds,
        BadSensor,
        BadAction,
        AlreadyActed,
    ]
    .into_iter()
    .find(|f| nom_faute(*f) == nom)
}
