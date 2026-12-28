# D-010 — Distinguer une faute de la VM d’une coupure

- Date de proposition : 28 décembre 2026
- Autrice du projet concernée : Mariam
- Statut : proposée à l’équipe
- Commit associé : `Ajout des capteurs, des actions et des tirages`

## Contexte

Le capteur peut répondre par une faute, le plateau peut refuser un déplacement et le réseau peut couper la connexion. Les trois situations ont des effets différents sur le bilan et sur la suite du programme.

## Options envisagées

Traiter chaque erreur localement obligerait à répéter la construction du bilan à plusieurs endroits. On peut aussi distinguer deux causes d’arrêt dans un type interne, au prix d’une conversion entre les erreurs de l’environnement et celles de la boucle.

## Proposition de l’IA

L’assistant a proposé de centraliser la fin du tour dans `executer` et de garder le type d’erreur choisi par l’environnement. Il a suggéré de vérifier le nombre et l’ordre des demandes dans les tests.

## Choix pour la branche

Le moteur transmet chaque demande de capteur à l’environnement, qui fournit une valeur ou une faute. Une faute laisse un bilan. Une coupure remonte directement à l’appelant sans bilan. Une action refusée dépose 0 sur la pile et compte comme tentative. Un deuxième ACT ne doit donc jamais atteindre le plateau ou le réseau. Les règles suivent les [annexes E.4 et K.6](https://github.com/haveneer-training/palestre/blob/master/SPEC-PBC-v1.md#k6).

## Quand revoir ce choix

Revoir la séparation si une version future du protocole permet de reprendre une exécution après une interruption.
