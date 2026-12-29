use contrats::Faute;
use vm::{decoder, Instruction, Instruction::*};

const CAS: [(u8, Instruction, usize, u16); 43] = [
    (0x00, Halt, 1, 0),
    (0x01, Const(65534), 3, 1),
    (0x02, PushI16(-2), 3, 1),
    (0x03, Drop, 1, 1),
    (0x04, Dup, 1, 1),
    (0x05, Swap, 1, 1),
    (0x06, Over, 1, 1),
    (0x07, Rot, 1, 1),
    (0x08, ConstX, 1, 2),
    (0x10, Add, 1, 2),
    (0x11, Sub, 1, 2),
    (0x12, Mul, 1, 2),
    (0x13, Div, 1, 7),
    (0x14, Mod, 1, 7),
    (0x15, Neg, 1, 2),
    (0x20, Eq, 1, 2),
    (0x21, Lt, 1, 2),
    (0x22, Gt, 1, 2),
    (0x23, Not, 1, 2),
    (0x24, And, 1, 2),
    (0x25, Or, 1, 2),
    (0x26, Xor, 1, 4),
    (0x27, Shl, 1, 3),
    (0x28, Shr, 1, 6),
    (0x29, BNot, 1, 2),
    (0x2D, Sar, 1, 6),
    (0x30, LoadX, 1, 4),
    (0x31, StoreX, 1, 5),
    (0x32, Load(255), 2, 3),
    (0x33, Store(255), 2, 4),
    (0x40, Jmp(-2), 3, 2),
    (0x41, Jz(-2), 3, 2),
    (0x42, Jnz(-2), 3, 2),
    (0x43, JumpDest, 1, 1),
    (0x44, JmpX, 1, 3),
    (0x50, Call(-2), 3, 6),
    (0x51, Return, 1, 4),
    (0x52, CallX, 1, 7),
    (0x60, Sense(255), 2, 8),
    (0x61, Act(255), 2, 12),
    (0x70, Rand, 1, 5),
    (0x71, Gas, 1, 2),
    (0xF0, Trace, 1, 1),
];

#[test]
fn respecte_la_table_pbc_pour_les_43_instructions() {
    for (opcode, attendue, taille, cout) in CAS {
        let code = [opcode, 0xFF, 0xFE];
        let instruction = decoder(&code[..taille], 0).unwrap();

        assert_eq!(instruction, attendue, "opcode {opcode:#04x}");
        assert_eq!(instruction.taille(), taille, "{instruction:?}");
        assert_eq!(instruction.cout_gaz(), cout, "{instruction:?}");
    }
}

#[test]
fn rejette_tous_les_opcodes_inconnus() {
    for opcode in u8::MIN..=u8::MAX {
        if !CAS.iter().any(|cas| cas.0 == opcode) {
            assert_eq!(
                decoder(&[opcode], 0),
                Err(Faute::BadOpcode),
                "opcode {opcode:#04x}"
            );
        }
    }
}

#[test]
fn rejette_chaque_operande_tronque() {
    for (opcode, instruction, taille, _) in CAS {
        let code = [opcode, 0x00, 0x00];
        for longueur in 1..taille {
            assert_eq!(
                decoder(&code[..longueur], 0),
                Err(Faute::Truncated),
                "{instruction:?} sur {longueur} octet(s)"
            );
        }
    }
}
