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

fn octet(etat: &mut u32) -> u8 {
    *etat = etat.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    etat.to_be_bytes()[0]
}

#[test]
fn les_suites_pseudo_aleatoires_respectent_le_budget_et_le_rejeu() {
    let mut etat = 42;
    for longueur in 1..=256 {
        for _ in 0..16 {
            let code = (0..longueur).map(|_| octet(&mut etat)).collect();
            let programme = Programme {
                constantes: vec![i64::MIN, -1, 0, i64::MAX],
                code,
            };
            let budget = 1 + u16::from(octet(&mut etat));
            verifier(&programme, budget);
        }
    }
}

#[test]
fn les_agents_supportent_les_coupures_et_les_inversions_de_bits() {
    let agents: [&[u8]; 4] = [
        include_bytes!("../../../agents/idler.pbc"),
        include_bytes!("../../../agents/walker.pbc"),
        include_bytes!("../../../agents/collector.pbc"),
        include_bytes!("../../../agents/smart.pbc"),
    ];
    for fichier in agents {
        assert_eq!(&fichier[..8], b"PBC1\x01\x00\x00\x00");
        let taille = u32::from_be_bytes(fichier[8..12].try_into().unwrap());
        let code = &fichier[12..];
        assert_eq!(code.len(), taille as usize);
        let mut programme = Programme {
            constantes: vec![],
            code: code.to_vec(),
        };
        for indice in 0..code.len() {
            programme.code.truncate(indice);
            verifier(&programme, 1000);
            programme.code.extend_from_slice(&code[indice..]);

            for bit in 0..8 {
                programme.code[indice] = code[indice] ^ (1 << bit);
                verifier(&programme, 1000);
            }
            programme.code[indice] = code[indice];
        }
    }
}

#[test]
fn une_boucle_sans_halt_s_arrete_avant_la_premiere_instruction_trop_chere() {
    let programme = Programme {
        constantes: vec![],
        code: vec![0x43, 0x71, 0xf0, 0x40, 0xff, 0xfa],
    };
    for (budget, gaz_utilise, trace) in [
        (1, 1, vec![]),
        (2, 1, vec![]),
        (3, 3, vec![]),
        (4, 4, vec![1]),
        (5, 4, vec![2]),
        (6, 6, vec![3]),
        (7, 7, vec![4]),
        (8, 7, vec![5]),
        (9, 9, vec![6]),
        (10, 10, vec![7, 1]),
    ] {
        let (bilan, appels) = executer(&programme, budget);
        assert_eq!(bilan.fault, Some(Faute::OutOfGas), "budget {budget}");
        assert_eq!(bilan.gas_used, gaz_utilise, "budget {budget}");
        assert_eq!(bilan.trace, trace, "budget {budget}");
        assert!(appels.is_empty());
    }
}

#[test]
fn une_longue_trace_reste_exacte_jusqu_au_budget_maximal() {
    let programme = Programme {
        constantes: vec![],
        code: vec![0x43, 0x71, 0xf0, 0x40, 0xff, 0xfa],
    };
    let (bilan, _) = executer(&programme, u16::MAX);
    assert_eq!(bilan.fault, Some(Faute::OutOfGas));
    assert_eq!(bilan.gas_used, u16::MAX);
    assert_eq!(bilan.trace.len(), 10_922);
    for (tour, solde) in bilan.trace.iter().enumerate() {
        assert_eq!(*solde, 65_532 - 6 * tour as i64);
    }
}

#[test]
fn la_derniere_constante_est_accessible_dans_un_programme_de_taille_maximale() {
    let mut programme = Programme {
        constantes: vec![0; 4095],
        code: vec![0x43; 65_530],
    };
    programme.constantes[4094] = i64::MIN;
    programme.code.extend([0x01, 0x0f, 0xfe, 0xf0, 0x00]);
    let (bilan, _) = executer(&programme, u16::MAX);
    assert_eq!(bilan.fault, None);
    assert_eq!(bilan.gas_used, 65_532);
    assert_eq!(bilan.trace, [i64::MIN]);

    programme.code[65_532] = 0xff;
    let (bilan, _) = executer(&programme, u16::MAX);
    assert_eq!(bilan.fault, Some(Faute::BadConst));
    assert_eq!(bilan.gas_used, 65_531);
    assert!(bilan.trace.is_empty());
}

#[test]
fn les_deux_deplacements_extremes_restent_signes() {
    let mut code = vec![0xff; 32_774];
    code[..3].copy_from_slice(&[0x40, 0x7f, 0xff]);
    code[32_770..].copy_from_slice(&[0x43, 0x40, 0x80, 0x00]);
    code[6..8].copy_from_slice(&[0x43, 0x00]);
    let programme = Programme {
        constantes: vec![],
        code,
    };
    let (bilan, _) = executer(&programme, 6);
    assert_eq!(bilan.fault, None);
    assert_eq!(bilan.gas_used, 6);
}

#[test]
fn les_acces_directs_et_indirects_donnent_le_meme_resultat() {
    let mut ecriture_directe = Vec::new();
    let mut lecture_directe = Vec::new();
    let mut memoire = memoire_initiale();
    let mut trace = Vec::new();
    let mut etat = 123;

    for _ in 0..512 {
        let adresse = octet(&mut etat);
        let haut = octet(&mut etat);
        let bas = octet(&mut etat);
        let valeur = i64::from(i16::from_be_bytes([haut, bas]));
        memoire[usize::from(adresse)] = valeur;
        trace.push(valeur);

        ecriture_directe.extend([0x02, haut, bas, 0x33, adresse]);
        ecriture_directe.extend([0x02, 0, adresse, 0x30, 0xf0]);

        lecture_directe.extend([0x02, haut, bas, 0x02, 0, adresse, 0x31]);
        lecture_directe.extend([0x32, adresse, 0xf0]);
    }

    let budget = 512 * 11;
    for mut code in [ecriture_directe, lecture_directe] {
        code.push(0x00);
        let programme = Programme {
            constantes: vec![],
            code,
        };
        let (bilan, appels) = executer(&programme, budget);
        assert_eq!(bilan.fault, None);
        assert_eq!(bilan.gas_used, budget);
        assert_eq!(bilan.mem, memoire);
        assert_eq!(bilan.trace, trace);
        assert!(appels.is_empty());
    }
}
