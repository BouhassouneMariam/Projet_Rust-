mod commun;
use aide_tests::{ChargeurSimule, MoteurSimule, HALT_PBC};
use commun::{encoder, reponse};
use reseau::{connexion::Connexion, trame::Message};
use serde_json::{json, Value};

fn demande() -> Value {
    json!({"session":"1","mem":vec![0;256],"budget":1000})
}

fn servir(commandes: Vec<(Message, Value)>, mut moteur: MoteurSimule) -> Vec<u8> {
    let mut entree = encoder(Message::Open, br#"{"proto":1}"#);
    entree.extend(encoder(Message::Submit, HALT_PBC));
    for (message, valeur) in commandes {
        entree.extend(encoder(message, valeur.to_string().as_bytes()));
    }
    let mut sortie = Vec::new();
    Connexion::ouvrir(&mut entree.as_slice(), &mut sortie)
        .unwrap()
        .unwrap()
        .servir(&ChargeurSimule, &mut moteur)
        .unwrap();
    let mut flux = sortie.as_slice();
    reponse(&mut flux, Message::Ready);
    reponse(&mut flux, Message::Session);
    flux.to_vec()
}

#[test]
fn reprise_sur_session_absente_et_memoire_independante() {
    let mut inconnue = demande();
    inconnue["session"] = json!("01");
    let mut premiere = demande();
    premiere["mem"][0] = json!(7);
    premiere["budget"] = json!(65535);
    let mut seconde = demande();
    seconde["budget"] = json!(1);
    let sortie = servir(
        vec![
            (Message::Exec, inconnue),
            (Message::Exec, premiere),
            (Message::Exec, seconde),
        ],
        MoteurSimule::Inactif,
    );
    let mut flux = sortie.as_slice();
    assert_eq!(
        reponse(&mut flux, Message::Error)["code"],
        "no_such_session"
    );
    for valeur in [7, 0] {
        let mut mem = vec![0; 256];
        mem[0] = valeur;
        assert_eq!(
            reponse(&mut flux, Message::Result),
            json!({"mem":mem,"fault":null,"trace":[],"gas_used":0,"act":null})
        );
    }
    assert!(flux.is_empty());
}

#[test]
fn une_demande_invalide_ferme_la_session() {
    for (champ, valeur, code) in [
        ("session", json!(""), "bad_frame"),
        ("session", json!("a".repeat(65)), "bad_frame"),
        ("session", json!("x y"), "bad_frame"),
        ("session", json!(1), "bad_frame"),
        ("budget", json!(-1), "bad_budget"),
        ("budget", json!(0), "bad_budget"),
        ("budget", json!(65536), "bad_budget"),
        ("mem", json!(vec![0; 255]), "bad_memory"),
        ("mem", json!(vec![0; 257]), "bad_memory"),
        ("mem", json!(vec![false; 256]), "bad_frame"),
    ] {
        let mut d = demande();
        d[champ] = valeur;
        let sortie = servir(
            vec![(Message::Exec, d), (Message::Exec, demande())],
            MoteurSimule::Inactif,
        );
        let mut flux = sortie.as_slice();
        assert_eq!(reponse(&mut flux, Message::Error)["code"], code);
        assert!(flux.is_empty());
    }
}

#[test]
fn le_rejeu_reproduit_les_rappels_et_le_resultat_octet_par_octet() {
    let jouer = || {
        servir(
            vec![
                (Message::Exec, demande()),
                (Message::Sensed, json!({"value":-4})),
                (Message::Drew, json!({"value":19})),
                (Message::Acted, json!({"ok":false})),
            ],
            MoteurSimule::Rappels,
        )
    };
    let sortie = jouer();
    assert_eq!(sortie, jouer());
    let mut flux = sortie.as_slice();
    for message in [Message::Sense, Message::Rand, Message::Act] {
        reponse(&mut flux, message);
    }
    let bilan = reponse(&mut flux, Message::Result);
    assert_eq!(bilan["act"], json!({"kind":"MOVE","arg":1,"ok":false}));
    assert_eq!(bilan["trace"], json!([-4, 19]));
    assert!(flux.is_empty());
}

#[test]
fn une_faute_de_la_vm_produit_un_bilan_mais_pas_une_coupure() {
    for (suite, attendu) in [
        (None, None),
        (
            Some((Message::Sensed, json!({"fault":"BadSensor"}))),
            Some((Message::Result, "fault", "BadSensor")),
        ),
        (
            Some((Message::Sensed, json!({"fault":"BadHeader"}))),
            Some((Message::Error, "code", "bad_frame")),
        ),
        (
            Some((Message::Exec, demande())),
            Some((Message::Error, "code", "unexpected_message")),
        ),
    ] {
        let mut trames = vec![(Message::Exec, demande())];
        trames.extend(suite);
        let sortie = servir(trames, MoteurSimule::Rappels);
        let mut flux = sortie.as_slice();
        reponse(&mut flux, Message::Sense);
        if let Some((message, champ, valeur)) = attendu {
            assert_eq!(reponse(&mut flux, message)[champ], valeur);
        }
        assert!(flux.is_empty());
    }
}
