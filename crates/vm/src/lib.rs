#![forbid(unsafe_code)]

mod decodeur;
mod instruction;

pub use decodeur::decoder;
pub use instruction::Instruction;
