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
fn apres_ready_les_charges_des_commandes_restent_intactes() {
    for (message, charge) in [
        (Message::Submit, &b"PBC1\xff"[..]),
        (Message::Exec, &b"{}"[..]),
    ] {
        let mut entree = encoder(Message::Open, br#"{"proto":1}"#);
        entree.extend(encoder(message, charge));
        let mut flux = entree.as_slice();
        let mut sortie = Vec::new();
        let mut connexion = Connexion::ouvrir(&mut flux, &mut sortie).unwrap().unwrap();
        let commande = connexion.prochaine_commande().unwrap().unwrap();
        assert_eq!(commande.message, message);
        assert_eq!(commande.charge, charge);
        assert!(connexion.prochaine_commande().unwrap().is_none());
        let mut reponses = sortie.as_slice();
        reponse(&mut reponses, Message::Ready);
        assert!(reponses.is_empty());
    }
}

#[test]
fn un_second_open_ou_une_replique_spontanee_termine_la_connexion() {
    for message in [
        Message::Open,
        Message::Sensed,
        Message::Acted,
        Message::Drew,
        Message::Ready,
    ] {
        let mut entree = encoder(Message::Open, br#"{"proto":1}"#);
        entree.extend(encoder(message, br#"{"proto":1}"#));
        let suivante = encoder(Message::Submit, b"PBC1");
        entree.extend_from_slice(&suivante);
        let mut flux = entree.as_slice();
        let mut sortie = Vec::new();
        let mut connexion = Connexion::ouvrir(&mut flux, &mut sortie).unwrap().unwrap();
        assert!(connexion.prochaine_commande().unwrap().is_none());
        assert!(connexion.prochaine_commande().unwrap().is_none());
        assert_eq!(flux, suivante);
        let mut reponses = sortie.as_slice();
        reponse(&mut reponses, Message::Ready);
        assert_eq!(
            reponse(&mut reponses, Message::Error)["code"],
            "unexpected_message"
        );
        assert!(reponses.is_empty());
    }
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
