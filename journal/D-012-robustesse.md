# D-012 — Reproduire les erreurs d’exécution sur des programmes variés

- Date de proposition : 28 décembre 2026
- Autrice du projet concernée : Mariam
- Statut : proposée à l’équipe
- Commit associé : `Ajout des tests de robustesse sur deux octets`

## Contexte

Les tests de chaque instruction donnent un résultat attendu pour un cas précis. Il reste à vérifier comment la VM réagit quand le code est incomplet, mélange des instructions et des octets inconnus ou revient sur une adresse déjà visitée.

## Options envisagées

Une bibliothèque de tests de propriétés pourrait produire des entrées variées et réduire les exemples en échec. Une énumération de toutes les entrées de deux octets se relit facilement et reste rapide. Elle couvre peu de programmes longs, d’où l’intérêt de compléter cette approche par des programmes générés et des modifications ciblées des agents.

## Proposition de l’IA

L’assistant a proposé de comparer deux exécutions avec les mêmes entrées, y compris les appels à l’environnement, et de vérifier que les traces et les appels tiennent dans le gaz facturé. Il a suggéré de conserver des graines fixes pour retrouver un cas en échec.

## Choix pour la branche

Les tests se lancent avec Cargo sans ajouter de dépendance. Pour chaque entrée, on fournit la même mémoire et les mêmes réponses. Les tests de robustesse portent sur le code déjà extrait du fichier. Le rejet des en-têtes relève du chargeur et la restauration du plateau relève de l’arène. Ces limites suivent le [format des tests publics](https://github.com/haveneer-training/palestre/blob/master/corpus/FORMAT.md).

## Quand revoir ce choix

Si les entrées en échec deviennent difficiles à simplifier à la main, essayer la réduction automatique de cas de test. Conserver chaque anomalie corrigée sous forme d’un test court avec le résultat attendu.
