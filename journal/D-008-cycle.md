# D-008 — Exécuter un tour et compter le gaz

- Date de proposition : 28 décembre 2026
- Autrice du projet concernée : Mariam
- Statut : proposée à l’équipe
- Commit associé : `Ajout du cycle d’exécution et du budget de gaz`

## Contexte

Le même moteur pourra exécuter deux agents ou deux requêtes successives. Chaque appel reçoit sa mémoire et son budget. L’[annexe B.2](https://github.com/haveneer-training/palestre/blob/master/SPEC-PBC-v1.md#b2) impose de décoder avant de payer et de payer avant d’agir.

## Options envisagées

Conserver le compteur, les piles et la trace dans le moteur permettrait de réutiliser des tampons. Il faudrait réinitialiser chaque champ après chaque sortie, y compris après une coupure. Créer un état local à chaque appel simplifie cette remise à zéro mais demande de réserver la trace à chaque appel, car le bilan en prend possession.

## Proposition de l’IA

L’assistant a proposé de créer un tour local, de déduire chaque coût avec `checked_sub` et de calculer la consommation par différence. Il a suggéré de tester le même programme avec les budgets 7 et 8.

## Choix pour la branche

Le moteur reçoit la mémoire par valeur et garde le gaz restant dans le tour. Seule une soustraction réussie change ce solde. Un défaut de décodage ne coûte rien. Une division par zéro consomme le coût de DIV. La trace est réservée avant la boucle avec une place par unité de gaz, car TRACE coûte une unité. Le bilan conserve les écritures effectuées avant une faute.

## Quand revoir ce choix

Si la réservation de la trace par appel pèse sur les matchs, mesurer son coût puis discuter avec l’équipe d’une interface qui permette de réutiliser le tampon après lecture du bilan.
