use crate::Pile;
use contrats::Faute;

pub fn add(pile: &mut Pile) -> Result<(), Faute> {
    pile.binaire(|a, b| Ok(a.wrapping_add(b)))
}

pub fn sub(pile: &mut Pile) -> Result<(), Faute> {
    pile.binaire(|a, b| Ok(a.wrapping_sub(b)))
}

pub fn mul(pile: &mut Pile) -> Result<(), Faute> {
    pile.binaire(|a, b| Ok(a.wrapping_mul(b)))
}

pub fn div(pile: &mut Pile) -> Result<(), Faute> {
    pile.binaire(|a, b| {
        if b == 0 {
            return Err(Faute::DivByZero);
        }
        Ok(a.wrapping_div(b))
    })
}

pub fn modulo(pile: &mut Pile) -> Result<(), Faute> {
    pile.binaire(|a, b| {
        if b == 0 {
            return Err(Faute::DivByZero);
        }
        Ok(a.wrapping_rem(b))
    })
}

pub fn neg(pile: &mut Pile) -> Result<(), Faute> {
    pile.unaire(i64::wrapping_neg)
}
