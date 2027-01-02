//! Serveur séquentiel. Une nouvelle connexion reçoit son propre moteur et sa table de sessions.
use crate::{connexion::Connexion, trame::Erreur};
use contrats::{Chargeur, Moteur};
use std::io::{self, BufReader, BufWriter};
use std::net::{TcpListener, TcpStream};

pub fn ecouter<M: Moteur>(
    adresse: &str,
    chargeur: &impl Chargeur,
    moteur: impl FnMut() -> M,
) -> io::Result<()> {
    let listener = TcpListener::bind(adresse)?;
    servir_clients(listener.incoming(), chargeur, moteur)
}

/// Accepte aussi un nombre fini de connexions pour les tests d'intégration.
pub fn servir_clients<M: Moteur>(
    clients: impl Iterator<Item = io::Result<TcpStream>>,
    chargeur: &impl Chargeur,
    mut moteur: impl FnMut() -> M,
) -> io::Result<()> {
    for client in clients {
        let socket = match client {
            Ok(socket) => socket,
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::Interrupted | io::ErrorKind::ConnectionAborted
                ) =>
            {
                continue
            }
            Err(e) => return Err(e),
        };
        if let Err(erreur) = servir_client(&socket, chargeur, &mut moteur()) {
            eprintln!("Connexion interrompue ({erreur:?})");
        }
    }
    Ok(())
}

fn servir_client(
    socket: &TcpStream,
    chargeur: &impl Chargeur,
    moteur: &mut impl Moteur,
) -> Result<(), Erreur> {
    let mut entree = BufReader::new(socket);
    let mut sortie = BufWriter::new(socket);
    if let Some(mut connexion) = Connexion::ouvrir(&mut entree, &mut sortie)? {
        connexion.servir(chargeur, moteur)?;
    }
    Ok(())
}
