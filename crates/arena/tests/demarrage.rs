use aide_tests::{programme_halt, MoteurSimule};
use contrats::{Action, Budget, Environnement, Faute, Lecture, Moteur, Tentative};
use std::convert::Infallible;

struct Ligne {
    position: usize,
    cases: [i64; 4],
}

impl Environnement for Ligne {
    type Erreur = Infallible;

    fn sense(&mut self, capteur: u8) -> Result<Lecture, Infallible> {
        match capteur {
            4 => Ok(Lecture::Valeur(self.cases[self.position])),
            _ => Ok(Lecture::Faute(Faute::BadSensor)),
        }
    }

    fn act(&mut self, action: Action, argument: i64) -> Result<bool, Infallible> {
        if action == Action::Move && argument == 1 && self.position + 1 < self.cases.len() {
            self.position += 1;
            return Ok(true);
        }
        Ok(false)
    }

    fn rand(&mut self) -> Result<i64, Infallible> {
        Ok(42)
    }
}

#[test]
fn un_moteur_simule_deplace_un_agent_sur_la_ligne() {
    let mut ligne = Ligne {
        position: 0,
        cases: [0, 3, 0, 0],
    };
    let mut moteur = MoteurSimule::Tenter(Action::Move, 1);
    let budget = Budget::new(1000).unwrap();
    let bilan = moteur
        .executer(&programme_halt(), [0; 256], budget, &mut ligne)
        .unwrap();

    assert_eq!(ligne.position, 1);
    assert_eq!(ligne.sense(4), Ok(Lecture::Valeur(3)));
    assert_eq!(
        bilan.act,
        Some(Tentative {
            kind: Action::Move,
            arg: 1,
            ok: true
        })
    );
}

#[test]
fn un_deplacement_refuse_reste_une_action_sans_faute() {
    let mut ligne = Ligne {
        position: 3,
        cases: [0; 4],
    };
    let mut moteur = MoteurSimule::Tenter(Action::Move, 1);
    let budget = Budget::new(1000).unwrap();
    let bilan = moteur
        .executer(&programme_halt(), [0; 256], budget, &mut ligne)
        .unwrap();

    assert_eq!(ligne.position, 3);
    assert_eq!(bilan.fault, None);
    assert_eq!(
        bilan.act,
        Some(Tentative {
            kind: Action::Move,
            arg: 1,
            ok: false
        })
    );
}
