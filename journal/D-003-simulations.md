# D-003 — Simuler les échanges pendant le développement

- Date de proposition : 28 décembre 2026
- Responsable : Mariam
- Statut : proposée à l’équipe
- Commit associé : `Ajout des simulations pour les tests`

## Contexte

Le plateau et le serveur doivent pouvoir avancer avant que le moteur sache lire les instructions. Le premier essai du serveur doit aussi pouvoir se faire sans chargeur PBC.

## Options envisagées

Chaque module pourrait écrire ses propres simulations. Ce serait simple au début, mais les scénarios communs risqueraient de diverger. Un paquet de test partagé évite la duplication, à condition de le tenir à l’écart du binaire.

## Proposition de l’IA

L’assistant a proposé un chargeur qui reconnaît uniquement le fichier HALT et un moteur qui suit un scénario choisi par le test. Il a préparé les exemples de chaque module et vérifié les dépendances avec `cargo tree -p palestre --edges normal`.

## Choix pour la base

Déclarer `aide_tests` dans les dépendances de développement. Le faux moteur ignore le code et le budget. Ses résultats servent à vérifier les échanges, jamais à valider le coût des instructions. Les huit premiers tests passent avec cette organisation et `aide_tests` est absent des dépendances normales du binaire.

## Quand revoir ce choix

Si une simulation commence à réimplémenter le décodeur ou la facturation du gaz, remplacer ce scénario par un test d’intégration utilisant le vrai moteur. Les scénarios propres à une seule partie restent dans ses tests.
