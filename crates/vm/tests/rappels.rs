use aide_tests::{Appel, EnvironnementSimule};
use contrats::{
    Action, Bilan, Budget, Environnement, Faute, Lecture, Moteur, Programme, Tentative,
};
use vm::Vm;

fn environnement() -> EnvironnementSimule {
    EnvironnementSimule {
        lecture: Lecture::Valeur(3),
        tirage: 42,
        action_acceptee: true,
        appels: Vec::new(),
    }
}

fn programme(code: &[u8]) -> Programme {
    Programme {
        constantes: vec![],
        code: code.to_vec(),
    }
}

fn executer(code: &[u8], budget: u16, env: &mut EnvironnementSimule) -> Bilan {
    Vm.executer(
        &programme(code),
        [0; 256],
        Budget::new(budget).unwrap(),
        env,
    )
    .unwrap()
}

#[test]
fn les_rappels_suivent_les_instructions_et_empilent_leurs_reponses() {
    let mut env = environnement();
    let code = [0x60, 4, 0xf0, 0x70, 0xf0, 0x02, 0, 1, 0x61, 0, 0xf0, 0x00];
    let bilan = executer(&code, 29, &mut env);
    assert_eq!(
        env.appels,
        [Appel::Sense(4), Appel::Rand, Appel::Act(Action::Move, 1)]
    );
    assert_eq!(bilan.trace, [3, 42, 1]);
    assert_eq!(bilan.fault, None);
    assert_eq!(bilan.gas_used, 29);
}

#[test]
fn un_capteur_en_faute_interrompt_le_tour() {
    let mut env = environnement();
    env.lecture = Lecture::Faute(Faute::BadSensor);
    let bilan = executer(&[0x60, 200, 0x70], 20, &mut env);
    assert_eq!(env.appels, [Appel::Sense(200)]);
    assert_eq!(bilan.fault, Some(Faute::BadSensor));
    assert_eq!(bilan.gas_used, 8);
}

#[test]
fn une_action_refusee_compte_et_le_second_act_ne_declenche_aucun_rappel() {
    for (k, kind) in [
        (0, Action::Move),
        (1, Action::Take),
        (2, Action::Drop),
        (3, Action::Eat),
    ] {
        let mut env = environnement();
        env.action_acceptee = false;
        let bilan = executer(&[0x02, 0, 7, 0x61, k, 0x04, 0xf0, 0x61, 0], 27, &mut env);
        assert_eq!(env.appels, [Appel::Act(kind, 7)]);
        assert_eq!(
            bilan.act,
            Some(Tentative {
                kind,
                arg: 7,
                ok: false
            })
        );
        assert_eq!(bilan.trace, [0]);
        assert_eq!(bilan.fault, Some(Faute::AlreadyActed));
        assert_eq!(bilan.gas_used, 27);
    }
}

#[test]
fn les_instructions_refusees_ne_contactent_pas_le_monde() {
    let mut env = environnement();
    for (code, budget, faute) in [
        (&[0x70][..], 4, Faute::OutOfGas),
        (&[0x60, 3], 7, Faute::OutOfGas),
        (&[0x02, 0, 0, 0x61, 0], 12, Faute::OutOfGas),
        (&[0x02, 0, 0, 0x61, 4], 13, Faute::BadAction),
        (&[0x61, 0], 12, Faute::StackUnderflow),
    ] {
        let bilan = executer(code, budget, &mut env);
        assert_eq!(bilan.fault, Some(faute));
        assert_eq!(bilan.act, None);
        assert!(env.appels.is_empty());
    }
}

#[test]
fn une_coupure_remonte_sans_bilan() {
    struct ConnexionCoupee;

    impl Environnement for ConnexionCoupee {
        type Erreur = &'static str;
        fn sense(&mut self, _: u8) -> Result<Lecture, Self::Erreur> {
            Err("sense")
        }
        fn act(&mut self, _: Action, _: i64) -> Result<bool, Self::Erreur> {
            Err("act")
        }
        fn rand(&mut self) -> Result<i64, Self::Erreur> {
            Err("rand")
        }
    }

    for (code, cause) in [
        (&[0x60, 0][..], "sense"),
        (&[0x02, 0, 1, 0x61, 1], "act"),
        (&[0x70], "rand"),
    ] {
        let bilan = Vm.executer(
            &programme(code),
            [0; 256],
            Budget::new(1000).unwrap(),
            &mut ConnexionCoupee,
        );
        assert_eq!(bilan, Err(cause));
    }
}

#[test]
fn deux_tours_ne_partagent_que_la_memoire_transmise() {
    let mut vm = Vm;
    let mut env = environnement();
    let budget = Budget::new(30).unwrap();
    let premier = programme(&[0x70, 0x33, 7, 0x70, 0xf0, 0x70, 0x50, 0, 0, 0x43, 0x00]);
    let bilan = vm.executer(&premier, [0; 256], budget, &mut env).unwrap();
    assert_eq!(bilan.fault, None);
    assert_eq!(bilan.trace, [42]);
    let suivant = programme(&[0x32, 7, 0x04, 0xf0, 0x51]);
    let suite = vm.executer(&suivant, bilan.mem, budget, &mut env).unwrap();
    assert_eq!(suite.trace, [42]);
    assert_eq!(suite.fault, Some(Faute::CallStackUnderflow));
    assert_eq!(suite.gas_used, 9);
    let vide = vm
        .executer(&programme(&[0x03]), [0; 256], budget, &mut env)
        .unwrap();
    assert_eq!(vide.fault, Some(Faute::StackUnderflow));
    assert_eq!(vide.mem[7], 0);
}

#[test]
fn chaque_tour_peut_tenter_une_action_meme_apres_une_faute() {
    let mut vm = Vm;
    let mut env = environnement();
    let budget = Budget::new(14).unwrap();
    let code = programme(&[0x02, 0, 2, 0x61, 0, 0xf0, 0xff]);
    for _ in 0..2 {
        let bilan = vm.executer(&code, [0; 256], budget, &mut env).unwrap();
        assert_eq!(bilan.fault, Some(Faute::BadOpcode));
        assert_eq!(bilan.gas_used, 14);
        assert_eq!(bilan.trace, [1]);
        assert_eq!(
            bilan.act,
            Some(Tentative {
                kind: Action::Move,
                arg: 2,
                ok: true
            })
        );
    }
    assert_eq!(
        env.appels,
        [Appel::Act(Action::Move, 2), Appel::Act(Action::Move, 2)]
    );
}
