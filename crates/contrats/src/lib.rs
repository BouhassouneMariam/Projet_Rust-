#![forbid(unsafe_code)]

use std::num::NonZeroU16;

pub type Memoire = [i64; 256];
pub type Budget = NonZeroU16;

#[derive(Debug, PartialEq, Eq)]
pub struct Programme {
    pub constantes: Vec<i64>,
    pub code: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct BadHeader;

pub trait Chargeur {
    fn charger(&self, octets: &[u8]) -> Result<Programme, BadHeader>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Faute {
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Move,
    Take,
    Drop,
    Eat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tentative {
    pub kind: Action,
    pub arg: i64,
    pub ok: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Bilan {
    pub mem: Memoire,
    pub gas_used: u16,
    pub fault: Option<Faute>,
    pub act: Option<Tentative>,
    pub trace: Vec<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lecture {
    Valeur(i64),
    Faute(Faute),
}

pub trait Environnement {
    type Erreur;

    fn sense(&mut self, capteur: u8) -> Result<Lecture, Self::Erreur>;
    fn act(&mut self, action: Action, argument: i64) -> Result<bool, Self::Erreur>;
    fn rand(&mut self) -> Result<i64, Self::Erreur>;
}

pub trait Moteur {
    fn executer<E: Environnement>(
        &mut self,
        programme: &Programme,
        memoire: Memoire,
        budget: Budget,
        environnement: &mut E,
    ) -> Result<Bilan, E::Erreur>;
}
