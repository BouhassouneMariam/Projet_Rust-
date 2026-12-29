use contrats::Faute;

fn verifier(code: &[u8], cible: usize) -> Result<usize, Faute> {
    match code.get(cible) {
        Some(0x43) => Ok(cible),
        _ => Err(Faute::BadJump),
    }
}

pub fn relatif(code: &[u8], suite: usize, deplacement: i16) -> Result<usize, Faute> {
    let cible = suite
        .checked_add_signed(isize::from(deplacement))
        .ok_or(Faute::BadJump)?;
    verifier(code, cible)
}

pub fn absolu(code: &[u8], adresse: i64) -> Result<usize, Faute> {
    let cible = usize::try_from(adresse).map_err(|_| Faute::BadJump)?;
    verifier(code, cible)
}
