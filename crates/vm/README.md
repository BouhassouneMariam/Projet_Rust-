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
