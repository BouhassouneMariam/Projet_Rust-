# D-011 — Conserver les agents de démonstration et leur source

- Date de proposition : 28 décembre 2026
- Autrice du projet concernée : Mariam
- Statut : proposée à l’équipe
- Commit associé : `Ajout de l’agent inactif et de la génération PBC`

## Contexte

Le match doit pouvoir charger deux vrais fichiers PBC. On veut aussi pouvoir expliquer les instructions et essayer les agents avec la VM avant l’intégration du chargeur et du plateau.

## Options envisagées

Écrire uniquement les fichiers binaires est rapide mais rend les modifications difficiles à relire. Un assembleur textuel permettrait de nommer des destinations mais ajouterait un langage à maintenir. Un exemple Rust peut produire les fichiers à partir de petits programmes en octets nommés.

## Proposition de l’IA

L’assistant a proposé de versionner les binaires avec leur source et de contrôler leur correspondance dans les tests. Il a suggéré de commencer par HALT et de comparer le premier fichier à l’exemple de référence du projet.

## Choix pour la branche

Les fichiers de démonstration suivent l’[annexe A](https://github.com/haveneer-training/palestre/blob/master/SPEC-PBC-v1.md#annexe-a). Ils utilisent des valeurs immédiates et une table de constantes vide. Le générateur écrit les longueurs en ordre réseau. La démonstration vérifie les fichiers avant d’exécuter leur code. Le chargement général de fichiers externes reste dans le module pbc.

## Quand revoir ce choix

Si les programmes grandissent au point de rendre les décalages de saut difficiles à relire, envisager un assembleur à étiquettes. À l’intégration, ajouter un essai du match qui passe par le chargeur réel.
