# Lire une instruction PBC

Depuis la racine du dépôt, lancer l’exemple avec Cargo.

```sh
cargo run -p vm --example decodage
```

Le [programme d’exemple](examples/decodage.rs) contient les dix octets de code d’une addition. Le chargeur PBC aura déjà séparé les constantes et le code du fichier. Ici, on fournit directement les octets au décodeur.

| Adresse (pc) | Octets en hexadécimal | Instruction | Taille en octets | Coût en gaz |
| ---: | --- | --- | ---: | ---: |
| 0 | 02 00 02 | PushI16(2) | 3 | 1 |
| 3 | 02 00 03 | PushI16(3) | 3 | 1 |
| 6 | 10 | Add | 1 | 2 |
| 7 | 33 00 | Store(0) | 2 | 4 |
| 9 | 00 | Halt | 1 | 0 |

## Suivre la première lecture

1. On appelle `decoder(&code, 0)`. Le compteur ordinal `pc` désigne un octet du code. On commence à l’adresse 0.
2. Dans [decodeur.rs](src/decodeur.rs), `get(pc..)` donne la partie du code qui commence à cette adresse. `split_first()` sépare l’octet de l’opération, appelé opcode, et les octets qui suivent.
3. Le `match` reconnaît `0x02`. Cette opération attend un entier signé sur deux octets. `lire_paire` prend les deux premiers octets disponibles, ici `00 02`.
4. `i16::from_be_bytes` lit l’octet de poids fort en premier. La valeur obtenue vaut 2. La fonction renvoie `Ok(Instruction::PushI16(2))`.
5. Dans [instruction.rs](src/instruction.rs), `taille()` vaut 3 et `cout_gaz()` vaut 1. L’exemple avance à l’adresse 3 et poursuit la lecture.

