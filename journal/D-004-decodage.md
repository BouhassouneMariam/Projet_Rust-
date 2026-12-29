# D-004 — Décoder à partir du compteur ordinal

- Date de proposition : 28 décembre 2026
- Responsable : Mariam
- Statut : proposée à l’équipe
- Commits associés : `Ajout des instructions PBC`, `Ajout du décodeur`, `Ajout de la taille et du coût des instructions`

## Contexte

La VM commence à l’octet indiqué par le compteur ordinal, appelé `pc`. L’[annexe A.3](https://github.com/haveneer-training/palestre/blob/master/SPEC-PBC-v1.md#a3) autorise un saut sur un octet 0x43 même s’il fait partie de la valeur d’une autre instruction.

## Options envisagées

Une table de résultats par adresse permettrait de réutiliser les décodages dans les boucles. Il faudrait prévoir une entrée par octet et différer les erreurs jusqu’à la visite de l’adresse. Lire une instruction à la demande évite cette table, au prix d’une nouvelle lecture à chaque passage.

## Proposition de l’IA

L’assistant a proposé un décodage local avec un enum Rust et un match sur l’opcode. Il a suggéré de représenter les opérandes avec leur type exact et de séparer la lecture du calcul du coût.

## Choix pour la branche

La fonction `decoder` lit au plus trois octets à partir de `pc`, sans allocation. Elle retourne une instruction ou une faute. Par exemple, dans `02 00 43`, on lit `PushI16(67)` à l’adresse 0 et `JumpDest` à l’adresse 2.

Le [cycle B.2](https://github.com/haveneer-training/palestre/blob/master/SPEC-PBC-v1.md#b2) place le prélèvement du gaz après le décodage. La validité d’un indice de constante, d’une action ou d’une cible de saut sera donc contrôlée pendant l’exécution.

## Quand revoir ce choix

Si les mesures montrent que le décodage ralentit les boucles, comparer le temps et la mémoire avec une table par adresse. Conserver les mêmes erreurs, aux mêmes pas, et le même gaz consommé.
