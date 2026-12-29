use contrats::Faute;
use vm::Pile;

#[test]
fn retire_en_premier_la_derniere_valeur_ajoutee() {
    let mut pile = Pile::default();
    assert_eq!(pile.depiler(), Err(Faute::StackUnderflow));

    pile.empiler(i64::MIN).unwrap();
    pile.empiler(i64::MAX).unwrap();

    assert_eq!(pile.valeurs(), &[i64::MIN, i64::MAX]);
    assert_eq!(pile.depiler(), Ok(i64::MAX));
    assert_eq!(pile.depiler(), Ok(i64::MIN));
    assert_eq!(pile.depiler(), Err(Faute::StackUnderflow));
}

#[test]
fn refuse_la_65e_valeur_sans_ecraser_le_sommet() {
    let mut pile = Pile::default();
    for valeur in 0..64 {
        pile.empiler(valeur).unwrap();
    }

    assert_eq!(pile.empiler(99), Err(Faute::StackOverflow));
    assert_eq!(pile.depiler(), Ok(63));
    pile.empiler(99).unwrap();
    assert_eq!(pile.depiler(), Ok(99));
    assert_eq!(pile.depiler(), Ok(62));
}

#[test]
fn repart_a_vide_au_tour_suivant() {
    let mut pile = Pile::default();
    pile.empiler(42).unwrap();
    pile.vider();

    assert!(pile.valeurs().is_empty());
    assert_eq!(pile.depiler(), Err(Faute::StackUnderflow));
    pile.empiler(-3).unwrap();
    assert_eq!(pile.valeurs(), &[-3]);
}

#[test]
fn dup_copie_le_sommet_et_over_copie_la_valeur_precedente() {
    let mut pile = Pile::default();
    pile.empiler(2).unwrap();
    pile.empiler(3).unwrap();

    pile.copier_avant_dernier().unwrap();
    assert_eq!(pile.valeurs(), &[2, 3, 2]);
    pile.dupliquer().unwrap();
    assert_eq!(pile.valeurs(), &[2, 3, 2, 2]);
}

#[test]
fn swap_et_rot_ne_modifient_que_les_derniers_elements() {
    let mut pile = Pile::default();
    for valeur in [9, 1, 2, 3] {
        pile.empiler(valeur).unwrap();
    }

    pile.echanger().unwrap();
    assert_eq!(pile.valeurs(), &[9, 1, 3, 2]);
    pile.tourner().unwrap();
    assert_eq!(pile.valeurs(), &[9, 3, 2, 1]);
}

#[test]
fn refuse_les_operations_sans_assez_de_valeurs() {
    let mut pile = Pile::default();
    assert_eq!(pile.dupliquer(), Err(Faute::StackUnderflow));
    pile.empiler(1).unwrap();
    assert_eq!(pile.echanger(), Err(Faute::StackUnderflow));
    assert_eq!(pile.copier_avant_dernier(), Err(Faute::StackUnderflow));

    pile.empiler(2).unwrap();
    assert_eq!(pile.tourner(), Err(Faute::StackUnderflow));
    assert_eq!(pile.valeurs(), &[1, 2]);
}

#[test]
fn une_pile_pleine_accepte_les_permutations_mais_pas_les_copies() {
    let mut pile = Pile::default();
    for valeur in 0..64 {
        pile.empiler(valeur).unwrap();
    }

    assert_eq!(pile.dupliquer(), Err(Faute::StackOverflow));
    assert_eq!(pile.copier_avant_dernier(), Err(Faute::StackOverflow));
    pile.echanger().unwrap();
    pile.tourner().unwrap();
    assert_eq!(&pile.valeurs()[61..], &[63, 62, 61]);
}

#[test]
fn const_ajoute_la_valeur_et_constx_remplace_son_indice() {
    let constantes = [42, -7];
    let mut pile = Pile::default();
    pile.empiler_constante(&constantes, 1).unwrap();
    pile.empiler(0).unwrap();
    pile.remplacer_indice_par_constante(&constantes).unwrap();
    assert_eq!(pile.valeurs(), &[-7, 42]);
}

#[test]
fn constx_fonctionne_meme_sur_une_pile_pleine() {
    let mut pile = Pile::default();
    for _ in 0..64 {
        pile.empiler(0).unwrap();
    }

    assert_eq!(pile.empiler_constante(&[42], 0), Err(Faute::StackOverflow));
    pile.remplacer_indice_par_constante(&[42]).unwrap();
    assert_eq!(pile.valeurs().len(), 64);
    assert_eq!(pile.sommet(), Ok(42));
}

#[test]
fn distingue_un_indice_absent_d_un_indice_invalide() {
    let mut pile = Pile::default();
    assert_eq!(
        pile.remplacer_indice_par_constante(&[42]),
        Err(Faute::StackUnderflow)
    );
    assert_eq!(pile.empiler_constante(&[42], 1), Err(Faute::BadConst));

    for indice in [-1, 1, i64::MAX] {
        pile.empiler(indice).unwrap();
        assert_eq!(
            pile.remplacer_indice_par_constante(&[42]),
            Err(Faute::BadConst)
        );
        assert_eq!(pile.depiler(), Ok(indice));
    }
}
