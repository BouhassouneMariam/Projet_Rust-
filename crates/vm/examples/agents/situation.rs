use aide_tests::Appel;
use contrats::{Action, Environnement, Lecture};

#[derive(Default)]
pub struct Situation {
    pub quantite: i64,
    pub obstacles: u8,
    pub voisins_occupes: u8,
    pub ressources_voisines: u8,
    pub refus: bool,
    pub appels: Vec<Appel>,
}

impl Environnement for Situation {
    type Erreur = &'static str;

    fn sense(&mut self, capteur: u8) -> Result<Lecture, Self::Erreur> {
        self.appels.push(Appel::Sense(capteur));
        let valeur = match capteur {
            4 => self.quantite,
            8 => i64::from(self.obstacles),
            9 => i64::from(self.ressources_voisines),
            13 => i64::from(self.voisins_occupes),
            _ => return Err("Capteur inattendu"),
        };
        Ok(Lecture::Valeur(valeur))
    }

    fn act(&mut self, action: Action, argument: i64) -> Result<bool, Self::Erreur> {
        self.appels.push(Appel::Act(action, argument));
        Ok(!self.refus)
    }

    fn rand(&mut self) -> Result<i64, Self::Erreur> {
        Err("Tirage inattendu")
    }
}
