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
fn la_saturation_laisse_passer_exec_et_conserve_les_programmes() {
    let mut entree = ouverture();
    for _ in 0..17 {
        entree.extend(encoder(Message::Submit, HALT_PBC));
    }
    let demande = json!({"session":"1", "mem":vec![0; 256], "budget":1000}).to_string();
    entree.extend(encoder(Message::Exec, demande.as_bytes()));
    let mut flux = entree.as_slice();
    let mut sortie = Vec::new();
    let mut connexion = Connexion::ouvrir(&mut flux, &mut sortie).unwrap().unwrap();
    let charge = connexion
        .prochaine_execution(&ChargeurSimule)
        .unwrap()
        .unwrap();
    assert_eq!(charge, demande.as_bytes());
    assert_eq!(connexion.programme("1"), Some(&programme_halt()));
    assert_eq!(connexion.programme("16"), Some(&programme_halt()));
    assert_eq!(connexion.programme("17"), None);
    let mut reponses = sortie.as_slice();
    assert_eq!(reponse(&mut reponses, Message::Ready)["sessions_max"], 16);
    for numero in 1..=16 {
        let session = reponse(&mut reponses, Message::Session);
        assert_eq!(session["session"], numero.to_string());
    }
    assert_eq!(
        reponse(&mut reponses, Message::Error)["code"],
        "too_many_sessions"
    );
    assert!(reponses.is_empty());
}

#[test]
fn les_programmes_ne_sont_pas_partages_entre_connexions() {
    let mut entree = ouverture();
    entree.extend(encoder(Message::Submit, HALT_PBC));
    entree.extend(encoder(Message::Exec, b"{}"));
    let mut flux = entree.as_slice();
    let mut sortie = Vec::new();
    let mut premiere = Connexion::ouvrir(&mut flux, &mut sortie).unwrap().unwrap();
    premiere.prochaine_execution(&ChargeurSimule).unwrap();
    let autre = ouverture();
    let mut seconde_entree = autre.as_slice();
    let mut seconde_sortie = Vec::new();
    let seconde = Connexion::ouvrir(&mut seconde_entree, &mut seconde_sortie)
        .unwrap()
        .unwrap();
    assert_eq!(seconde.programme("1"), None);
    assert_eq!(premiere.programme("1"), Some(&programme_halt()));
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
