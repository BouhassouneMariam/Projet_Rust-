mod commun;
use aide_tests::{programme_halt, ChargeurSimule, HALT_PBC};
use commun::{encoder, reponse};
use reseau::connexion::Connexion;
use reseau::trame::Message;
use serde_json::json;

fn ouverture() -> Vec<u8> {
    encoder(Message::Open, br#"{"proto":1}"#)
}

#[test]
fn session_identifie_le_fichier_entier_et_la_taille_du_code_seul() {
    let mut entree = ouverture();
    entree.extend(encoder(Message::Submit, HALT_PBC));
    let mut flux = entree.as_slice();
    let mut sortie = Vec::new();
    let mut connexion = Connexion::ouvrir(&mut flux, &mut sortie).unwrap().unwrap();
    assert!(connexion
        .prochaine_execution(&ChargeurSimule)
        .unwrap()
        .is_none());
    assert_eq!(connexion.programme("1"), Some(&programme_halt()));
    assert_eq!(connexion.programme("01"), None);
    let mut reponses = sortie.as_slice();
    reponse(&mut reponses, Message::Ready);
    assert_eq!(
        reponse(&mut reponses, Message::Session),
        json!({
            "session": "1",
            "pbc_sha256": "7bb7dce4647d701949abde7d472ad77c4928ce9cad93512545289307a73172a7",
            "code_len": 1
        })
    );
    assert!(reponses.is_empty());
}

#[test]
fn un_programme_invalide_ferme_la_connexion_sans_lire_la_suite() {
    let mut entree = ouverture();
    entree.extend(encoder(Message::Submit, b"PBC1"));
    let suivant = encoder(Message::Submit, HALT_PBC);
    entree.extend_from_slice(&suivant);
    let mut flux = entree.as_slice();
    let mut sortie = Vec::new();
    let mut connexion = Connexion::ouvrir(&mut flux, &mut sortie).unwrap().unwrap();
    assert!(connexion
        .prochaine_execution(&ChargeurSimule)
        .unwrap()
        .is_none());
    assert_eq!(connexion.programme("1"), None);
    assert_eq!(flux, suivant);
    let mut reponses = sortie.as_slice();
    reponse(&mut reponses, Message::Ready);
    assert_eq!(
        reponse(&mut reponses, Message::Error)["code"],
        "bad_program"
    );
    assert!(reponses.is_empty());
}
