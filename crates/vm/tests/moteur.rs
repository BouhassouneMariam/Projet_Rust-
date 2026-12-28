use aide_tests::EnvironnementSimule;
use contrats::{Bilan, Budget, Faute, Lecture, Moteur, Programme};
use vm::Vm;

fn executer(code: &[u8], budget: u16) -> Bilan {
    let programme = Programme {
        constantes: vec![42],
        code: code.to_vec(),
    };
    let mut environnement = EnvironnementSimule {
        lecture: Lecture::Valeur(0),
        action_acceptee: false,
        tirage: 0,
        appels: Vec::new(),
    };
    Vm.executer(
        &programme,
        [0; 256],
        Budget::new(budget).unwrap(),
        &mut environnement,
    )
    .unwrap()
}

#[test]
fn halt_termine_le_tour_sans_lire_la_suite() {
    let bilan = executer(&[0x00, 0xff], 1);
    assert_eq!(bilan.fault, None);
    assert_eq!(bilan.gas_used, 0);
}

#[test]
fn le_budget_exact_permet_encore_halt() {
    let code = [0x02, 0, 2, 0x02, 0, 3, 0x10, 0x33, 0, 0x00];
    let bilan = executer(&code, 8);
    assert_eq!(bilan.fault, None);
    assert_eq!(bilan.mem[0], 5);
    assert_eq!(bilan.gas_used, 8);

    let refus = executer(&code, 7);
    assert_eq!(refus.fault, Some(Faute::OutOfGas));
    assert_eq!(refus.mem[0], 0);
    assert_eq!(refus.gas_used, 4);
}

#[test]
fn le_decodage_precede_le_paiement_meme_sans_gaz() {
    for (fin, faute) in [
        (&[][..], Faute::PcOutOfRange),
        (&[0xff], Faute::BadOpcode),
        (&[0x02, 0], Faute::Truncated),
    ] {
        let code = [&[0x02, 0, 1][..], fin].concat();
        let bilan = executer(&code, 1);
        assert_eq!(bilan.fault, Some(faute));
        assert_eq!(bilan.gas_used, 1);
    }
}

#[test]
fn une_instruction_payee_peut_fauter_sans_annuler_les_ecritures() {
    let code = [0x01, 0, 0, 0x33, 7, 0x32, 7, 0x02, 0, 0, 0x13, 0x00];
    let bilan = executer(&code, 16);
    assert_eq!(bilan.fault, Some(Faute::DivByZero));
    assert_eq!(bilan.mem[7], 42);
    assert_eq!(bilan.gas_used, 16);
}

#[test]
fn gas_lit_le_solde_apres_paiement_et_trace_depile() {
    let bilan = executer(&[0x71, 0xf0, 0x71, 0xf0, 0xf0], 1000);
    assert_eq!(bilan.trace, [998, 995]);
    assert_eq!(bilan.fault, Some(Faute::StackUnderflow));
    assert_eq!(bilan.gas_used, 7);
}

#[test]
fn le_manque_de_gaz_est_prioritaire_sur_la_pile_pleine() {
    let code = [0x02, 0, 1].repeat(65);
    assert_eq!(executer(&code, 64).fault, Some(Faute::OutOfGas));
    assert_eq!(executer(&code, 65).fault, Some(Faute::StackOverflow));
}

#[test]
fn un_saut_peut_atteindre_un_marqueur_dans_un_operande() {
    let bilan = executer(&[0x40, 0, 2, 0x02, 0, 0x43, 0x00], 3);
    assert_eq!(bilan.fault, None);
    assert_eq!(bilan.gas_used, 3);
}

#[test]
fn les_sauts_conditionnels_ne_verifient_que_les_cibles_prises() {
    for (opcode, condition) in [(0x41, 0), (0x42, 1)] {
        let mut code = [0x02, 0, condition, opcode, 0x7f, 0xff, 0x00];
        assert_eq!(executer(&code, 3).fault, Some(Faute::BadJump));
        code[2] = 1 - condition;
        assert_eq!(executer(&code, 3).fault, None);
    }
}

#[test]
fn jmpx_attend_une_adresse_absolue_marquee() {
    let mut code = [0x02, 0, 4, 0x44, 0x43, 0x00];
    assert_eq!(executer(&code, 5).fault, None);
    for cible in [-1_i16, 5, 6] {
        code[1..3].copy_from_slice(&cible.to_be_bytes());
        assert_eq!(executer(&code, 5).fault, Some(Faute::BadJump));
    }
}

#[test]
fn le_gaz_borne_une_boucle_qui_revient_en_arriere() {
    let bilan = executer(&[0x43, 0x40, 0xff, 0xfc], u16::MAX);
    assert_eq!(bilan.fault, Some(Faute::OutOfGas));
    assert_eq!(bilan.gas_used, u16::MAX);
    assert_eq!(executer(&[0x40, 0xff, 0xfc], 2).fault, Some(Faute::BadJump));
}

#[test]
fn deux_appels_imbriques_reprennent_a_la_suite_de_chaque_appel() {
    let code = [
        0x50, 0, 2, 0xf0, 0x00, 0x43, 0x02, 0, 12, 0x52, 0x15, 0x51, 0x43, 0x02, 0, 7, 0x51,
    ];
    let bilan = executer(&code, 28);
    assert_eq!(bilan.fault, None);
    assert_eq!(bilan.trace, [-7]);
    assert_eq!(bilan.gas_used, 28);
}

#[test]
fn la_pile_des_appels_est_limitee_a_seize_adresses() {
    let bilan = executer(&[0x43, 0x50, 0xff, 0xfc], 120);
    assert_eq!(bilan.fault, Some(Faute::CallStackOverflow));
    assert_eq!(bilan.gas_used, 17 * 7);
}

#[test]
fn un_retour_sans_appel_et_un_appel_sans_cible_ont_des_fautes_distinctes() {
    assert_eq!(executer(&[0x51], 4).fault, Some(Faute::CallStackUnderflow));
    assert_eq!(executer(&[0x52], 7).fault, Some(Faute::StackUnderflow));
    assert_eq!(executer(&[0x50, 0, 0, 0x00], 6).fault, Some(Faute::BadJump));
}

#[test]
fn les_indices_invalides_sont_factures_et_interrompent_le_programme() {
    for (code, cout, faute) in [
        (&[0x01, 0, 1, 0x00][..], 1, Faute::BadConst),
        (&[0x02, 0xff, 0xff, 0x08, 0x00], 3, Faute::BadConst),
        (&[0x02, 1, 0, 0x30, 0x00], 5, Faute::OutOfBounds),
        (
            &[0x01, 0, 0, 0x02, 0xff, 0xff, 0x31, 0x00],
            7,
            Faute::OutOfBounds,
        ),
    ] {
        let bilan = executer(code, 1000);
        assert_eq!(bilan.fault, Some(faute));
        assert_eq!(bilan.gas_used, cout);
        assert_eq!(bilan.mem, [0; 256]);
    }
}
