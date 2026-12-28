#![forbid(unsafe_code)]

use contrats::{
    Action, BadHeader, Bilan, Budget, Chargeur, Environnement, Lecture, Memoire, Moteur, Programme,
    Tentative,
};
use std::convert::Infallible;

pub const HALT_PBC: &[u8] = b"PBC1\x01\x00\x00\x00\x00\x00\x00\x01\x00";

pub fn programme_halt() -> Programme {
    Programme {
        constantes: Vec::new(),
        code: vec![0x00],
    }
}

pub struct ChargeurSimule;

impl Chargeur for ChargeurSimule {
    fn charger(&self, octets: &[u8]) -> Result<Programme, BadHeader> {
        if octets == HALT_PBC {
            Ok(programme_halt())
        } else {
            Err(BadHeader)
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Appel {
    Sense(u8),
    Act(Action, i64),
    Rand,
}

pub struct EnvironnementSimule {
    pub lecture: Lecture,
    pub action_acceptee: bool,
    pub tirage: i64,
    pub appels: Vec<Appel>,
}

impl Environnement for EnvironnementSimule {
    type Erreur = Infallible;

    fn sense(&mut self, capteur: u8) -> Result<Lecture, Infallible> {
        self.appels.push(Appel::Sense(capteur));
        Ok(self.lecture)
    }

    fn act(&mut self, action: Action, argument: i64) -> Result<bool, Infallible> {
        self.appels.push(Appel::Act(action, argument));
        Ok(self.action_acceptee)
    }

    fn rand(&mut self) -> Result<i64, Infallible> {
        self.appels.push(Appel::Rand);
        Ok(self.tirage)
    }
}

pub enum MoteurSimule {
    Inactif,
    Tenter(Action, i64),
    Rappels,
}

impl Moteur for MoteurSimule {
    fn executer<E: Environnement>(
        &mut self,
        _programme: &Programme,
        memoire: Memoire,
        _budget: Budget,
        environnement: &mut E,
    ) -> Result<Bilan, E::Erreur> {
        let mut bilan = Bilan {
            mem: memoire,
            gas_used: 0,
            fault: None,
            act: None,
            trace: Vec::new(),
        };

        let (kind, arg) = match *self {
            Self::Inactif => return Ok(bilan),
            Self::Tenter(action, argument) => (action, argument),
            Self::Rappels => {
                match environnement.sense(4)? {
                    Lecture::Valeur(valeur) => bilan.trace.push(valeur),
                    Lecture::Faute(faute) => {
                        bilan.fault = Some(faute);
                        return Ok(bilan);
                    }
                }
                bilan.trace.push(environnement.rand()?);
                (Action::Move, 1)
            }
        };

        let ok = environnement.act(kind, arg)?;
        bilan.act = Some(Tentative { kind, arg, ok });
        Ok(bilan)
    }
}
