use aide_tests::{programme_halt, Appel, EnvironnementSimule, MoteurSimule};
use contrats::{Action, Budget, Faute, Lecture, Moteur};

#[test]
fn les_rappels_simules_gardent_leur_ordre() {
    let mut environnement = EnvironnementSimule {
        lecture: Lecture::Valeur(3),
        tirage: 42,
        action_acceptee: true,
        appels: Vec::new(),
    };
    let budget = Budget::new(1000).unwrap();
    let bilan = MoteurSimule::Rappels
        .executer(&programme_halt(), [0; 256], budget, &mut environnement)
        .unwrap();

    assert_eq!(
        environnement.appels,
        [Appel::Sense(4), Appel::Rand, Appel::Act(Action::Move, 1)]
    );
    assert_eq!(bilan.trace, [3, 42]);
}

#[test]
fn une_faute_de_capteur_interrompt_les_rappels() {
    let mut environnement = EnvironnementSimule {
        lecture: Lecture::Faute(Faute::BadSensor),
        tirage: 42,
        action_acceptee: true,
        appels: Vec::new(),
    };
    let budget = Budget::new(1000).unwrap();
    let bilan = MoteurSimule::Rappels
        .executer(&programme_halt(), [0; 256], budget, &mut environnement)
        .unwrap();

    assert_eq!(bilan.fault, Some(Faute::BadSensor));
    assert_eq!(bilan.act, None);
    assert_eq!(environnement.appels, [Appel::Sense(4)]);
}
