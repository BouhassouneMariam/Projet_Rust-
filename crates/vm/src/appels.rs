use contrats::Faute;

#[derive(Default)]
pub struct PileAppels {
    adresses: [usize; 16],
    hauteur: usize,
}

impl PileAppels {
    pub fn empiler(&mut self, retour: usize) -> Result<(), Faute> {
        let place = self
            .adresses
            .get_mut(self.hauteur)
            .ok_or(Faute::CallStackOverflow)?;
        *place = retour;
        self.hauteur += 1;
        Ok(())
    }

    pub fn depiler(&mut self) -> Result<usize, Faute> {
        self.hauteur = self
            .hauteur
            .checked_sub(1)
            .ok_or(Faute::CallStackUnderflow)?;
        Ok(self.adresses[self.hauteur])
    }
}
