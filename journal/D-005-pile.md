# D-005 — Stocker les valeurs de la pile

- Date de proposition : 28 décembre 2026
- Responsable : Mariam
- Statut : proposée à l’équipe
- Commit associé : `Ajout de la pile de données`

## Contexte

L’[annexe B.1](https://github.com/haveneer-training/palestre/blob/master/SPEC-PBC-v1.md#b1) limite la pile de données à 64 entiers i64. Elle commence vide à chaque tour. Les opérations ne doivent pas allouer dans la boucle de la VM.

## Options envisagées

Un Vec préalloué offre push et pop. Il faut cependant vérifier sa longueur avant chaque ajout pour éviter qu’il grandisse. Un tableau de 64 cases et un compteur imposent la limite, mais demandent de tenir à jour la hauteur.

## Proposition de l’IA

L’assistant a proposé un tableau fixe avec une hauteur privée et des tests de dépassement, de dépilement à vide et de remise à zéro.

## Choix pour la branche

La hauteur est le nombre de valeurs disponibles. Seules les cases qui la précèdent sont accessibles. Empiler écrit dans la prochaine case libre, puis augmente la hauteur. Dépiler lit le sommet avant de diminuer la hauteur. Ces deux opérations laissent la pile inchangée en cas d’erreur.

Remettre la hauteur à zéro suffit en début de tour. La pile d’appels, qui contient des adresses de retour, sera gérée séparément.

## Quand revoir ce choix

Si une future version de PBC rend la capacité configurable, comparer la taille réservée et les allocations avec un stockage dimensionné une fois au démarrage.
