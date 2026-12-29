use contrats::Faute;
use vm::decoder;

fn main() -> Result<(), Faute> {
    let code = [0x02, 0x00, 0x02, 0x02, 0x00, 0x03, 0x10, 0x33, 0x00, 0x00];
    let mut pc = 0;
    let mut total = 0;

    while pc < code.len() {
        let instruction = decoder(&code, pc)?;
        let taille = instruction.taille();
        let cout = instruction.cout_gaz();

        println!("pc = {pc}   {instruction:?}   taille = {taille}   gaz = {cout}");

        pc += taille;
        total += cout;
    }

    println!("Coût des instructions lues : {total}");
    Ok(())
}
