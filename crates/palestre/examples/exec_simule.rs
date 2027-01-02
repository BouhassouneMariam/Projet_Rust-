#![forbid(unsafe_code)]
//! Serveur de démonstration. Seul le fichier HALT du chargeur simulé est accepté.
use aide_tests::ChargeurSimule;
use palestre::{
    cli::{analyser, Commande},
    lancer_exec,
};
use std::io;

fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let Ok(Commande::Exec(adresse)) = analyser(&args) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Usage : exec_simule exec --listen 127.0.0.1:9000",
        ));
    };
    eprintln!("Démonstration avec la VM et le chargeur simulé limité à HALT.");
    lancer_exec(adresse, &ChargeurSimule)
}
