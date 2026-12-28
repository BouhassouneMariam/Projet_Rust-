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

pub fn eq(pile: &mut Pile) -> Result<(), Faute> {
    pile.binaire(|a, b| Ok(i64::from(a == b)))
}

pub fn lt(pile: &mut Pile) -> Result<(), Faute> {
    pile.binaire(|a, b| Ok(i64::from(a < b)))
}

pub fn gt(pile: &mut Pile) -> Result<(), Faute> {
    pile.binaire(|a, b| Ok(i64::from(a > b)))
}

pub fn not(pile: &mut Pile) -> Result<(), Faute> {
    pile.unaire(|a| i64::from(a == 0))
}

pub fn and(pile: &mut Pile) -> Result<(), Faute> {
    pile.binaire(|a, b| Ok(a & b))
}

pub fn or(pile: &mut Pile) -> Result<(), Faute> {
    pile.binaire(|a, b| Ok(a | b))
}

pub fn xor(pile: &mut Pile) -> Result<(), Faute> {
    pile.binaire(|a, b| Ok(a ^ b))
}

pub fn bnot(pile: &mut Pile) -> Result<(), Faute> {
    pile.unaire(|a| !a)
}
