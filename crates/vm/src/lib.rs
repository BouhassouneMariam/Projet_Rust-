#![forbid(unsafe_code)]

mod decodeur;
mod instruction;
mod pile;

pub use decodeur::decoder;
pub use instruction::Instruction;
pub use pile::Pile;
