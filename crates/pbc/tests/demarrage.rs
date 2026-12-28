use aide_tests::{ChargeurSimule, HALT_PBC};
use contrats::{BadHeader, Chargeur};

#[test]
fn le_chargeur_simule_reconnait_le_fichier_halt() {
    let programme = ChargeurSimule.charger(HALT_PBC).unwrap();

    assert!(programme.constantes.is_empty());
    assert_eq!(programme.code, [0x00]);
}

#[test]
fn le_chargeur_simule_refuse_le_fichier_tronque() {
    let tronque = &HALT_PBC[..HALT_PBC.len() - 1];

    assert_eq!(ChargeurSimule.charger(tronque), Err(BadHeader));
}
