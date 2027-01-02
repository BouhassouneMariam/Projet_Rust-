# Essayer le réseau et les deux agents

Depuis la racine du dépôt, ces commandes utilisent Rust stable et Cargo. Le serveur TCP dialogue avec la VM de Mariam. Le chargeur et le plateau restent simulés dans les exemples. Les commandes normales `exec` et `match` vérifient les arguments et signalent les raccordements manquants.

## Vérifier les modules

```sh
cargo run --locked -p palestre -- --help
cargo test --locked -p reseau -p palestre
cargo test --locked --release -p reseau --test conformite
```

[Les essais TCP](../reseau/tests/serveur.rs) ouvrent un port local temporaire. Un client se déconnecte pendant une lecture de capteur. Le suivant vérifie l’isolation des sessions, soumet un programme et termine le dialogue. Ces tests emploient le moteur simulé.

[Les tests d’intégration](tests/integration_exec.rs) utilisent la vraie VM sur des programmes connus. Ils comparent le bilan local au bilan reçu par trames. Avec 8 unités de gaz, l’addition stocke 5 dans la case 0. Avec 7, le stockage est interrompu. Une faute après un stockage réussi préserve sa valeur dans RESULT.

## Essayer le client du sujet en TCP

Il faut Python 3.11 ou plus et le [dépôt du sujet](https://github.com/haveneer-training/palestre) dans un dossier voisin nommé `palestre-sujet`. Adapter ce chemin si nécessaire. Sous Linux ou WSL, le script démarre et arrête le serveur de démonstration.

```sh
cargo build --locked -p palestre --example exec_simule
python3 ../palestre-sujet/scripts/demo-exec.py --mode tcp --palestre target/debug/examples/exec_simule demo agents/idler.pbc
```

Sous Windows natif, utiliser `python` et ajouter `.exe` au chemin du binaire. Le chargeur simulé reconnaît uniquement le fichier HALT de 13 octets. On attend READY, SESSION avec code_len égal à 1, puis RESULT avec zéro gaz, aucune faute, aucune action et une trace vide. Ne pas utiliser ce chargeur pour évaluer la conformité du corpus.

## Observer la mémoire sur trois tours

```sh
cargo run --locked -p palestre --example match_simule -- match agents/idler.pbc agents/walker.pbc --turns 3
```

Cette démonstration reconnaît uniquement les deux fichiers fournis. Le marcheur consomme 32 unités de gaz par tour. Il se dirige au nord, rencontre un refus au deuxième tour puis se dirige à l’est. L’agent inactif ne consomme aucun gaz. Il n’y a ni grille, ni évolution d’énergie, ni vainqueur dans cette simulation.

## Raccordements à terminer avec Thea

1. Dans [main.rs](src/main.rs), passer le chargeur concret à [lancer_exec](src/lib.rs) pour la commande exec. Propager les erreurs d’écoute sur stderr avec un code de sortie non nul.
2. Pour match, transmettre les deux programmes de [preparer](src/match_local.rs), la VM et le nombre de tours à l’arène. Afficher l’état du monde et le classement fourni par l’arène. Vérifier la restauration après faute et les règles de départage avec Thea.
3. Rejouer les tests ci-dessous seulement après ces intégrations. Pour comparer le corpus, vérifier la compatibilité des versions majeure et mineure. Examiner d’abord l’ordre des rappels puis le gaz, la faute, l’action, la trace et la mémoire.

```sh
cargo build --locked --release -p palestre
target/release/palestre match agents/idler.pbc agents/walker.pbc --turns 3
python3 ../palestre-sujet/scripts/demo-exec.py --mode tcp --palestre target/release/palestre check ../palestre-sujet/corpus
```

Les décisions [D-017](../../journal/D-017-rappels-distants.md), [D-018](../../journal/D-018-execution.md), [D-019](../../journal/D-019-serveur.md), [D-020](../../journal/D-020-cli.md), [D-021](../../journal/D-021-integration-exec.md) et [D-022](../../journal/D-022-match-local.md) détaillent le découpage et les limites.
