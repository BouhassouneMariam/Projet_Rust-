# D-021 — Tester la VM sans le chargeur définitif

- Date de proposition : 2 janvier 2027
- Auteur de la proposition : assistant IA, pour revue par Celhaya
- Statut : proposée
- Commits concernés : « Relier le serveur à la VM avec un chargeur injectable » et « Comparer les résultats de la VM locale et distante »

## Contexte

Le chargeur PBC de Thea n’est pas encore dans dev. La VM de Mariam et le serveur peuvent déjà être testés ensemble.

## Options envisagées

Un chargeur provisoire dans le binaire risquerait de masquer les fichiers refusés. Un exemple Cargo réservé au développement rend la limite explicite et partage la même fonction de lancement.

## Proposition de l’IA

Injecter le chargeur dans la fonction qui associe le serveur à vm::Vm. Conserver aide_tests en dépendance de développement. L’assistant a préparé cette entrée, le code et ses tests.

## Choix proposé et raisons

La démonstration TCP accepte uniquement HALT via ChargeurSimule. Les tests de calcul injectent des programmes connus et comparent les bilans locaux et distants. Ils ne valident pas le format du fichier.

## Quand revoir ce choix

Dès que pbc fournit un Chargeur, le passer depuis main et rejouer le corpus complet sur le binaire release.
