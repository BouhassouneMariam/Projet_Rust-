use reseau::connexion::Connexion;
use reseau::trame::{self, Message};
use serde_json::{json, Value};

fn encoder(message: Message, charge: &[u8]) -> Vec<u8> {
    let mut octets = Vec::new();
    trame::ecrire(&mut octets, message, charge).unwrap();
    octets
}

fn reponse(flux: &mut &[u8], message: Message) -> Value {
    let trame = trame::lire(flux).unwrap().unwrap();
    assert_eq!(trame.message, message);
    serde_json::from_slice(&trame.charge).unwrap()
}

#[test]
fn ready_annonce_les_regles_avec_ou_sans_nom() {
    for contenu in [
        r#"{"proto":1}"#,
        r#"{"client":"test","proto":1,"spec_version":"0.1.0"}"#,
    ] {
        let entree = encoder(Message::Open, contenu.as_bytes());
        let mut sortie = Vec::new();
        assert!(Connexion::ouvrir(&mut entree.as_slice(), &mut sortie)
            .unwrap()
            .is_some());
        let mut flux = sortie.as_slice();
        assert_eq!(
            reponse(&mut flux, Message::Ready),
            json!({
                "proto":1, "spec":"PBC1", "spec_version":"1.9.0", "sessions_max":16
            })
        );
        assert!(flux.is_empty());
    }
}

fn verifier_refus(entree: &[u8], code: &str) {
    let mut sortie = Vec::new();
    assert!(Connexion::ouvrir(&mut &entree[..], &mut sortie)
        .unwrap()
        .is_none());
    let mut flux = sortie.as_slice();
    let erreur = reponse(&mut flux, Message::Error);
    assert_eq!(erreur["code"], code);
    assert!(!erreur["message"].as_str().unwrap().is_empty());
    assert!(flux.is_empty());
}

#[test]
fn le_protocole_incompatible_est_distingue_du_json_invalide() {
    verifier_refus(&encoder(Message::Open, br#"{"proto":2}"#), "bad_proto");
    for invalide in [
        "{",
        "[]",
        "{}",
        r#"{"proto":"1"}"#,
        r#"{"proto":1,"client":3}"#,
    ] {
        verifier_refus(&encoder(Message::Open, invalide.as_bytes()), "bad_frame");
    }
}

#[test]
fn une_commande_avant_open_est_interdite() {
    verifier_refus(&encoder(Message::Submit, b"PBC1"), "unexpected_message");
}

#[test]
fn un_type_inconnu_ou_une_taille_excessive_declenche_bad_frame() {
    verifier_refus(&[0x10], "bad_frame");
    verifier_refus(&[0x11, 0xff, 0xff, 0xff, 0xff], "bad_frame");
}

#[test]
fn une_coupure_ne_produit_pas_de_reponse() {
    let entree = encoder(Message::Open, br#"{"proto":1}"#);
    for fin in 0..entree.len() {
        let mut sortie = Vec::new();
        assert!(Connexion::ouvrir(&mut &entree[..fin], &mut sortie)
            .unwrap()
            .is_none());
        assert!(sortie.is_empty());
    }
}
