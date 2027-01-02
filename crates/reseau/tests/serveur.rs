use aide_tests::{ChargeurSimule, MoteurSimule, HALT_PBC};
use reseau::{
    serveur::{ecouter, servir_clients},
    trame::{self, Message},
};
use serde_json::{json, Value};
use std::{
    io::ErrorKind,
    net::{SocketAddr, TcpListener, TcpStream},
    thread,
    time::Duration,
};

fn client(adresse: SocketAddr) -> TcpStream {
    let delai = Duration::from_secs(5);
    let mut socket = TcpStream::connect_timeout(&adresse, delai).unwrap();
    socket.set_read_timeout(Some(delai)).unwrap();
    socket.set_write_timeout(Some(delai)).unwrap();
    trame::ecrire(&mut socket, Message::Open, br#"{"proto":1}"#).unwrap();
    recevoir(&mut socket, Message::Ready);
    socket
}

fn recevoir(socket: &mut TcpStream, type_attendu: Message) -> Value {
    let t = trame::lire(socket).unwrap().unwrap();
    assert_eq!(t.message, type_attendu);
    serde_json::from_slice(&t.charge).unwrap()
}

#[test]
fn adresse_occupee() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let adresse = listener.local_addr().unwrap().to_string();
    assert_eq!(
        ecouter(&adresse, &ChargeurSimule, || MoteurSimule::Inactif)
            .unwrap_err()
            .kind(),
        ErrorKind::AddrInUse
    );
}

#[test]
fn un_client_coupe_pendant_un_rappel_puis_un_autre_termine() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let adresse = listener.local_addr().unwrap();
    let serveur = thread::spawn(move || {
        servir_clients(listener.incoming().take(2), &ChargeurSimule, || {
            MoteurSimule::Rappels
        })
    });
    let demande = json!({"session":"1","mem":vec![0;256],"budget":1000}).to_string();
    for second in [false, true] {
        let mut socket = client(adresse);
        if second {
            trame::ecrire(&mut socket, Message::Exec, demande.as_bytes()).unwrap();
            assert_eq!(
                recevoir(&mut socket, Message::Error)["code"],
                "no_such_session"
            );
        }
        trame::ecrire(&mut socket, Message::Submit, HALT_PBC).unwrap();
        assert_eq!(recevoir(&mut socket, Message::Session)["session"], "1");
        trame::ecrire(&mut socket, Message::Exec, demande.as_bytes()).unwrap();
        assert_eq!(recevoir(&mut socket, Message::Sense)["k"], 4);
        if !second {
            continue;
        }
        trame::ecrire(&mut socket, Message::Sensed, br#"{"value":12}"#).unwrap();
        assert_eq!(recevoir(&mut socket, Message::Rand), json!({}));
        trame::ecrire(&mut socket, Message::Drew, br#"{"value":7}"#).unwrap();
        assert_eq!(recevoir(&mut socket, Message::Act)["kind"], "MOVE");
        trame::ecrire(&mut socket, Message::Acted, br#"{"ok":false}"#).unwrap();
        let bilan = recevoir(&mut socket, Message::Result);
        assert_eq!(bilan["trace"], json!([12, 7]));
        assert_eq!(bilan["act"]["ok"], false);
    }
    serveur.join().unwrap().unwrap();
}
