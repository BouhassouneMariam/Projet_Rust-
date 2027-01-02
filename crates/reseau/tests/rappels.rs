mod commun;
use aide_tests::{programme_halt, MoteurSimule};
use commun::{encoder, reponse};
use contrats::{Action, Bilan, Budget, Environnement, Faute, Moteur};
use reseau::{
    rappels::{Interruption, Rappels},
    trame::Message,
};
use serde_json::json;

fn jouer(mut entree: &[u8], sortie: &mut Vec<u8>) -> Result<Bilan, Interruption> {
    MoteurSimule::Rappels.executer(
        &programme_halt(),
        [0; 256],
        Budget::new(1000).unwrap(),
        &mut Rappels::nouveaux(&mut entree, sortie),
    )
}

#[test]
fn ordre_des_questions_et_refus_action() {
    let mut entree = encoder(Message::Sensed, br#"{"value":-9223372036854775808}"#);
    entree.extend(encoder(Message::Drew, br#"{"value":9223372036854775807}"#));
    entree.extend(encoder(Message::Acted, br#"{"ok":false}"#));
    let mut sortie = Vec::new();
    let bilan = jouer(&entree, &mut sortie).unwrap();
    assert_eq!(bilan.trace, [i64::MIN, i64::MAX]);
    assert!(!bilan.act.unwrap().ok);
    let mut flux = sortie.as_slice();
    assert_eq!(reponse(&mut flux, Message::Sense), json!({"k":4}));
    assert_eq!(reponse(&mut flux, Message::Rand), json!({}));
    assert_eq!(
        reponse(&mut flux, Message::Act),
        json!({"kind":"MOVE","arg":1})
    );
    assert!(flux.is_empty());
}

#[test]
fn une_faute_de_capteur_arrete_les_rappels() {
    let mut sortie = Vec::new();
    let bilan = jouer(
        &encoder(Message::Sensed, br#"{"fault":"BadSensor"}"#),
        &mut sortie,
    )
    .unwrap();
    assert_eq!(bilan.fault, Some(Faute::BadSensor));
    let mut flux = sortie.as_slice();
    reponse(&mut flux, Message::Sense);
    assert!(flux.is_empty());
}

#[test]
fn une_mauvaise_replique_ne_produit_pas_de_bilan() {
    for charge in [
        "{}",
        r#"{"value":1,"fault":"BadSensor"}"#,
        r#"{"fault":"BadHeader"}"#,
        r#"{"fault":"Inconnue"}"#,
        r#"{"value":1.5}"#,
    ] {
        assert!(matches!(
            jouer(
                &encoder(Message::Sensed, charge.as_bytes()),
                &mut Vec::new()
            ),
            Err(Interruption::Invalide)
        ));
    }
    assert!(matches!(
        jouer(&encoder(Message::Drew, b"{"), &mut Vec::new()),
        Err(Interruption::Inattendu)
    ));
}

#[test]
fn une_coupure_a_chaque_etape_interrompt_le_moteur() {
    let mut entree = Vec::new();
    for (message, charge) in [
        (Message::Sensed, r#"{"value":0}"#),
        (Message::Drew, r#"{"value":42}"#),
        (Message::Acted, r#"{"ok":true}"#),
    ] {
        assert!(matches!(
            jouer(&entree, &mut Vec::new()),
            Err(Interruption::Coupure)
        ));
        entree.extend(encoder(message, charge.as_bytes()));
        assert!(matches!(
            jouer(&entree[..entree.len() - 1], &mut Vec::new()),
            Err(Interruption::Coupure)
        ));
    }
}

#[test]
fn types_des_reponses_et_noms_des_actions() {
    for (action, nom) in [
        (Action::Move, "MOVE"),
        (Action::Eat, "EAT"),
        (Action::Drop, "DROP"),
        (Action::Take, "TAKE"),
    ] {
        let mut sortie = Vec::new();
        let rep = encoder(Message::Acted, br#"{"ok":true}"#);
        assert!(Rappels::nouveaux(&mut rep.as_slice(), &mut sortie)
            .act(action, -2)
            .unwrap());
        assert_eq!(
            reponse(&mut sortie.as_slice(), Message::Act),
            json!({"kind":nom,"arg":-2})
        );
    }
    let rep = encoder(Message::Acted, br#"{"ok":1}"#);
    assert!(matches!(
        Rappels::nouveaux(&mut rep.as_slice(), &mut Vec::new()).act(Action::Move, 1),
        Err(Interruption::Invalide)
    ));
    let rep = encoder(Message::Drew, br#"{"value":false}"#);
    assert!(matches!(
        Rappels::nouveaux(&mut rep.as_slice(), &mut Vec::new()).rand(),
        Err(Interruption::Invalide)
    ));
}
