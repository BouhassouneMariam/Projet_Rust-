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
