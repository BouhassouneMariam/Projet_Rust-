# D-018 — Isoler chaque exécution distante

- Date de proposition : 2 janvier 2027
- Auteur de la proposition : assistant IA, pour revue par Celhaya
- Statut : proposée
- Commits concernés : « Valider EXEC et transmettre le bilan du moteur » et « Vérifier les bornes et le rejeu de plusieurs exécutions »

## Contexte

K.4 à K.8 autorisent plusieurs exécutions du même programme. Le client fournit à chaque fois toute la mémoire.

## Options envisagées

Conserver le dernier bilan faciliterait l’inspection mais risquerait de réutiliser sa mémoire. Construire une demande indépendante rend la durée de vie des données explicite.

## Proposition de l’IA

Valider la demande avant l’appel du moteur, emprunter le programme, puis convertir le bilan dans le module réseau. L’assistant a préparé cette entrée, le code et ses tests.

## Choix proposé et raisons

Seul le programme reste chargé. Le moteur détermine le gaz et les fautes. Un rappel interrompu termine la connexion sans RESULT. Une session absente permet une nouvelle demande. La restauration du plateau relève de l’arène locale.

## Quand revoir ce choix

Revoir le découpage si l’ajout d’un transport nécessite de dupliquer la validation ou si les tests de rejeu divergent.
