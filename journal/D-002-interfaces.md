# D-002 — Séparer le moteur de son environnement

- Date de proposition : 28 décembre 2026
- Responsable : Mariam
- Statut : proposée à l’équipe
- Commit associé : `Ajout des interfaces communes`

## Contexte

La VM demande une observation, une action ou un tirage. Pendant un match, le plateau répond. En exécution distante, le client répond et peut se déconnecter.

## Options envisagées

Le moteur pourrait choisir entre un plateau et une connexion TCP à chaque demande. Il faudrait alors connaître les deux modules pour le tester. Une interface commune demande de définir les signatures à l’avance, mais chaque environnement peut ensuite être remplacé séparément.

## Proposition de l’IA

L’assistant a proposé trois traits Rust pour le chargement, l’exécution et les rappels. Il a suggéré de tester le moteur avec des réponses fixées à l’avance.

## Choix pour la base

Le chargeur peut refuser un fichier avec `BadHeader`. Une instruction qui échoue laisse un bilan avec une faute. Une rupture de transport interrompt les échanges sans produire de bilan. Le moteur rend la mémoire à la fin de l’exécution. L’arène garde la responsabilité d’annuler les effets du tour si nécessaire.

Ces distinctions suivent [les annexes A, B, E et K](https://github.com/haveneer-training/palestre/blob/master/SPEC-PBC-v1.md) et [le format des tests](https://github.com/haveneer-training/palestre/blob/master/corpus/FORMAT.md).

## Quand revoir ce choix

Revoir les signatures si l’intégration oblige à copier le code du programme à chaque tour, à allouer dans la boucle ou à transformer une coupure en faute de la VM.
