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

    pub fn sommet(&self) -> Result<i64, Faute> {
        self.valeurs().last().copied().ok_or(Faute::StackUnderflow)
    }

    pub fn depiler(&mut self) -> Result<i64, Faute> {
        let valeur = self.sommet()?;
        self.hauteur -= 1;
        Ok(valeur)
    }

    pub(crate) fn unaire(&mut self, operation: fn(i64) -> i64) -> Result<(), Faute> {
        let [.., a] = &mut self.donnees[..self.hauteur] else {
            return Err(Faute::StackUnderflow);
        };
        *a = operation(*a);
        Ok(())
    }

    pub(crate) fn binaire(
        &mut self,
        operation: fn(i64, i64) -> Result<i64, Faute>,
    ) -> Result<(), Faute> {
        let [.., a, b] = &mut self.donnees[..self.hauteur] else {
            return Err(Faute::StackUnderflow);
        };
        *a = operation(*a, *b)?;
        self.hauteur -= 1;
        Ok(())
    }

    pub fn dupliquer(&mut self) -> Result<(), Faute> {
        self.empiler(self.sommet()?)
    }

    pub fn echanger(&mut self) -> Result<(), Faute> {
        let [.., a, b] = &mut self.donnees[..self.hauteur] else {
            return Err(Faute::StackUnderflow);
        };
        std::mem::swap(a, b);
        Ok(())
    }

    pub fn copier_avant_dernier(&mut self) -> Result<(), Faute> {
        let [.., a, _] = self.valeurs() else {
            return Err(Faute::StackUnderflow);
        };
        self.empiler(*a)
    }

    pub fn tourner(&mut self) -> Result<(), Faute> {
        let [.., a, b, c] = &mut self.donnees[..self.hauteur] else {
            return Err(Faute::StackUnderflow);
        };
        (*a, *b, *c) = (*b, *c, *a);
        Ok(())
    }

    pub fn empiler_constante(&mut self, constantes: &[i64], indice: u16) -> Result<(), Faute> {
        let valeur = constantes.get(usize::from(indice)).ok_or(Faute::BadConst)?;
        self.empiler(*valeur)
    }

    pub fn remplacer_indice_par_constante(&mut self, constantes: &[i64]) -> Result<(), Faute> {
        let sommet = self.donnees[..self.hauteur]
            .last_mut()
            .ok_or(Faute::StackUnderflow)?;
        let indice = usize::try_from(*sommet).map_err(|_| Faute::BadConst)?;
        *sommet = *constantes.get(indice).ok_or(Faute::BadConst)?;
        Ok(())
    }
}
