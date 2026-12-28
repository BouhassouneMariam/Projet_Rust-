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

La lecture des cinq instructions donne un coût total de 8. L’exemple parcourt le code dans l’ordre. Le futur moteur devra appliquer les sauts, vérifier le budget avant chaque opération, manipuler la pile et écrire 5 dans la cellule 0.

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

À l’adresse 15, HALT termine la démonstration. La boucle est limitée aux opérations de pile. Le futur moteur devra notamment vérifier et prélever le gaz avant de les appliquer.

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

Cette démonstration utilise le décodeur et les quatre opérations de mémoire. En match, l’arène fournira à chaque agent sa mémoire validée. À distance, le client fournira les 256 valeurs à chaque EXEC. La boucle complète avec gestion du gaz reste à intégrer.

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

Le petit programme additionne les coûts pour les afficher. La vérification du budget avant chaque instruction sera intégrée au moteur.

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
