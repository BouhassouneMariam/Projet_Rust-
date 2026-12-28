#![forbid(unsafe_code)]

mod appels;
mod decodeur;
mod instruction;
pub mod memoire;
mod moteur;
pub mod operations;
mod pile;
mod sauts;

pub use decodeur::decoder;
pub use instruction::Instruction;
pub use moteur::Vm;
pub use pile::Pile;
