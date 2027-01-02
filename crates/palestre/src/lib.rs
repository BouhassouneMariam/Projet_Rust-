#![forbid(unsafe_code)]

pub mod cli;
pub mod match_local;

use contrats::Chargeur;
use std::{io, net::SocketAddr};

/// Le binaire fournira le chargeur PBC dès qu'il sera disponible.
pub fn lancer_exec(adresse: SocketAddr, chargeur: &impl Chargeur) -> io::Result<()> {
    reseau::serveur::ecouter(&adresse.to_string(), chargeur, || vm::Vm)
}
