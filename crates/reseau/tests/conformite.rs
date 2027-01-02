mod commun;
use aide_tests::{ChargeurSimule, MoteurSimule, HALT_PBC};
use commun::{encoder, reponse};
use reseau::{
    connexion::Connexion,
    trame::{self, Message},
};
use serde_json::json;

fn rejouer(mut entree: &[u8], mut moteur: MoteurSimule) -> Vec<u8> {
    let mut sortie = vec![];
    if let Some(mut c) = Connexion::ouvrir(&mut entree, &mut sortie).unwrap() {
        c.servir(&ChargeurSimule, &mut moteur).unwrap();
    }
    sortie
}

fn exec(session: &str) -> Vec<u8> {
    let demande = json!({"session":session,"mem":vec![0;256],"budget":1000});
    encoder(Message::Exec, demande.to_string().as_bytes())
}

#[test]
fn chaque_prefixe_du_dialogue_garde_uniquement_les_reponses_completes() {
    let mut entree = vec![];
    let mut attendus = Vec::new();
    for (requete, reponse) in [
        (encoder(Message::Open, br#"{"proto":1}"#), Message::Ready),
        (encoder(Message::Submit, HALT_PBC), Message::Session),
        (exec("1"), Message::Sense),
        (encoder(Message::Sensed, br#"{"value":12}"#), Message::Rand),
        (encoder(Message::Drew, br#"{"value":7}"#), Message::Act),
        (encoder(Message::Acted, br#"{"ok":false}"#), Message::Result),
    ] {
        let debut = entree.len();
        entree.extend(requete);
        for fin in debut..entree.len() {
            let sortie = rejouer(&entree[..fin], MoteurSimule::Rappels);
            assert_eq!(sortie, attendus, "coupure à {fin}");
        }
        let sortie = rejouer(&entree, MoteurSimule::Rappels);
        assert!(sortie.starts_with(&attendus));
        let mut ajout = &sortie[attendus.len()..];
        commun::reponse(&mut ajout, reponse);
        assert!(ajout.is_empty());
        attendus = sortie;
    }
}

#[test]
fn deux_refus_recuperables_ne_suppriment_aucun_programme() {
    let mut entree = encoder(Message::Open, br#"{"proto":1}"#);
    for _ in 0..17 {
        entree.extend(encoder(Message::Submit, HALT_PBC));
    }
    entree.extend(exec(&"a_-Z".repeat(16)));
    entree.extend(exec("16"));
    entree.extend(exec("1"));
    let sortie = rejouer(&entree, MoteurSimule::Inactif);
    let mut rep = sortie.as_slice();
    reponse(&mut rep, Message::Ready);
    for _ in 0..16 {
        reponse(&mut rep, Message::Session);
    }
    for code in ["too_many_sessions", "no_such_session"] {
        assert_eq!(reponse(&mut rep, Message::Error)["code"], code);
    }
    for _ in 0..2 {
        assert!(reponse(&mut rep, Message::Result)["fault"].is_null());
    }
    assert!(rep.is_empty());
}

#[test]
fn tous_les_octets_de_type_en_debut_de_connexion() {
    for octet in 0..=u8::MAX {
        let sortie = rejouer(&[octet, 0, 0, 0, 2, b'{', b'}'], MoteurSimule::Inactif);
        let mut rep = sortie.as_slice();
        let code = if (0x12..=0x1d).contains(&octet) {
            "unexpected_message"
        } else {
            "bad_frame"
        };
        assert_eq!(reponse(&mut rep, Message::Error)["code"], code);
        assert!(trame::lire(&mut rep).unwrap().is_none());
    }
}

#[test]
fn des_charges_binaires_arbitraires_ne_font_pas_paniquer_le_serveur() {
    let mut etat = 42u32;
    for longueur in 0..256 {
        let octets: Vec<_> = (0..longueur)
            .map(|_| {
                etat = etat.wrapping_mul(1664525).wrapping_add(1013904223);
                (etat >> 24) as u8
            })
            .collect();
        let mut entree = encoder(Message::Open, br#"{"proto":1}"#);
        entree.extend(encoder(Message::Exec, &octets));
        let sortie = rejouer(&entree, MoteurSimule::Inactif);
        let mut rep = sortie.as_slice();
        reponse(&mut rep, Message::Ready);
        assert_eq!(reponse(&mut rep, Message::Error)["code"], "bad_frame");
        assert!(rep.is_empty());
    }
}
