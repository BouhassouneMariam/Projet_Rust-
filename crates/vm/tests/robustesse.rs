use aide_tests::{Appel, EnvironnementSimule};
use contrats::{Bilan, Budget, Faute, Lecture, Moteur, Programme, Tentative};
use vm::Vm;

fn memoire_initiale() -> [i64; 256] {
    let mut memoire = [0; 256];
    memoire[0] = i64::MIN;
    memoire[255] = i64::MAX;
    memoire
}

fn executer(programme: &Programme, budget: u16) -> (Bilan, Vec<Appel>) {
    let memoire = memoire_initiale();
    let mut env = EnvironnementSimule {
        lecture: Lecture::Valeur(3),
        tirage: -7,
        action_acceptee: true,
        appels: Vec::new(),
    };
    let bilan = Vm
        .executer(programme, memoire, Budget::new(budget).unwrap(), &mut env)
        .unwrap();
    (bilan, env.appels)
}

fn verifier(programme: &Programme, budget: u16) {
    let (bilan, appels) = executer(programme, budget);
    assert!(bilan.gas_used <= budget, "budget {budget}, {programme:?}");

    let mut minimum = bilan.trace.len();
    let mut tentative = None;
    for appel in &appels {
        minimum += match *appel {
            Appel::Sense(_) => 8,
            Appel::Rand => 5,
            Appel::Act(kind, arg) => {
                assert!(tentative.is_none(), "deux actions pour {programme:?}");
                tentative = Some(Tentative {
                    kind,
                    arg,
                    ok: true,
                });
                12
            }
        };
    }
    assert!(
        minimum <= usize::from(bilan.gas_used),
        "coût incohérent pour {programme:?}"
    );
    assert_eq!(bilan.act, tentative, "{programme:?}");

    let (rejeu, rappels) = executer(programme, budget);
    assert_eq!(appels, rappels, "budget {budget}, {programme:?}");
    assert_eq!(bilan, rejeu, "budget {budget}, {programme:?}");
}

#[test]
fn toutes_les_combinaisons_de_deux_octets_sont_rejouables() {
    let mut programme = Programme {
        constantes: vec![],
        code: vec![0; 2],
    };
    for mot in 0..=u16::MAX {
        programme.code.copy_from_slice(&mot.to_be_bytes());
        verifier(&programme, 32);
    }
}

#[test]
fn une_instruction_tronquee_ne_produit_aucun_effet() {
    for opcode in [0x01, 0x02, 0x40, 0x41, 0x42, 0x50] {
        for octet in 0..=u8::MAX {
            let programme = Programme {
                constantes: vec![],
                code: vec![opcode, octet],
            };
            let (bilan, appels) = executer(&programme, 1);
            assert_eq!(bilan.fault, Some(Faute::Truncated), "{programme:?}");
            assert_eq!(bilan.gas_used, 0);
            assert!(appels.is_empty());
            assert!(bilan.trace.is_empty());
            assert_eq!(bilan.act, None);
            assert_eq!(bilan.mem, memoire_initiale());
        }
    }
}
