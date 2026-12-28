use aide_tests::{ChargeurSimule, EnvironnementSimule, MoteurSimule, HALT_PBC};
use contrats::{Action, Budget, Chargeur, Environnement, Lecture, Moteur};
use std::io::ErrorKind;

#[test]
fn une_session_simulee_utilise_la_memoire_de_chaque_demande() {
    let programme = ChargeurSimule.charger(HALT_PBC).unwrap();
    let mut client = EnvironnementSimule {
        lecture: Lecture::Valeur(0),
        action_acceptee: false,
        tirage: 0,
        appels: Vec::new(),
    };
    let budget = Budget::new(1000).unwrap();
    let mut moteur = MoteurSimule::Inactif;

    for valeur in [7, 0] {
        let mut memoire = [0; 256];
        memoire[0] = valeur;
        let bilan = moteur
            .executer(&programme, memoire, budget, &mut client)
            .unwrap();

        assert_eq!(bilan.mem, memoire);
        assert_eq!(bilan.gas_used, 0);
        assert_eq!(bilan.fault, None);
        assert_eq!(bilan.act, None);
        assert!(bilan.trace.is_empty());
    }
    assert!(client.appels.is_empty());
}

struct ClientDeconnecte;

impl Environnement for ClientDeconnecte {
    type Erreur = ErrorKind;

    fn sense(&mut self, _capteur: u8) -> Result<Lecture, ErrorKind> {
        Err(ErrorKind::UnexpectedEof)
    }

    fn act(&mut self, _action: Action, _argument: i64) -> Result<bool, ErrorKind> {
        Err(ErrorKind::UnexpectedEof)
    }

    fn rand(&mut self) -> Result<i64, ErrorKind> {
        Err(ErrorKind::UnexpectedEof)
    }
}

#[test]
fn une_coupure_ne_produit_pas_de_bilan() {
    let programme = ChargeurSimule.charger(HALT_PBC).unwrap();
    let budget = Budget::new(1000).unwrap();
    let resultat =
        MoteurSimule::Rappels.executer(&programme, [0; 256], budget, &mut ClientDeconnecte);

    assert_eq!(resultat, Err(ErrorKind::UnexpectedEof));
}
