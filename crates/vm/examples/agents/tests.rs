use super::*;
use aide_tests::HALT_PBC;
use contrats::Bilan;

fn simuler(nom: &str, quantite: i64) -> (Bilan, EnvironnementSimule) {
    let (_, code) = programmes::agents()
        .into_iter()
        .find(|(n, _)| *n == nom)
        .unwrap();
    let programme = lire_agent(nom, &code).unwrap();
    let mut env = EnvironnementSimule {
        lecture: Lecture::Valeur(quantite),
        tirage: 0,
        action_acceptee: true,
        appels: vec![],
    };
    let bilan = Vm
        .executer(&programme, [0; 256], Budget::new(1000).unwrap(), &mut env)
        .unwrap();
    assert_eq!(bilan.fault, None);
    (bilan, env)
}

#[test]
fn idler_termine_sans_action_ni_gaz() {
    assert_eq!(fs::read(dossier().join("idler.pbc")).unwrap(), HALT_PBC);
    let (bilan, env) = simuler("idler", 0);
    assert_eq!(bilan.gas_used, 0);
    assert_eq!(bilan.act, None);
    assert!(env.appels.is_empty());
    assert!(bilan.trace.is_empty());
    assert_eq!(bilan.mem, [0; 256]);
}
