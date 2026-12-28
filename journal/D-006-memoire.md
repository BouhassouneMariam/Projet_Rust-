# D-006 — Accéder à la mémoire d’un agent

- Date de proposition : 28 décembre 2026
- Responsable : Mariam
- Statut : proposée à l’équipe
- Commits associés : `Ajout de LOAD et STORE`, `Ajout de LOADX et STOREX`

## Contexte

La [spécification PBC](https://github.com/haveneer-training/palestre/blob/master/SPEC-PBC-v1.md#b3) distingue les adresses encodées sur un octet et les adresses lues sur la pile. La pile est vidée au début du tour. La mémoire de l’agent est fournie à chaque exécution.

## Options envisagées

Garder le tableau dans le moteur simplifierait les appels successifs pour un agent, mais risquerait de réutiliser la mémoire du tour précédent lors d’une autre demande. Passer le tableau de l’exécution à chaque opération rend son propriétaire explicite et permet de tester les accès sans moteur.

## Proposition de l’IA

L’assistant a proposé de réutiliser le type `Memoire` de `contrats` et de vérifier les adresses de la pile avec `u8::try_from`. Un simple `as u8` transformerait par exemple 256 en 0 et écrirait dans la mauvaise case.

## Choix pour la branche

Les lectures empruntent la mémoire en lecture seule. Les écritures ont besoin d’un emprunt modifiable. Une adresse directe de type u8 est toujours valide pour les 256 cases. Pour une adresse indirecte, vérifier les opérandes et l’adresse avant de toucher à la pile ou à la mémoire.

En match, l’arène transmet la mémoire du dernier tour validé. À distance, chaque demande fournit son propre tableau. La restauration après une faute du tour appartient à l’arène.

## Quand revoir ce choix

Si le nombre de cases change, revoir le type des adresses et les tests aux bornes avant de modifier le tableau.
