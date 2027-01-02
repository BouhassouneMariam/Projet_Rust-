# D-022 — Préparer les agents du match local

- Date de proposition : 2 janvier 2027
- Auteur de la proposition : assistant IA, pour revue par Celhaya
- Statut : proposée
- Commits concernés : « Borner la lecture des deux agents du match » et « Rejouer trois tours avec les agents de démonstration »

## Contexte

La commande doit charger les deux programmes avant de commencer. L’arène et le chargeur définitifs restent à intégrer par l’équipe.

## Options envisagées

Lire tout le fichier avant de contrôler sa taille est simple mais expose à une consommation mémoire arbitraire. Plafonner chaque lecture à la limite A.1 plus un octet permet de refuser un fichier trop long sans l’accepter par troncature.

## Proposition de l’IA

Séparer la préparation des agents et les règles de match. Fournir un exemple limité aux deux agents de démonstration. L’assistant a préparé cette entrée, le code et ses tests.

## Choix proposé et raisons

Le binaire peut déléguer le décodage au Chargeur. Dans l’exemple seul, les deux fichiers connus sont identifiés exactement et EnvironnementSimule refuse les actions du deuxième tour. Aucun classement ne peut être déduit de ces tours simulés.

## Quand revoir ce choix

Essai du 2 janvier 2027 — En acceptant toutes les actions, le marcheur a répété le déplacement vers le nord. L’exemple refuse donc le deuxième déplacement afin de vérifier le changement de direction au troisième tour.

Quand l’API du plateau sera connue, lui transmettre les programmes et vérifier la fin de partie sur trois tours avec Thea.
