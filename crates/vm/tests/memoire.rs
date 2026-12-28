use contrats::{Faute, Memoire};
use vm::memoire::{load, loadx, store, storex};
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

#[test]
fn storex_prend_l_adresse_au_sommet_et_la_valeur_en_dessous() {
    let mut pile = Pile::default();
    let mut memoire = [0; 256];
    for valeur in [9, 42, 7] {
        pile.empiler(valeur).unwrap();
    }

    storex(&mut pile, &mut memoire).unwrap();
    assert_eq!(pile.valeurs(), &[9]);
    assert_eq!(memoire[7], 42);
    assert_eq!(memoire[42], 0);
}

#[test]
fn loadx_remplace_le_sommet_meme_sur_une_pile_pleine() {
    let mut pile = Pile::default();
    let mut memoire = [0; 256];
    memoire[255] = i64::MIN;
    for valeur in 0..63 {
        pile.empiler(valeur).unwrap();
    }
    pile.empiler(255).unwrap();

    loadx(&mut pile, &memoire).unwrap();
    assert_eq!(pile.valeurs().len(), 64);
    assert_eq!(pile.depiler(), Ok(i64::MIN));
    assert_eq!(pile.sommet(), Ok(62));
}

#[test]
fn les_adresses_invalides_ne_modifient_ni_la_pile_ni_la_memoire() {
    for adresse in [i64::MIN, -1, 256, i64::MAX] {
        let mut pile = Pile::default();
        let mut memoire = [7; 256];
        pile.empiler(42).unwrap();
        pile.empiler(adresse).unwrap();

        assert_eq!(loadx(&mut pile, &memoire), Err(Faute::OutOfBounds));
        assert_eq!(pile.valeurs(), &[42, adresse]);
        assert_eq!(storex(&mut pile, &mut memoire), Err(Faute::OutOfBounds));
        assert_eq!(pile.valeurs(), &[42, adresse]);
        assert_eq!(memoire, [7; 256]);
    }
}

#[test]
fn les_acces_indirects_verifient_le_nombre_de_valeurs() {
    let mut pile = Pile::default();
    let mut memoire = [0; 256];

    assert_eq!(loadx(&mut pile, &memoire), Err(Faute::StackUnderflow));
    assert_eq!(storex(&mut pile, &mut memoire), Err(Faute::StackUnderflow));
    pile.empiler(7).unwrap();
    assert_eq!(storex(&mut pile, &mut memoire), Err(Faute::StackUnderflow));
    assert_eq!(pile.valeurs(), &[7]);
    assert_eq!(memoire, [0; 256]);
}

#[test]
fn la_memoire_persiste_quand_la_pile_est_videe() {
    let mut pile = Pile::default();
    let mut memoire = [0; 256];

    pile.empiler(42).unwrap();
    pile.empiler(7).unwrap();
    storex(&mut pile, &mut memoire).unwrap();
    load(&mut pile, &memoire, 7).unwrap();
    assert_eq!(pile.valeurs(), &[42]);

    pile.vider();
    pile.empiler(7).unwrap();
    loadx(&mut pile, &memoire).unwrap();
    assert_eq!(pile.valeurs(), &[42]);
    store(&mut pile, &mut memoire, 0).unwrap();
    assert_eq!(memoire[0], 42);
    assert_eq!(memoire[7], 42);
    assert!(pile.valeurs().is_empty());
}

#[test]
fn deux_agents_peuvent_utiliser_la_meme_adresse_sans_partager_de_valeur() {
    let mut pile = Pile::default();
    let mut memoire_a = [0; 256];
    let mut memoire_b = [0; 256];

    pile.empiler(i64::MAX).unwrap();
    store(&mut pile, &mut memoire_a, 0).unwrap();
    pile.empiler(-7).unwrap();
    pile.empiler(0).unwrap();
    storex(&mut pile, &mut memoire_b).unwrap();

    load(&mut pile, &memoire_a, 0).unwrap();
    assert_eq!(pile.depiler(), Ok(i64::MAX));
    load(&mut pile, &memoire_b, 0).unwrap();
    assert_eq!(pile.depiler(), Ok(-7));
}
