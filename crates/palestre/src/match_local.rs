//! Préparation des deux agents avant l'appel à l'arène.
use contrats::{Chargeur, Programme};
use std::{
    fs::File,
    io::{self, Read},
    path::{Path, PathBuf},
};

// A.1 : en-tête, table des constantes, longueur du code et code.
const MAX_PBC: u64 = 8 + 8 * 4095 + 4 + 65535;

fn charger(source: impl Read, chargeur: &impl Chargeur) -> io::Result<Programme> {
    let mut fichier = Vec::new();
    source.take(MAX_PBC + 1).read_to_end(&mut fichier)?;
    if fichier.len() as u64 > MAX_PBC {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Fichier PBC trop volumineux",
        ));
    }
    chargeur
        .charger(&fichier)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Fichier PBC invalide"))
}

pub fn preparer(chemins: &[PathBuf; 2], chargeur: &impl Chargeur) -> io::Result<[Programme; 2]> {
    let lire = |chemin: &Path| {
        File::open(chemin)
            .and_then(|f| charger(f, chargeur))
            .map_err(|e| io::Error::new(e.kind(), format!("{} ({e})", chemin.display())))
    };
    Ok([lire(&chemins[0])?, lire(&chemins[1])?])
}

#[cfg(test)]
mod tests {
    use super::*;
    use aide_tests::{ChargeurSimule, HALT_PBC};

    #[test]
    fn le_flux_trop_long_est_interrompu_au_premier_octet_excedentaire() {
        let mut flux = io::repeat(0).take(MAX_PBC + 10);
        let erreur = charger(&mut flux, &ChargeurSimule).unwrap_err();
        assert_eq!(erreur.kind(), io::ErrorKind::InvalidData);
        assert_eq!(flux.limit(), 9);
    }

    #[test]
    fn les_erreurs_distinguent_format_et_chemin() {
        assert_eq!(charger(HALT_PBC, &ChargeurSimule).unwrap().code, [0]);
        assert_eq!(
            charger(&b"PBC1"[..], &ChargeurSimule).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        let premier = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../agents/idler.pbc");
        let erreur =
            preparer(&[premier, "agent-introuvable.pbc".into()], &ChargeurSimule).unwrap_err();
        assert_eq!(erreur.kind(), io::ErrorKind::NotFound);
        assert!(erreur.to_string().contains("agent-introuvable.pbc"));
    }
}
