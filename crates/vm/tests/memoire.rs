use contrats::{Faute, Memoire};
use vm::memoire::{load, store};
use vm::Pile;

#[test]
fn store_retire_le_sommet_et_load_en_fait_une_copie() {
    let mut pile = Pile::default();
    let mut memoire: Memoire = [0; 256];
    pile.empiler(3).unwrap();
    pile.empiler(-42).unwrap();

    store(&mut pile, &mut memoire, 7).unwrap();
    assert_eq!(pile.valeurs(), &[3]);
    assert_eq!(memoire[7], -42);

    load(&mut pile, &memoire, 7).unwrap();
    assert_eq!(pile.valeurs(), &[3, -42]);
    assert_eq!(memoire[7], -42);
}

#[test]
fn chaque_adresse_directe_designe_une_case_distincte() {
    let mut pile = Pile::default();
    let mut memoire = [0; 256];

    for adresse in 0..=u8::MAX {
        pile.empiler(i64::from(adresse) + 1).unwrap();
        store(&mut pile, &mut memoire, adresse).unwrap();
    }

    for adresse in 0..=u8::MAX {
        let valeur = i64::from(adresse) + 1;
        assert_eq!(memoire[usize::from(adresse)], valeur);
        load(&mut pile, &memoire, adresse).unwrap();
        assert_eq!(pile.depiler(), Ok(valeur));
    }
}

#[test]
fn store_sans_valeur_conserve_la_memoire() {
    let mut pile = Pile::default();
    let mut memoire = [42; 256];
    assert_eq!(
        store(&mut pile, &mut memoire, 0),
        Err(Faute::StackUnderflow)
    );
    assert_eq!(memoire, [42; 256]);
}

#[test]
fn load_sur_une_pile_pleine_refuse_la_valeur() {
    let mut pile = Pile::default();
    for valeur in 0..64 {
        pile.empiler(valeur).unwrap();
    }

    assert_eq!(load(&mut pile, &[42; 256], 255), Err(Faute::StackOverflow));
    assert_eq!(pile.sommet(), Ok(63));
}