La lecture des cinq instructions donne un coût total de 8. L’exemple parcourt le code dans l’ordre. Pour appliquer les instructions et vérifier le budget, voir [le moteur](#exécuter-un-tour-complet).

## Comprendre les erreurs

Le type `Result<Instruction, Faute>` représente les deux issues possibles. Le symbole `?` récupère une valeur en cas de succès et renvoie immédiatement la faute en cas d’erreur.

| Code | pc | Résultat et explication |
| --- | ---: | --- |
| 00 | 1 | `PcOutOfRange` car seule l’adresse 0 existe. |
| FF | 0 | `BadOpcode` car aucune instruction ne commence par FF. |
| 02 FF | 0 | `Truncated` car il manque le deuxième octet du nombre. |
| 02 FF FE | 0 | `PushI16(-2)` car l’entier est signé. |
| 01 FF FE | 0 | `Const(65534)` car l’indice est non signé. Le moteur vérifiera ensuite la présence de la constante. |

## Tester le décodeur

```sh
cargo test -p vm --test decodeur --test table_pbc
```

Les [tests de lecture](tests/decodeur.rs) montrent les cas limites. Les [tests de la table](tests/table_pbc.rs) comparent les 43 instructions à l’[annexe B.3](https://github.com/haveneer-training/palestre/blob/master/SPEC-PBC-v1.md#b3) et vérifient les opcodes inconnus et les opérandes incomplets.

## Voir la pile évoluer

```sh
cargo run -p vm --example pile
cargo test -p vm --test pile
```

La [pile de données](src/pile.rs) réserve 64 cases. Sa hauteur indique combien de cases sont utilisées. Avec une hauteur de 2, les indices 0 et 1 contiennent les valeurs de la pile. L’indice 2 est la prochaine place libre.

Dans [cet exemple](examples/pile.rs), le décodeur lit chaque instruction puis la pile applique son effet. Le sommet est à droite. Les constantes du programme sont `[42, 7]`.

| pc | Instruction | Pile obtenue | Effet |
| ---: | --- | --- | --- |
| 0 | PUSHI16 -2 | [-2] | Empile la valeur signée -2. |
| 3 | CONST 1 | [-2, 7] | Ajoute la constante d’indice 1. |
| 6 | OVER | [-2, 7, -2] | Copie l’avant-dernière valeur. |
| 7 | ROT | [7, -2, -2] | Fait passer la troisième valeur en partant du sommet au-dessus des deux autres. |
| 8 | DROP | [7, -2] | Retire le sommet. |
| 9 | SWAP | [-2, 7] | Échange les deux dernières valeurs. |
| 10 | PUSHI16 0 | [-2, 7, 0] | Empile un indice. |
| 13 | CONSTX | [-2, 7, 42] | Remplace l’indice 0 par la constante 42. |
| 14 | DUP | [-2, 7, 42, 42] | Copie le sommet. |

À l’adresse 15, HALT termine la démonstration. La boucle de cet exemple est limitée aux opérations de pile.

Quand il manque une valeur, la pile renvoie `StackUnderflow`. Un ajout au-delà de 64 valeurs renvoie `StackOverflow`. Une constante absente renvoie `BadConst`. Ces cas sont couverts par les [tests de pile](tests/pile.rs).

## Retrouver une valeur au tour suivant

```sh
cargo run -p vm --example memoire
cargo test -p vm --test memoire
```

La [mémoire](src/memoire.rs) contient 256 entiers signés de 64 bits. Chaque case possède une adresse de 0 à 255. Pour lire ou écrire une case, le programme peut donner son adresse dans l’instruction ou la placer sur la pile.

| Instruction | Pile avant | Pile après | Effet |
| --- | --- | --- | --- |
| STORE 7 | [42] | [] | Écrit 42 dans la case 7. |
| LOAD 7 | [] | [42] | Copie la valeur de la case 7 sur la pile. |
| STOREX | [42, 7] | [] | Retire l’adresse 7 puis la valeur 42 et écrit 42 dans la case 7. |
| LOADX | [7] | [42] | Remplace l’adresse 7 par la valeur de cette case. |

Dans [la démonstration](examples/memoire.rs), deux séquences de code illustrent deux tours. Chaque séquence démarre avec une pile vide. On transmet le même tableau aux deux appels.

1. Au premier tour, STOREX écrit 42 dans la case 7. LOAD 7 copie cette valeur sur la pile.
2. Au deuxième tour, la pile est vide mais la case 7 contient toujours 42. LOADX retrouve cette valeur et STORE 0 la copie dans la case 0.

Les adresses directes tiennent déjà sur un octet. Pour les adresses prises sur la pile, `u8::try_from` refuse les valeurs négatives ou supérieures à 255 avec `OutOfBounds`. Les [tests](tests/memoire.rs) vérifient aussi les piles vides ou pleines.

Cette démonstration utilise le décodeur et les quatre opérations de mémoire. En match, l’arène fournira à chaque agent sa mémoire validée. À distance, le client fournira les 256 valeurs à chaque EXEC.

## Exécuter une addition et ranger le résultat

```sh
cargo run -p vm --example operations
cargo test -p vm --test operations
```

[L’exemple](examples/operations.rs) reprend les dix octets de la première démonstration. Après chaque lecture, il applique l’instruction à la pile ou à la mémoire.

| Instruction | Pile avant | Pile après | Case 0 | Coût cumulé |
| --- | --- | --- | ---: | ---: |
| PUSHI16 2 | [] | [2] | 0 | 1 |
| PUSHI16 3 | [2] | [2, 3] | 0 | 2 |
| ADD | [2, 3] | [5] | 0 | 4 |
| STORE 0 | [5] | [] | 5 | 8 |
| HALT | [] | [] | 5 | 8 |

Le petit programme additionne les coûts pour les afficher. L’exemple suivant exécute le même calcul avec deux budgets différents.

### Comment les 17 opérations utilisent la pile

Dans [pile.rs](src/pile.rs), une opération unaire remplace la dernière valeur. Une opération binaire lit les deux dernières, calcule le résultat et réduit la hauteur de un. Sur la pile [9, 8, 3], le motif `[.., a, b]` laisse le 9 en place et prend a = 8, b = 3. SUB donne donc [9, 5].

Dans [operations.rs](src/operations.rs), `pile.binaire(|a, b| Ok(a.wrapping_add(b)))` transmet la règle de calcul à la pile. L’addition reste sur 64 bits, même si le résultat dépasse la plus grande valeur signée.

| Famille | Instructions | Cas à retenir |
| --- | --- | --- |
| Arithmétique | ADD, SUB, MUL, DIV, MOD, NEG | DIV tronque vers zéro. MOD garde le signe du dividende. Un diviseur nul provoque DivByZero. |
| Comparaison et logique | EQ, LT, GT, NOT | Le résultat vaut 0 ou 1. NOT 0 vaut 1. |
| Opérations bit à bit | AND, OR, XOR, BNOT | BNOT inverse les 64 bits. BNOT 0 vaut -1. |
| Décalages | SHL, SHR, SAR | SHR complète par des zéros. SAR propage le signe. |

Un décalage hors de 0 à 63 donne 0 pour SHL et SHR. Pour SAR, il donne -1 si la valeur est négative et 0 sinon. Les [tests](tests/operations.rs) reprennent les cas de l’[annexe B.6](https://github.com/haveneer-training/palestre/blob/master/SPEC-PBC-v1.md#b6).

## Exécuter un tour complet

```sh
cargo run -p vm --example moteur
cargo test -p vm --test moteur --test rappels
```

Dans [l’exemple](examples/moteur.rs), un seul appel à `vm.executer(&programme, memoire, budget, &mut environnement)` suffit pour exécuter un tour. Le type `Vm` est fourni par la bibliothèque `vm`. Pour utiliser sa méthode `executer`, importer le trait `contrats::Moteur`.

### Suivre la boucle

1. Dans [moteur.rs](src/moteur.rs), `executer` crée un tour avec la mémoire donnée, deux piles vides et un compteur `pc` à 0. Le moteur réserve la trace avant la boucle. Chaque TRACE consomme au moins une unité de gaz, donc le budget borne le nombre de valeurs à conserver.
2. `lire` décode l’instruction à l’adresse `pc`. Une instruction inconnue ou incomplète termine le tour sans coût supplémentaire.
3. `checked_sub` vérifie que le gaz restant suffit. En cas de succès, la VM retire le coût et calcule l’adresse suivante. Sinon, le solde reste intact et le tour finit avec `OutOfGas`.
4. Dans `derouler`, le `match` exécute l’instruction. Les calculs utilisent la pile. Un saut pris remplace l’adresse suivante. Une faute à ce stade conserve le coût prélevé.
5. HALT termine le tour normalement. Le bilan contient la mémoire, le gaz dépensé, la faute éventuelle, la tentative d’action et la trace. Si l’environnement perd la connexion, la méthode renvoie directement l’erreur de transport.

### Pourquoi 7 unités de gaz ne suffisent pas

Les deux PUSHI16 et ADD coûtent ensemble 4. STORE 0 en demande encore 4.

| Budget | Gaz disponible avant STORE | Case 0 finale | Gaz dépensé | Fin du tour |
| ---: | ---: | ---: | ---: | --- |
| 8 | 4 | 5 | 8 | HALT coûte 0 et peut encore s’exécuter |
| 7 | 3 | 0 | 4 | OutOfGas avant l’écriture |

### Suivre la décision d’un agent

La seconde partie de l’exemple change la réponse du capteur 4, qui indique la quantité de ressources sur la case. Le plateau simulé accepte le ramassage.

| pc | Instruction | Effet |
| ---: | --- | --- |
| 0 | SENSE 4 | Demande la quantité et l’empile. |
| 2 | DUP | Duplique la quantité pour la conserver après TRACE. |
| 3 | TRACE | Enregistre puis retire la copie. |
| 4 | JZ +6 | Retire la quantité. Si elle vaut 0, saute à l’adresse 7 + 6 = 13. |
| 7 | PUSHI16 0 | Prépare l’argument de TAKE. |
| 10 | ACT 1 | Demande un ramassage et empile 1 en cas de réussite ou 0 en cas de refus. |
| 12 | TRACE | Enregistre l’issue du ramassage. |
| 13 | JUMPDEST | Marque la destination du saut. |
| 14 | HALT | Termine le tour. |

Avec 3 ressources, l’agent demande un ramassage. La trace vaut `[3, 1]` et il dépense 27 unités de gaz. Avec 0 ressource, il saute trois instructions. La trace vaut `[0]` et le coût tombe à 13.

Les [sauts](src/sauts.rs) vérifient que l’octet cible vaut 0x43. CALL et CALLX conservent aussi l’adresse de reprise dans la [pile d’appels](src/appels.rs) de 16 places. RETURN reprend cette adresse sans exiger de marqueur.

### Brancher l’arène ou le réseau

Le moteur reçoit un `Programme` déjà chargé et appelle les méthodes du trait `Environnement`. Le plateau ou le client fournit les valeurs de SENSE et RAND et décide de l’issue de ACT. Une tentative refusée compte pour le tour. Un second ACT produit `AlreadyActed` sans renvoyer de demande.

La VM restitue les écritures effectuées avant une faute. En match, l’arène peut revenir à la mémoire sauvegardée au début du tour. À distance, le serveur transmet le bilan tel quel. Les [tests du moteur](tests/moteur.rs) et les [tests de rappels](tests/rappels.rs) exercent ces règles sans serveur.

## Vérifier la robustesse de la VM

```sh
cargo test -p vm --test robustesse
cargo test -p vm --test robustesse --release
```

Les [tests de robustesse](tests/robustesse.rs) reçoivent du code déjà extrait du fichier. Une faute prévue, comme `Truncated`, constitue une réponse normale à un programme invalide. Un arrêt brutal de Rust ferait échouer le test.

### Rejouer les mêmes entrées

La fonction `verifier` exécute deux fois le même programme avec le même budget, la même mémoire initiale et les mêmes réponses de l’environnement. Elle compare la mémoire finale, la trace, l’action, la faute, le gaz dépensé et l’ordre des appels. Elle contrôle aussi que le gaz facturé suffit à couvrir au moins les traces et les demandes faites au plateau.

| Entrées | Nombre de cas | Construction |
| --- | ---: | --- |
| Programmes de deux octets | 65 536 | Chaque premier octet est associé aux 256 seconds octets possibles. |
| Suites pseudo-aléatoires | 4 096 | 16 suites de chaque longueur entre 1 et 256 octets. La graine 42 permet de les reproduire. |
| Agents coupés | 134 | Une copie du code de chaque agent est coupée avant chaque octet à tour de rôle. |
| Agents avec un bit inversé | 1 072 | Chaque bit du code est inversé séparément, sans écrire sur disque. |

Un résultat peut être reproductible et faux. Les autres tests comparent donc aussi la VM à des résultats calculés à l’avance.

### Comprendre la boucle sans HALT

La boucle contient JUMPDEST, GAS, TRACE et JMP -6, pour un coût total de 6. Avec un budget de 5, la VM exécute les trois premières instructions.

| Instruction | Coût | Gaz restant | Effet |
| --- | ---: | ---: | --- |
| JUMPDEST | 1 | 4 | Marque le début de la boucle. |
| GAS | 2 | 2 | Empile 2. |
| TRACE | 1 | 1 | Enregistre 2. |
| JMP -6 | 2 | 1 | Le solde est insuffisant, le saut est refusé. |

Le bilan doit donc indiquer `OutOfGas`, 4 unités dépensées et la trace `[2]`. Avec le budget maximal, le test vérifie les 10 922 valeurs de la trace.

### Comparer deux programmes de mémoire

Les deux programmes utilisent les mêmes 512 couples adresse-valeur. Le premier utilise STORE et LOADX, le second STOREX et LOAD. Chaque écriture suivie de sa relecture et de TRACE coûte 11 unités, en comptant les PUSHI16. Chaque programme doit donc terminer avec exactement 5 632 unités consommées, les 512 valeurs attendues dans la trace et les mêmes 256 cases mémoire.

Ces vérifications complètent les tests du moteur. La validation des en-têtes PBC et l’annulation des effets sur le plateau en cas de faute relèvent des tests du chargeur et de l’arène.
