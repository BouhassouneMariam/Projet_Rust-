use contrats::Faute;
use vm::{decoder, Instruction, Pile};

fn main() -> Result<(), Faute> {
    let constantes = [42, 7];
    let code = [
        0x02, 0xFF, 0xFE, 0x01, 0x00, 0x01, 0x06, 0x07, 0x03, 0x05, 0x02, 0x00, 0x00, 0x08, 0x04,
        0x00,
    ];
    let mut pile = Pile::default();
    let mut pc = 0;

    loop {
        let instruction = decoder(&code, pc)?;
        match instruction {
            Instruction::PushI16(n) => pile.empiler(i64::from(n))?,
            Instruction::Const(k) => pile.empiler_constante(&constantes, k)?,
            Instruction::ConstX => pile.remplacer_indice_par_constante(&constantes)?,
            Instruction::Drop => {
                pile.depiler()?;
            }
            Instruction::Dup => pile.dupliquer()?,
            Instruction::Swap => pile.echanger()?,
            Instruction::Over => pile.copier_avant_dernier()?,
            Instruction::Rot => pile.tourner()?,
            Instruction::Halt => break,
            autre => {
                eprintln!("Instruction hors de cet exemple de pile : {autre:?}");
                break;
            }
        }
        println!("pc = {pc:2}   {instruction:?}   -> {:?}", pile.valeurs());
        pc += instruction.taille();
    }
    Ok(())
}
