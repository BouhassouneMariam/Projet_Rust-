use reseau::trame::{lire, Erreur, Message};
use std::io::{self, Read};

struct Fragment<'a>(&'a [u8]);

impl Read for Fragment<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = buf.len().min(1);
        self.0.read(&mut buf[..n])
    }
}

#[test]
fn deux_trames_octet_par_octet() {
    let mut flux = Fragment(&[0x13, 0, 0, 0, 3, 0xff, 0, 42, 0x15, 0, 0, 0, 0]);
    let depot = lire(&mut flux).unwrap().unwrap();
    assert_eq!(depot.message, Message::Submit);
    assert_eq!(depot.charge, [0xff, 0, 42]);
    let suite = lire(&mut flux).unwrap().unwrap();
    assert_eq!(suite.message, Message::Exec);
    assert!(suite.charge.is_empty());
    assert_eq!(lire(&mut flux).unwrap(), None);
}

#[test]
fn les_types_de_k3_sont_reconnus_avant_le_controle_de_session() {
    let types = [
        Message::Open,
        Message::Ready,
        Message::Submit,
        Message::Session,
        Message::Exec,
        Message::Sense,
        Message::Sensed,
        Message::Act,
        Message::Acted,
        Message::Rand,
        Message::Drew,
        Message::Result,
        Message::Error,
    ];
    for (octet, message) in (0x11..=0x1d).zip(types) {
        assert_eq!(Message::try_from(octet).unwrap(), message);
        assert_eq!(message as u8, octet);
    }
    for octet in [0, 0x10, 0x1e, 0xff] {
        assert!(matches!(lire(&mut &[octet][..]), Err(Erreur::TypeInconnu(n)) if n == octet));
    }
}

#[test]
fn la_taille_maximale_est_acceptee() {
    let mut flux = vec![0x13];
    flux.extend(98_307u32.to_be_bytes());
    flux.resize(5 + 98_307, 7);
    assert_eq!(
        lire(&mut flux.as_slice()).unwrap().unwrap().charge,
        vec![7; 98_307]
    );
}

#[test]
fn un_entete_excessif_suffit_au_rejet() {
    for taille in [98_308, u32::MAX] {
        let mut flux = vec![0x13];
        flux.extend(taille.to_be_bytes());
        assert!(
            matches!(lire(&mut flux.as_slice()), Err(Erreur::ChargeTropGrande(n)) if n == taille as usize)
        );
    }
}

#[test]
fn toute_coupure_apres_le_type_est_une_erreur_de_transport() {
    let trame = [0x11, 0, 0, 0, 2, b'{', b'}'];
    for fin in 1..trame.len() {
        assert!(
            matches!(lire(&mut &trame[..fin]), Err(Erreur::Transport(e)) if e.kind() == io::ErrorKind::UnexpectedEof)
        );
    }
}
