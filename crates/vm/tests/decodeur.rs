use contrats::Faute;
use vm::{decoder, Instruction};

#[test]
fn lit_une_seule_instruction_a_la_fois() {
    let code = [0x02, 0xFF, 0xFE, 0x00, 0xFF];

    assert_eq!(decoder(&code, 0), Ok(Instruction::PushI16(-2)));
    assert_eq!(decoder(&code, 3), Ok(Instruction::Halt));
    assert_eq!(decoder(&code, 4), Err(Faute::BadOpcode));
}

#[test]
fn distingue_un_indice_non_signe_et_un_deplacement_signe() {
    assert_eq!(
        decoder(&[0x01, 0x80, 0x00], 0),
        Ok(Instruction::Const(32768))
    );
    assert_eq!(
        decoder(&[0x40, 0x80, 0x00], 0),
        Ok(Instruction::Jmp(i16::MIN))
    );
}

#[test]
fn reconnait_jumpdest_meme_dans_un_operande() {
    let code = [0x02, 0x00, 0x43];

    assert_eq!(decoder(&code, 0), Ok(Instruction::PushI16(67)));
    assert_eq!(decoder(&code, 2), Ok(Instruction::JumpDest));
}

#[test]
fn refuse_une_adresse_hors_du_code() {
    assert_eq!(decoder(&[], 0), Err(Faute::PcOutOfRange));
    assert_eq!(decoder(&[0x00], 1), Err(Faute::PcOutOfRange));
    assert_eq!(decoder(&[0x00], usize::MAX), Err(Faute::PcOutOfRange));
}

#[test]
fn signale_un_operande_incomplet_a_la_fin_du_code() {
    assert_eq!(decoder(&[0x00, 0x02, 0xFF], 1), Err(Faute::Truncated));
    assert_eq!(decoder(&[0x00, 0x32], 1), Err(Faute::Truncated));
}

#[test]
fn parcourt_le_programme_addition_et_calcule_son_cout() {
    let code = [0x02, 0, 2, 0x02, 0, 3, 0x10, 0x33, 0, 0x00];
    let instructions = [
        Instruction::PushI16(2),
        Instruction::PushI16(3),
        Instruction::Add,
        Instruction::Store(0),
        Instruction::Halt,
    ];
    let mut pc = 0;
    let mut gaz = 0;

    for attendue in instructions {
        let instruction = decoder(&code, pc).unwrap();
        assert_eq!(instruction, attendue);
        pc += instruction.taille();
        gaz += instruction.cout_gaz();
    }

    assert_eq!(pc, code.len());
    assert_eq!(gaz, 8);
}
