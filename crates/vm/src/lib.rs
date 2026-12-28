#![forbid(unsafe_code)]

mod decodeur;
mod instruction;
pub mod memoire;
pub mod operations;
mod pile;

pub use decodeur::decoder;
pub use instruction::Instruction;
pub use pile::Pile;
