use contrats::Faute;
use vm::operations::*;
use vm::Pile;

type Operation = fn(&mut Pile) -> Result<(), Faute>;

fn verifier(operation: Operation, avant: &[i64], apres: &[i64]) {
    let mut pile = Pile::default();
    for &valeur in avant {
        pile.empiler(valeur).unwrap();
    }
    operation(&mut pile).unwrap();
    assert_eq!(pile.valeurs(), apres, "pile initiale {avant:?}");
}

#[test]
fn respecte_l_ordre_des_operandes_et_preserve_le_fond_de_pile() {
    verifier(add, &[9, 2, 3], &[9, 5]);
    verifier(sub, &[9, 8, 3], &[9, 5]);
    verifier(mul, &[9, 4, -3], &[9, -12]);
    verifier(neg, &[9, -7], &[9, 7]);
}

#[test]
fn les_depassements_restent_sur_64_bits() {
    verifier(add, &[i64::MAX, 1], &[i64::MIN]);
    verifier(sub, &[i64::MIN, 1], &[i64::MAX]);
    verifier(mul, &[i64::MAX, 2], &[-2]);
    verifier(neg, &[i64::MIN], &[i64::MIN]);
    verifier(div, &[i64::MIN, -1], &[i64::MIN]);
    verifier(modulo, &[i64::MIN, -1], &[0]);
}

#[test]
fn la_division_tronque_vers_zero_et_le_reste_garde_le_signe_du_dividende() {
    verifier(div, &[-7, 2], &[-3]);
    verifier(div, &[7, -2], &[-3]);
    verifier(modulo, &[-7, 2], &[-1]);
    verifier(modulo, &[7, -2], &[1]);
}

#[test]
fn division_et_modulo_par_zero_laissent_la_pile_intacte() {
    for operation in [div, modulo] {
        let mut pile = Pile::default();
        pile.empiler(0).unwrap();
        assert_eq!(operation(&mut pile), Err(Faute::StackUnderflow));
        pile.empiler(0).unwrap();
        assert_eq!(operation(&mut pile), Err(Faute::DivByZero));
        assert_eq!(pile.valeurs(), &[0, 0]);
    }
}

#[test]
fn les_comparaisons_signees_renvoient_zero_ou_un() {
    verifier(eq, &[-7, -7], &[1]);
    verifier(eq, &[7, -7], &[0]);
    verifier(lt, &[i64::MIN, i64::MAX], &[1]);
    verifier(lt, &[0, 0], &[0]);
    verifier(gt, &[0, -1], &[1]);
    verifier(gt, &[2, 2], &[0]);
    verifier(gt, &[-1, 0], &[0]);
}

#[test]
fn not_vaut_un_uniquement_pour_zero() {
    verifier(not, &[0], &[1]);
    verifier(not, &[5], &[0]);
    verifier(not, &[-1], &[0]);
}

#[test]
fn combine_les_bits_des_deux_operandes() {
    verifier(and, &[0b1100, 0b1010], &[0b1000]);
    verifier(or, &[0b1100, 0b1010], &[0b1110]);
    verifier(xor, &[0b1100, 0b1010], &[0b0110]);
    verifier(and, &[-1, i64::MIN], &[i64::MIN]);
    verifier(or, &[i64::MIN, i64::MAX], &[-1]);
    verifier(xor, &[-1, i64::MAX], &[i64::MIN]);
}

#[test]
fn bnot_inverse_les_64_bits() {
    verifier(bnot, &[0], &[-1]);
    verifier(bnot, &[5], &[-6]);
    verifier(bnot, &[i64::MIN], &[i64::MAX]);
}

#[test]
fn distingue_decalage_logique_et_arithmetique() {
    verifier(shl, &[3, 2], &[12]);
    verifier(shr, &[-1, 1], &[i64::MAX]);
    verifier(sar, &[-1, 1], &[-1]);
    verifier(sar, &[-7, 1], &[-4]);
    verifier(shr, &[7, 1], &[3]);
    verifier(sar, &[7, 1], &[3]);
}

#[test]
fn accepte_les_decalages_de_zero_et_63_bits() {
    for operation in [shl, shr, sar] {
        verifier(operation, &[-7, 0], &[-7]);
    }
    verifier(shl, &[1, 63], &[i64::MIN]);
    verifier(shr, &[i64::MIN, 63], &[1]);
    verifier(sar, &[i64::MIN, 63], &[-1]);
}

#[test]
fn les_decalages_hors_limites_ne_provoquent_pas_de_faute() {
    for n in [i64::MIN, -1, 64, 65, 1 << 32, i64::MAX] {
        verifier(shl, &[1, n], &[0]);
        verifier(shr, &[-1, n], &[0]);
        verifier(sar, &[-7, n], &[-1]);
        verifier(sar, &[7, n], &[0]);
    }
}

#[test]
fn chaque_operation_verifie_le_nombre_de_valeurs() {
    let mut pile = Pile::default();
    for operation in [neg, not, bnot] {
        assert_eq!(operation(&mut pile), Err(Faute::StackUnderflow));
    }

    pile.empiler(42).unwrap();
    for operation in [
        add, sub, mul, div, modulo, eq, lt, gt, and, or, xor, shl, shr, sar,
    ] {
        assert_eq!(operation(&mut pile), Err(Faute::StackUnderflow));
        assert_eq!(pile.valeurs(), &[42]);
    }
}
