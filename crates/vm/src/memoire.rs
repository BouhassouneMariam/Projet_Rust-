use crate::Pile;
use contrats::{Faute, Memoire};

pub fn load(pile: &mut Pile, memoire: &Memoire, adresse: u8) -> Result<(), Faute> {
    pile.empiler(memoire[usize::from(adresse)])
}

pub fn store(pile: &mut Pile, memoire: &mut Memoire, adresse: u8) -> Result<(), Faute> {
    memoire[usize::from(adresse)] = pile.depiler()?;
    Ok(())
}
