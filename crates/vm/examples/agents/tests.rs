use super::*;
use aide_tests::{Appel, HALT_PBC};
use contrats::{Action, Bilan};

fn charger(nom: &str) -> Programme {
    let (_, code) = programmes::agents()
        .into_iter()
        .find(|(n, _)| *n == nom)
        .unwrap();
    lire_agent(nom, &code).unwrap()
}

fn simuler(nom: &str, quantite: i64) -> (Bilan, Situation) {
    let programme = charger(nom);
    let mut env = Situation {
        quantite,
        ..Situation::default()
    };
    let bilan = Vm
        .executer(&programme, [0; 256], Budget::new(1000).unwrap(), &mut env)
        .unwrap();
    assert_eq!(bilan.fault, None);
    (bilan, env)
}

#[test]
fn idler_termine_sans_action_ni_gaz() {
    assert_eq!(fs::read(dossier().join("idler.pbc")).unwrap(), HALT_PBC);
    let (bilan, env) = simuler("idler", 0);
    assert_eq!(bilan.gas_used, 0);
    assert_eq!(bilan.act, None);
    assert!(env.appels.is_empty());
    assert!(bilan.trace.is_empty());
    assert_eq!(bilan.mem, [0; 256]);
}

#[test]
fn walker_garde_sa_direction_et_tourne_apres_un_refus() {
    let programme = charger("walker");
    let mut memoire = [0; 256];
    memoire[7] = 123;
    let budget = Budget::new(32).unwrap();
    for (direction, succes, suivante) in [
        (0, true, 0),
        (0, false, 1),
        (1, true, 1),
        (1, false, 2),
        (2, false, 3),
        (3, false, 0),
    ] {
        let mut env = Situation {
            refus: !succes,
            ..Situation::default()
        };
        let bilan = Vm.executer(&programme, memoire, budget, &mut env).unwrap();
        assert_eq!(bilan.fault, None);
        assert_eq!(env.appels, [Appel::Act(Action::Move, direction)]);
        assert_eq!(bilan.trace, [i64::from(succes)]);
        assert_eq!(bilan.gas_used, 32);
        memoire[0] = suivante;
        assert_eq!(bilan.mem, memoire);
        memoire = bilan.mem;
    }
}

#[test]
fn collector_attend_sur_une_case_vide() {
    let (bilan, env) = simuler("collector", 0);
    assert_eq!(env.appels, [Appel::Sense(4)]);
    assert_eq!(bilan.act, None);
    assert_eq!(bilan.trace, [0]);
    assert_eq!(bilan.gas_used, 13);
}

#[test]
fn collector_demande_un_seul_ramassage_meme_au_dela_de_cinq_ressources() {
    let (bilan, env) = simuler("collector", 8);
    assert_eq!(env.appels, [Appel::Sense(4), Appel::Act(Action::Take, 0)]);
    assert_eq!(bilan.trace, [8, 1]);
    assert_eq!(bilan.gas_used, 27);
}

#[test]
fn smart_ramasse_sur_sa_case_avant_de_chercher_ailleurs() {
    let (bilan, env) = simuler("smart", 2);
    assert_eq!(env.appels, [Appel::Sense(4), Appel::Act(Action::Take, 0)]);
    assert_eq!(bilan.trace, [1]);
    assert_eq!(bilan.gas_used, 24);
}

#[test]
fn smart_choisit_une_ressource_accessible_ou_une_case_libre() {
    let programme = charger("smart");
    let budget = Budget::new(1000).unwrap();
    for obstacles in 0..16 {
        for voisins_occupes in 0..16 {
            for ressources_voisines in 0..16 {
                let mut env = Situation {
                    obstacles,
                    voisins_occupes,
                    ressources_voisines,
                    ..Situation::default()
                };
                let bilan = Vm.executer(&programme, [0; 256], budget, &mut env).unwrap();
                assert_eq!(bilan.fault, None);
                let libres =
                    (0..4).filter(|d| obstacles & (1 << d) == 0 && voisins_occupes & (1 << d) == 0);
                let choix = libres
                    .clone()
                    .find(|d| ressources_voisines & (1 << d) != 0)
                    .or_else(|| libres.into_iter().next());
                let mut appels = vec![
                    Appel::Sense(4),
                    Appel::Sense(8),
                    Appel::Sense(13),
                    Appel::Sense(9),
                ];
                if let Some(direction) = choix {
                    appels.push(Appel::Act(Action::Move, direction));
                    assert_eq!(bilan.trace, [1]);
                } else {
                    assert!(bilan.trace.is_empty());
                    assert!(bilan.act.is_none());
                }
                assert_eq!(env.appels, appels, "obstacles={obstacles} agents={voisins_occupes} ressources={ressources_voisines}");
            }
        }
    }
}

#[test]
fn smart_ne_retente_pas_une_action_refusee() {
    let mut env = Situation {
        refus: true,
        ..Situation::default()
    };
    let bilan = Vm
        .executer(
            &charger("smart"),
            [0; 256],
            Budget::new(1000).unwrap(),
            &mut env,
        )
        .unwrap();
    assert_eq!(bilan.fault, None);
    assert_eq!(bilan.trace, [0]);
    assert_eq!(env.appels.last(), Some(&Appel::Act(Action::Move, 0)));
}
