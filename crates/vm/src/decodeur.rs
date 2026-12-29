use crate::Instruction;
use contrats::Faute;

fn lire_octet(operandes: &[u8]) -> Result<u8, Faute> {
    operandes.first().copied().ok_or(Faute::Truncated)
}

fn lire_paire(operandes: &[u8]) -> Result<[u8; 2], Faute> {
    match operandes {
        [haut, bas, ..] => Ok([*haut, *bas]),
        _ => Err(Faute::Truncated),
    }
}

fn lire_i16(operandes: &[u8]) -> Result<i16, Faute> {
    Ok(i16::from_be_bytes(lire_paire(operandes)?))
}

pub fn decoder(code: &[u8], pc: usize) -> Result<Instruction, Faute> {
    let (&opcode, operandes) = code
        .get(pc..)
        .and_then(|suite| suite.split_first())
        .ok_or(Faute::PcOutOfRange)?;

    let instruction = match opcode {
        0x00 => Instruction::Halt,
        0x01 => Instruction::Const(u16::from_be_bytes(lire_paire(operandes)?)),
        0x02 => Instruction::PushI16(lire_i16(operandes)?),
        0x03 => Instruction::Drop,
        0x04 => Instruction::Dup,
        0x05 => Instruction::Swap,
        0x06 => Instruction::Over,
        0x07 => Instruction::Rot,
        0x08 => Instruction::ConstX,

        0x10 => Instruction::Add,
        0x11 => Instruction::Sub,
        0x12 => Instruction::Mul,
        0x13 => Instruction::Div,
        0x14 => Instruction::Mod,
        0x15 => Instruction::Neg,

        0x20 => Instruction::Eq,
        0x21 => Instruction::Lt,
        0x22 => Instruction::Gt,
        0x23 => Instruction::Not,
        0x24 => Instruction::And,
        0x25 => Instruction::Or,
        0x26 => Instruction::Xor,
        0x27 => Instruction::Shl,
        0x28 => Instruction::Shr,
        0x29 => Instruction::BNot,
        0x2D => Instruction::Sar,

        0x30 => Instruction::LoadX,
        0x31 => Instruction::StoreX,
        0x32 => Instruction::Load(lire_octet(operandes)?),
        0x33 => Instruction::Store(lire_octet(operandes)?),

        0x40 => Instruction::Jmp(lire_i16(operandes)?),
        0x41 => Instruction::Jz(lire_i16(operandes)?),
        0x42 => Instruction::Jnz(lire_i16(operandes)?),
        0x43 => Instruction::JumpDest,
        0x44 => Instruction::JmpX,
        0x50 => Instruction::Call(lire_i16(operandes)?),
        0x51 => Instruction::Return,
        0x52 => Instruction::CallX,

        0x60 => Instruction::Sense(lire_octet(operandes)?),
        0x61 => Instruction::Act(lire_octet(operandes)?),
        0x70 => Instruction::Rand,
        0x71 => Instruction::Gas,
        0xF0 => Instruction::Trace,
        _ => return Err(Faute::BadOpcode),
    };

    Ok(instruction)
}
