use crate::Pile;
use contrats::{Faute, Memoire};

pub fn load(pile: &mut Pile, memoire: &Memoire, adresse: u8) -> Result<(), Faute> {
    pile.empiler(memoire[usize::from(adresse)])
}

pub fn store(pile: &mut Pile, memoire: &mut Memoire, adresse: u8) -> Result<(), Faute> {
    memoire[usize::from(adresse)] = pile.depiler()?;
    Ok(())
}

fn adresse_indirecte(pile: &Pile) -> Result<u8, Faute> {
    u8::try_from(pile.sommet()?).map_err(|_| Faute::OutOfBounds)
}

pub fn loadx(pile: &mut Pile, memoire: &Memoire) -> Result<(), Faute> {
    let adresse = adresse_indirecte(pile)?;
    pile.depiler()?;
    load(pile, memoire, adresse)
}

pub fn storex(pile: &mut Pile, memoire: &mut Memoire) -> Result<(), Faute> {
    if pile.valeurs().len() < 2 {
        return Err(Faute::StackUnderflow);
    }

    let adresse = adresse_indirecte(pile)?;
    pile.depiler()?;
    store(pile, memoire, adresse)
}
