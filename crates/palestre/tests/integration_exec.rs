use aide_tests::{EnvironnementSimule, HALT_PBC};
use contrats::{BadHeader, Budget, Chargeur, Lecture, Moteur, Programme};
use reseau::{
    connexion::Connexion,
    trame::{self, Message},
};
use serde_json::{json, Value};
use vm::Vm;

// Programmes déjà connus du test. Aucun décodage de fichier ici.
struct Exemple(&'static [u8]);
impl Chargeur for Exemple {
    fn charger(&self, octets: &[u8]) -> Result<Programme, BadHeader> {
        if octets != self.0 {
            return Err(BadHeader);
        }
        Ok(Programme {
            constantes: vec![],
            code: self.0[12..].to_vec(),
        })
    }
}

fn comparer(
    fichier: &'static [u8],
    budget: u16,
    dialogue: &[(Message, Value, Message, Value)],
) -> Value {
    let chargeur = Exemple(fichier);
    let mut local = EnvironnementSimule {
        lecture: Lecture::Valeur(3),
        action_acceptee: false,
        tirage: 42,
        appels: vec![],
    };
    let bilan = Vm
        .executer(
            &chargeur.charger(fichier).unwrap(),
            [0; 256],
            Budget::new(budget).unwrap(),
            &mut local,
        )
        .unwrap();
    let mut entree = Vec::new();
    trame::ecrire(&mut entree, Message::Open, br#"{"proto":1}"#).unwrap();
    trame::ecrire(&mut entree, Message::Submit, fichier).unwrap();
    let exec = json!({"session":"1","mem":vec![0;256],"budget":budget});
    trame::ecrire(&mut entree, Message::Exec, exec.to_string().as_bytes()).unwrap();
    for (_, _, message, rep) in dialogue {
        trame::ecrire(&mut entree, *message, rep.to_string().as_bytes()).unwrap();
    }
    let mut sortie = Vec::new();
    Connexion::ouvrir(&mut entree.as_slice(), &mut sortie)
        .unwrap()
        .unwrap()
        .servir(&chargeur, &mut Vm)
        .unwrap();
    let mut flux = sortie.as_slice();
    let mut attendre = |message| {
        let t = trame::lire(&mut flux).unwrap().unwrap();
        assert_eq!(t.message, message);
        serde_json::from_slice::<Value>(&t.charge).unwrap()
    };
    attendre(Message::Ready);
    attendre(Message::Session);
    for (message, valeur, _, _) in dialogue {
        assert_eq!(attendre(*message), *valeur);
    }
    let distant = attendre(Message::Result);
    assert!(flux.is_empty());
    assert_eq!(distant["gas_used"], bilan.gas_used);
    assert_eq!(distant["trace"], json!(bilan.trace));
    assert_eq!(distant["mem"], json!(bilan.mem.as_slice()));
    assert_eq!(
        distant["fault"],
        json!(bilan.fault.map(|f| format!("{f:?}")))
    );
    distant
}

#[test]
fn halt_et_addition_avec_deux_budgets() {
    let halt = comparer(HALT_PBC, 1000, &[]);
    assert!(halt["fault"].is_null());
    let addition = b"PBC1\x01\0\0\0\0\0\0\x0a\x02\0\x02\x02\0\x03\x10\x33\0\0";
    let ok = comparer(addition, 8, &[]);
    assert_eq!(ok["mem"][0], 5);
    assert_eq!(ok["gas_used"], 8);
    assert!(ok["fault"].is_null());
    let faute = comparer(addition, 7, &[]);
    assert_eq!(faute["fault"], "OutOfGas");
    // Après les deux PUSH et ADD, les trois unités restantes ne paient pas STORE.
    assert_eq!(faute["mem"][0], 0);
    let apres_stockage = b"PBC1\x01\0\0\0\0\0\0\x06\x02\0\x05\x33\0\xff";
    let bilan = comparer(apres_stockage, 8, &[]);
    assert_eq!(bilan["fault"], "BadOpcode");
    assert_eq!(bilan["mem"][0], 5);
}

#[test]
fn les_effets_visibles_restent_dans_le_bilan_apres_une_faute() {
    // SENSE 4, TRACE, RAND, TRACE, PUSHI16 1, ACT MOVE, opcode invalide.
    let agent = b"PBC1\x01\0\0\0\0\0\0\x0b\x60\x04\xf0\x70\xf0\x02\0\x01\x61\0\xff";
    let bilan = comparer(
        agent,
        1000,
        &[
            (
                Message::Sense,
                json!({"k":4}),
                Message::Sensed,
                json!({"value":3}),
            ),
            (Message::Rand, json!({}), Message::Drew, json!({"value":42})),
            (
                Message::Act,
                json!({"kind":"MOVE","arg":1}),
                Message::Acted,
                json!({"ok":false}),
            ),
        ],
    );
    assert_eq!(bilan["fault"], "BadOpcode");
    assert_eq!(bilan["trace"], json!([3, 42]));
    assert_eq!(bilan["act"], json!({"kind":"MOVE","arg":1,"ok":false}));
}
