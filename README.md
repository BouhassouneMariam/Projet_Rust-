# Palestre

Projet Rust de Mariam, Thea et Celhaya. L’objectif est de faire exécuter des agents PBC à distance et de rejouer un match local entre deux agents.

La base commune est sur `dev`. Sur cette branche, la VM exécute les 43 instructions PBC à partir d’un `Programme` déjà chargé. Les commandes `exec` et `match` restent à intégrer avec le chargeur, l’arène et le serveur.

## Rejouer les tests et les démonstrations

Avec Rust stable et Cargo installés, ouvrir un terminal à la racine du dépôt sur cette branche et lancer la commande suivante.

```sh
cargo reproduire
```

La commande compile `palestre` en mode release, lance les tests de tous les paquets, puis exécute les exemples `moteur` et `agents`. Les fichiers PBC du dossier [agents](agents/README.md) sont lus tels quels. L’environnement simule les réponses du plateau. Le match entre deux agents et l’exécution à distance restent à intégrer.

| Commande | Utilisation |
| --- | --- |
| `cargo reproduire tests` | Compiler et vérifier le projet sans lancer les démonstrations |
| `cargo reproduire demo` | Montrer le moteur et les quatre agents sans relancer les tests |
| `cargo reproduire --help` | Afficher les options |

### Que vérifier à l’écran ?

1. Avec 8 unités de gaz, la VM écrit 5 dans la case 0. Avec 7, elle rend `OutOfGas` après avoir dépensé 4 unités. Cette faute est attendue dans le scénario.
2. Sur une case contenant 3 ressources, l’agent demande un ramassage. Sur une case vide, il économise 14 unités de gaz.
3. Les quatre agents s’exécutent chacun sur un tour simulé. `idler` attend, `walker` va au nord, `collector` ramasse et `smart` choisit le sud.

Le [lanceur Rust](crates/vm/examples/reproduire.rs) affiche chaque commande. Si une étape échoue, il s’arrête avec un code de sortie non nul. Pour isoler le problème, relancer la dernière commande affichée après `>`. Si Cargo ne reconnaît pas `reproduire`, vérifier que la copie du dépôt inclut [le fichier de configuration](.cargo/config.toml).

## Récupérer la base de travail de l’équipe

Installer Rust stable avec Cargo, rustfmt et Clippy. Pour une première copie du dépôt, lancer les commandes suivantes.

```sh
git clone --branch dev https://github.com/BouhassouneMariam/Projet_Rust-.git
cd Projet_Rust-
```

Si le dépôt est déjà présent, enregistrer les modifications en cours puis actualiser la branche de départ.

```sh
git switch dev
git pull --ff-only origin dev
```

## Démarrer sa partie

Depuis la racine, créer une branche pour la tâche choisie. Les noms ci-dessous sont des exemples.

| Personne | Première branche | Tests indépendants |
| --- | --- | --- |
| Mariam | `git switch -c mariam/decodage` | `cargo test -p contrats -p aide_tests -p vm` |
| Thea | `git switch -c thea/chargeur` | `cargo test -p pbc -p arena` |
| Celhaya | `git switch -c celhaya/trames` | `cargo test -p reseau` |

Les huit tests de démarrage vérifient les échanges avec des simulations. Les tests du décodeur s’exécutent directement sur des octets de code. Cargo affiche aussi des lignes avec zéro test pour les cibles sans tests unitaires.

### Mariam

Le [guide de la VM](crates/vm/README.md) et le [guide des agents](agents/README.md) présentent six exemples à lancer avec `cargo run -p vm --example <nom>`.

| Exemple | Ce qu’on peut observer |
| --- | --- |
| `decodage` | Lecture des instructions et calcul des tailles |
| `pile` | Évolution des valeurs au sommet de la pile |
| `memoire` | Conservation d’une valeur entre deux tours |
| `operations` | Addition de 2 et 3 puis écriture de 5 en mémoire |
| `moteur` | Deux budgets pour l’addition puis un agent qui ramasse une ressource si la case en contient |
| `agents` | Exécution des quatre fichiers `.pbc` avec des réponses de plateau simulées |

