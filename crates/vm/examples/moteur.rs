use aide_tests::EnvironnementSimule;
use contrats::{Budget, Lecture, Moteur, Programme};
use vm::Vm;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addition = Programme {
        constantes: vec![],
        code: vec![0x02, 0, 2, 0x02, 0, 3, 0x10, 0x33, 0, 0x00],
    };
    let mut vm = Vm;
    let mut environnement = EnvironnementSimule {
        lecture: Lecture::Valeur(3),
        tirage: 42,
        action_acceptee: true,
        appels: Vec::new(),
    };

    for montant in [8_u16, 7] {
        let budget = Budget::try_from(montant)?;
        let bilan = vm.executer(&addition, [0; 256], budget, &mut environnement)?;
        println!(
            "Budget {budget} | gaz utilisé {} | mem[0] = {} | faute {:?}",
            bilan.gas_used, bilan.mem[0], bilan.fault
        );
    }

    let agent = Programme {
        constantes: vec![],
        code: vec![
            0x60, 4, 0x04, 0xf0, 0x41, 0, 6, 0x02, 0, 0, 0x61, 1, 0xf0, 0x43, 0x00,
        ],
    };
    let budget = Budget::try_from(1000_u16)?;
    for quantite in [3, 0] {
        environnement.appels.clear();
        environnement.lecture = Lecture::Valeur(quantite);
        let bilan = vm.executer(&agent, [0; 256], budget, &mut environnement)?;
        println!("Ressources {quantite} | appels {:?}", environnement.appels);
        println!(
            "Trace {:?} | gaz utilisé {} | faute {:?}",
            bilan.trace, bilan.gas_used, bilan.fault
        );
    }
    Ok(())
}
