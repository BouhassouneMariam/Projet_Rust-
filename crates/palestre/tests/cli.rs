use palestre::cli::{analyser, Commande};
use std::process::Command;

fn lire(args: &[&str]) -> Result<Commande, &'static str> {
    analyser(&args.iter().map(Into::into).collect::<Vec<_>>())
}

#[test]
fn adresses_et_arguments_invalides() {
    for adresse in ["127.0.0.1:9000", "[::1]:8080"] {
        assert_eq!(
            lire(&["exec", "--listen", adresse]),
            Ok(Commande::Exec(adresse.parse().unwrap()))
        );
    }
    for args in [
        "exec",
        "exec --listen",
        "exec --listen 127.0.0.1:65536",
        "exec --listen 127.0.0.1:1 extra",
        "match a",
        "match a --turns 1",
        "match a b --turns 0",
        "match a b --turns -5",
        "match a b --foo 2",
        "inconnu",
    ] {
        assert!(
            lire(&args.split_whitespace().collect::<Vec<_>>()).is_err(),
            "{args}"
        );
    }
}

#[test]
fn chemins_et_tours() {
    for (suite, n) in [(vec![], 3), (vec!["--turns", "42"], 42)] {
        let mut args = vec!["match", "agent a.pbc", "b.pbc"];
        args.extend(suite);
        assert_eq!(
            lire(&args),
            Ok(Commande::Match {
                agents: ["agent a.pbc".into(), "b.pbc".into()],
                tours: n.try_into().unwrap()
            })
        );
    }
}

#[test]
fn aide_sur_stdout_et_erreurs_sur_stderr() {
    let lancer = |arg: &str| {
        Command::new(env!("CARGO_BIN_EXE_palestre"))
            .arg(arg)
            .output()
            .unwrap()
    };
    let aide = lancer("--help");
    assert!(aide.status.success() && aide.stderr.is_empty());
    assert!(String::from_utf8(aide.stdout).unwrap().contains("--listen"));
    let erreur = lancer("exec");
    assert_eq!(erreur.status.code(), Some(2));
    assert!(erreur.stdout.is_empty() && !erreur.stderr.is_empty());
}