Pour tester le moteur, lancer `cargo test -p vm --test moteur --test rappels`. L’[exemple complet](crates/vm/examples/moteur.rs) utilise `vm::Vm` avec le trait `contrats::Moteur`. Les [tests de rappels](crates/vm/tests/rappels.rs) montrent comment remplacer l’environnement pour simuler un plateau ou une coupure réseau.

### Thea

Dans [pbc](crates/pbc/src/lib.rs), implémenter `Chargeur`. Reprendre [les deux exemples de fichiers](crates/pbc/tests/demarrage.rs) avec le vrai chargeur, puis ajouter les autres contrôles de l’annexe A. Le chargeur extrait constantes et code. Le décodage des instructions se fait dans la VM.

Dans [arena](crates/arena/src/lib.rs), implémenter `Environnement` pour le plateau. [L’exemple de déplacement](crates/arena/tests/demarrage.rs) montre comment faire agir un agent sans VM. Étendre ensuite le plateau au match de trois tours prévu dans le cahier des charges.

### Celhaya

Dans [reseau](crates/reseau/src/lib.rs), commencer par la lecture d’une trame et l’échange OPEN / READY. Utiliser `ChargeurSimule` et `MoteurSimule` dans les tests pour préparer SUBMIT et EXEC. [Les exemples de session et de coupure](crates/reseau/tests/demarrage.rs) fonctionnent sans connexion réelle.

Le [binaire](crates/palestre/src/main.rs) servira à relier les implémentations réelles aux commandes `exec` et `match`. Pour travailler sur le protocole seul, utiliser le paquet `reseau`.

## Échanges entre les modules

Les [interfaces communes](crates/contrats/src/lib.rs) sont définies une seule fois. Prévenir les autres avant de modifier une signature.

1. `Chargeur::charger` reçoit le fichier brut. Il rend un `Programme` ou `BadHeader`.
2. `Moteur::executer` reçoit le programme, la mémoire initiale, un budget non nul et un environnement.
3. `Environnement` répond à `sense`, `act` et `rand`. Le plateau répond en local et le client répond à distance.
4. Le `Bilan` contient la mémoire, le gaz utilisé, la faute éventuelle, l’action tentée et la trace. Une coupure de transport ne produit pas de bilan.

En cas de faute, la VM renvoie la mémoire telle quelle. L’arène restaure l’état du tour. Le serveur ne conserve pas de plateau.

### Limites des simulations

[aide_tests](crates/aide_tests/src/lib.rs) est réservé aux tests. Son chargeur ne reconnaît que `HALT_PBC`. Son moteur suit le scénario choisi, ignore le programme et le budget et annonce zéro gaz.

- `Inactif` conserve la mémoire sans demander d’action.
- `Tenter(action, argument)` effectue une tentative, même si le plateau la refuse.
- `Rappels` interroge le capteur 4, demande un tirage puis tente un déplacement vers l’est.

Les tests du moteur couvrent les 15 fautes d’exécution. La seizième, `BadHeader`, relève du chargeur.

## Avant de réunir les branches

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release -p palestre
```

Garder une branche par fonctionnalité et des commits courts. Ouvrir les demandes de fusion vers `dev`. Ajouter les décisions dans [journal](journal/) avant ou avec le code concerné. Chaque décision indique les options étudiées, l’aide reçue, le choix et ce qui justifierait de le revoir.

Le premier essai commun sera HALT en local et à distance. Le suivant exécutera `PUSHI16 2`, `PUSHI16 3`, `ADD`, `STORE 0` puis `HALT`. On attend la valeur 5 en mémoire à l’indice 0 et un coût de 8.

## Références

- [Sujet et critères d’évaluation](https://github.com/haveneer-training/palestre)
- [Spécification PBC v1](https://github.com/haveneer-training/palestre/blob/master/SPEC-PBC-v1.md)
- [Format des tests publics](https://github.com/haveneer-training/palestre/blob/master/corpus/FORMAT.md)
