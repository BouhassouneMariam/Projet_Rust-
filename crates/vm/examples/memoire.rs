use contrats::{Faute, Memoire};
use vm::memoire::{load, loadx, store, storex};
use vm::{decoder, Instruction, Pile};

fn montrer_tour(code: &[u8], memoire: &mut Memoire) -> Result<(), Faute> {
    let mut pile = Pile::default();
    let mut pc = 0;

    println!(
        "Début du tour avec une pile vide et mem[7] = {}",
        memoire[7]
    );

    loop {
        let instruction = decoder(code, pc)?;
        match instruction {
            Instruction::PushI16(n) => pile.empiler(i64::from(n))?,
            Instruction::Load(k) => load(&mut pile, memoire, k)?,
            Instruction::Store(k) => store(&mut pile, memoire, k)?,
            Instruction::LoadX => loadx(&mut pile, memoire)?,
            Instruction::StoreX => storex(&mut pile, memoire)?,
            Instruction::Halt => return Ok(()),
            autre => {
                eprintln!("Instruction hors de cet exemple de mémoire : {autre:?}");
                return Ok(());
            }
        }

        println!(
            "{instruction:?}   pile = {:?}   mem[7] = {}   mem[0] = {}",
            pile.valeurs(),
            memoire[7],
            memoire[0]
        );
        pc += instruction.taille();
    }
}

fn main() -> Result<(), Faute> {
    let mut memoire = [0; 256];
    let premier_tour = [0x02, 0, 42, 0x02, 0, 7, 0x31, 0x32, 7, 0x00];
    let second_tour = [0x02, 0, 7, 0x30, 0x33, 0, 0x00];

    montrer_tour(&premier_tour, &mut memoire)?;
    montrer_tour(&second_tour, &mut memoire)
}
