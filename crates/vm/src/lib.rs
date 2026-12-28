#![forbid(unsafe_code)]

mod decodeur;
mod instruction;
pub mod memoire;
mod moteur;
pub mod operations;
mod pile;

pub use decodeur::decoder;
pub use instruction::Instruction;
pub use moteur::Vm;
pub use pile::Pile;
