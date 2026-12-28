use contrats::Faute;

const CAPACITE: usize = 64;

pub struct Pile {
    donnees: [i64; CAPACITE],
    hauteur: usize,
}

impl Default for Pile {
    fn default() -> Self {
        Self {
            donnees: [0; CAPACITE],
            hauteur: 0,
        }
    }
}

impl Pile {
    pub fn valeurs(&self) -> &[i64] {
        &self.donnees[..self.hauteur]
    }

    pub fn vider(&mut self) {
        self.hauteur = 0;
    }

    pub fn empiler(&mut self, valeur: i64) -> Result<(), Faute> {
        let place = self
            .donnees
            .get_mut(self.hauteur)
            .ok_or(Faute::StackOverflow)?;
        *place = valeur;
        self.hauteur += 1;
        Ok(())
    }

    pub fn depiler(&mut self) -> Result<i64, Faute> {
        let valeur = self
            .valeurs()
            .last()
            .copied()
            .ok_or(Faute::StackUnderflow)?;
        self.hauteur -= 1;
        Ok(valeur)
    }
}
