use reseau::trame::{self, Message};
use serde_json::Value;

pub fn encoder(message: Message, charge: &[u8]) -> Vec<u8> {
    let mut octets = Vec::new();
    trame::ecrire(&mut octets, message, charge).unwrap();
    octets
}

pub fn reponse(flux: &mut &[u8], message: Message) -> Value {
    let trame = trame::lire(flux).unwrap().unwrap();
    assert_eq!(trame.message, message);
    serde_json::from_slice(&trame.charge).unwrap()
}
