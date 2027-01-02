//! Cadrage TCP vu du serveur (annexe K.2). La session valide l'ordre des messages.
use std::io::{self, Read, Write};

const MAX_ENTRANT: u32 = 98_307;
const MAX_SORTANT: usize = 4_194_304;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Message {
    Open = 0x11,
    Ready = 0x12,
    Submit = 0x13,
    Session = 0x14,
    Exec = 0x15,
    Sense = 0x16,
    Sensed = 0x17,
    Act = 0x18,
    Acted = 0x19,
    Rand = 0x1a,
    Drew = 0x1b,
    Result = 0x1c,
    Error = 0x1d,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Trame {
    pub message: Message,
    pub charge: Vec<u8>,
}

#[derive(Debug)]
pub enum Erreur {
    TypeInconnu(u8),
    ChargeTropGrande(usize),
    Transport(io::Error),
}

impl From<io::Error> for Erreur {
    fn from(erreur: io::Error) -> Self {
        Self::Transport(erreur)
    }
}

impl TryFrom<u8> for Message {
    type Error = Erreur;

    fn try_from(octet: u8) -> Result<Self, Erreur> {
        match octet {
            0x11 => Ok(Self::Open),
            0x12 => Ok(Self::Ready),
            0x13 => Ok(Self::Submit),
            0x14 => Ok(Self::Session),
            0x15 => Ok(Self::Exec),
            0x16 => Ok(Self::Sense),
            0x17 => Ok(Self::Sensed),
            0x18 => Ok(Self::Act),
            0x19 => Ok(Self::Acted),
            0x1a => Ok(Self::Rand),
            0x1b => Ok(Self::Drew),
            0x1c => Ok(Self::Result),
            0x1d => Ok(Self::Error),
            _ => Err(Erreur::TypeInconnu(octet)),
        }
    }
}

/// Lit une trame client. Seule une fin de flux entre deux trames donne None.
/// Une coupure en cours de trame reste une erreur de transport (K.8).
pub fn lire(entree: &mut impl Read) -> Result<Option<Trame>, Erreur> {
    let mut debut = [0];
    match entree.read_exact(&mut debut) {
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
        autre => autre?,
    }
    let message = Message::try_from(debut[0])?;
    let mut taille = [0; 4];
    entree.read_exact(&mut taille)?;
    let longueur = u32::from_be_bytes(taille);
    if longueur > MAX_ENTRANT {
        return Err(Erreur::ChargeTropGrande(longueur as usize));
    }
    let mut charge = vec![0; longueur as usize];
    entree.read_exact(&mut charge)?;
    Ok(Some(Trame { message, charge }))
}

/// Envoie une réponse complète avant d'attendre le prochain message du client.
pub fn ecrire(sortie: &mut impl Write, message: Message, charge: &[u8]) -> Result<(), Erreur> {
    if charge.len() > MAX_SORTANT {
        return Err(Erreur::ChargeTropGrande(charge.len()));
    }
    let mut entete = [0; 5];
    entete[0] = message as u8;
    entete[1..].copy_from_slice(&(charge.len() as u32).to_be_bytes());
    sortie.write_all(&entete)?;
    sortie.write_all(charge)?;
    sortie.flush()?;
    Ok(())
}
