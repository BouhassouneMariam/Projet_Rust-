use contrats::Faute;
use vm::{decoder, memoire, operations, Instruction, Pile};

fn main() -> Result<(), Faute> {
    let code = [0x02, 0, 2, 0x02, 0, 3, 0x10, 0x33, 0, 0x00];
    let mut pile = Pile::default();
    let mut memoire = [0; 256];
    let mut pc = 0;
    let mut cout = 0;

    loop {
        let instruction = decoder(&code, pc)?;
        cout += instruction.cout_gaz();

        match instruction {
            Instruction::PushI16(n) => pile.empiler(i64::from(n))?,
            Instruction::Add => operations::add(&mut pile)?,
            Instruction::Store(k) => memoire::store(&mut pile, &mut memoire, k)?,
            Instruction::Halt => break,
            autre => {
                eprintln!("Instruction hors de cet exemple : {autre:?}");
                return Ok(());
            }
        }

        println!(
            "pc = {pc}   {instruction:?}   pile = {:?}   mem[0] = {}",
            pile.valeurs(),
            memoire[0]
        );
        pc += instruction.taille();
    }

    println!("Résultat en mémoire : {}", memoire[0]);
    println!("Coût total : {cout} unités de gaz");
    Ok(())
}
