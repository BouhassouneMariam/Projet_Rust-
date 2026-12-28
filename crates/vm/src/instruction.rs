#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    Halt,
    Const(u16),
    PushI16(i16),
    Drop,
    Dup,
    Swap,
    Over,
    Rot,
    ConstX,

    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Neg,

    Eq,
    Lt,
    Gt,
    Not,
    And,
    Or,
    Xor,
    Shl,
    Shr,
    BNot,
    Sar,

    LoadX,
    StoreX,
    Load(u8),
    Store(u8),

    Jmp(i16),
    Jz(i16),
    Jnz(i16),
    JumpDest,
    JmpX,
    Call(i16),
    Return,
    CallX,

    Sense(u8),
    Act(u8),
    Rand,
    Gas,
    Trace,
}

impl Instruction {
    pub fn taille(self) -> usize {
        use Instruction::*;

        match self {
            Const(_) | PushI16(_) | Jmp(_) | Jz(_) | Jnz(_) | Call(_) => 3,
            Load(_) | Store(_) | Sense(_) | Act(_) => 2,
            _ => 1,
        }
    }

    pub fn cout_gaz(self) -> u16 {
        use Instruction::*;

        match self {
            Halt => 0,
            Const(_) | PushI16(_) | Drop | Dup | Swap | Over | Rot | JumpDest | Trace => 1,
            ConstX | Add | Sub | Mul | Neg | Eq | Lt | Gt | Not | And | Or | BNot | Jmp(_)
            | Jz(_) | Jnz(_) | Gas => 2,
            Shl | Load(_) | JmpX => 3,
            Xor | LoadX | Store(_) | Return => 4,
            StoreX | Rand => 5,
            Shr | Sar | Call(_) => 6,
            Div | Mod | CallX => 7,
            Sense(_) => 8,
            Act(_) => 12,
        }
    }
}
