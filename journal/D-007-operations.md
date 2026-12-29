# D-007 — Calculer avec les valeurs de la pile

- Date de proposition : 28 décembre 2026
- Responsable : Mariam
- Statut : proposée à l’équipe
- Commit associé : `Ajout des opérations arithmétiques`

## Contexte

La [table B.3](https://github.com/haveneer-training/palestre/blob/master/SPEC-PBC-v1.md#b3) distingue les opérations à un et à deux arguments. Sur la pile [8, 3], SUB doit donner 5. La machine doit aussi traiter les limites des entiers signés de la même façon en mode debug et en mode release.

## Options envisagées

Chaque instruction pourrait dépiler ses arguments puis empiler son résultat. Il faudrait vérifier à chaque fois l’ordre de lecture et les valeurs manquantes. Deux fonctions communes dans la pile permettent de faire ces contrôles une seule fois, au prix d’un passage de fonction en argument.

## Proposition de l’IA

L’assistant a proposé de lire les dernières cases de la pile, de calculer le résultat puis de modifier la hauteur seulement en cas de succès. Il a suggéré les opérations wrapping de Rust et un contrôle du diviseur avant DIV et MOD.

## Choix pour la branche

Une opération unaire remplace le sommet. Une opération binaire lit les deux dernières cases dans l’ordre a puis b, remplace a par le résultat et réduit la hauteur de un. Une faute laisse la pile intacte. Le futur moteur reste chargé du prélèvement du gaz avant l’opération.

## Quand revoir ce choix

Si une instruction doit produire plusieurs résultats ou modifier autre chose que la pile, vérifier si une méthode dédiée est plus simple que l’extension de ces deux fonctions.
