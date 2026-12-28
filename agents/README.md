# Essayer les quatre agents

À la racine du dépôt, lancer la démonstration puis les tests.

```sh
cargo run -p vm --example agents
cargo test -p vm --example agents
```

La [démonstration](../crates/vm/examples/agents/main.rs) vérifie que chaque fichier correspond à sa [source](../crates/vm/examples/agents/programmes.rs), puis transmet son code à la VM. Chaque agent commence avec une mémoire vide et 1 000 unités de gaz. Les réponses du plateau sont [simulées](../crates/vm/examples/agents/situation.rs). Ce premier essai permet de vérifier les décisions de chaque agent avant le match.

| Fichier | Comportement pendant la démonstration | Gaz | Trace |
| --- | --- | ---: | --- |
| [idler.pbc](idler.pbc) | Termine son tour immédiatement | 0 | `[]` |
| [walker.pbc](walker.pbc) | Tente d’aller au nord et réussit | 32 | `[1]` |
| [collector.pbc](collector.pbc) | Détecte 3 ressources et réussit son ramassage | 27 | `[3, 1]` |
| [smart.pbc](smart.pbc) | Évite la case occupée à l’est et avance au sud | 83 | `[1]` |

## Lire un fichier PBC

Les [règles du format](https://github.com/haveneer-training/palestre/blob/master/SPEC-PBC-v1.md#annexe-a) imposent un en-tête puis le code. Ces quatre agents n’utilisent aucune constante en table. Dans ce cas, le code commence à l’octet 12. Voici les 13 octets de `idler.pbc` en hexadécimal.

| Octets | Sens |
| --- | --- |
| `50 42 43 31` | Signature PBC1 |
| `01 00` | Version 1 et indicateurs à zéro |
| `00 00` | Aucune constante |
| `00 00 00 01` | Code de longueur 1 |
| `00` | HALT |

## Suivre le marcheur pendant trois tours

La direction se trouve dans `mem[0]`. Les valeurs 0, 1, 2 et 3 désignent le nord, l’est, le sud et l’ouest. LOAD lit cette case. DUP garde une copie de la direction pendant que ACT MOVE tente le déplacement. Le résultat vaut 1 en cas de réussite ou 0 en cas de refus. NOT inverse ce résultat. ADD ajoute donc 0 ou 1 à la direction. Le masque `AND 3` ramène 4 à 0, puis STORE sauvegarde la nouvelle direction.

| Tour | Direction demandée | Réponse du plateau | Direction mémorisée |
| ---: | --- | --- | --- |
| 1 | Nord | Réussite | Nord |
| 2 | Nord | Refus | Est |
| 3 | Est | Réussite | Est |

Le test transmet la mémoire du bilan au tour suivant. Pendant un match, l’arène fera cette transmission pour chaque agent.

## Comprendre le ramasseur

SENSE 4 lit la quantité sur la case. DUP en conserve une copie pendant que TRACE enregistre la quantité. Si elle vaut zéro, JZ saute les six octets de PUSHI16 0, ACT TAKE et TRACE. La trace vaut alors `[0]` et le coût tombe à 13. Sinon, TAKE demande un seul ramassage. Dans la trace `[3, 1]`, le 3 est la quantité observée et le 1 indique la réussite. Le plateau détermine la quantité effectivement ramassée.

## Comprendre le choix de smart

1. Si sa case porte des ressources, l’agent demande TAKE puis termine son tour.
2. Sinon, il exclut les directions bloquées par le terrain ou par un autre agent vivant.
3. Il préfère les cases libres où il y a une ressource. À défaut, il considère toutes les cases libres.
4. Il choisit la première direction disponible dans l’ordre nord, est, sud, ouest. Si aucune direction ne convient, il attend. Après une tentative, même refusée, il termine le tour.

Dans la démonstration, les quatre bits se lisent de droite à gauche, du nord à l’ouest.

| Mesure | Bits | Lecture |
| --- | --- | --- |
| SENSE 8 | `0001` | Nord bloqué |
| SENSE 13 | `0010` | Est occupé |
| SENSE 9 | `0110` | Ressources à l’est et au sud |
| Directions libres | `1100` | Sud et ouest |
| Ressources accessibles | `0100` | Sud uniquement |

Le seul bit retenu est celui du sud, donc la VM demande `Act(Move, 2)`. Le ramassage pourra avoir lieu au prochain tour. Cette stratégie observe les voisins immédiats et peut revenir sur ses pas. Elle ne planifie aucun trajet à travers le plateau.

## Modifier un agent

Modifier [programmes.rs](../crates/vm/examples/agents/programmes.rs), puis lancer les commandes suivantes. La première réécrit les quatre fichiers du dossier `agents/`. La seconde [vérifie leurs comportements](../crates/vm/examples/agents/tests.rs).

```sh
cargo run -p vm --example agents -- --generer
cargo test -p vm --example agents
```

Pour un premier match après intégration du chargeur et de l’arène, essayer `idler.pbc` et `walker.pbc`. Pour montrer le ramassage, placer des ressources sur la case de départ de `collector.pbc` ou sur une case voisine libre de `smart.pbc`.
