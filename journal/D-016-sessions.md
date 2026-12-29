# D-016 — Identifier les programmes déposés par connexion

- Date de proposition : 29 décembre 2026
- Auteur de la proposition : assistant IA, pour revue par Celhaya
- Statut : proposée
- Commits concernés : « Charger les dépôts et répondre SESSION », « Borner les sessions et préserver les programmes après saturation »

## Contexte

Après OPEN, le client peut déposer plusieurs fichiers puis réutiliser un programme avec EXEC. Les sections [K.3 et K.4](https://github.com/haveneer-training/palestre/blob/master/SPEC-PBC-v1.md#k4) demandent une chaîne opaque et une empreinte du fichier. K.8 permet de poursuivre après saturation.

## Options envisagées

Utiliser l’empreinte comme clé permet de partager les dépôts identiques mais impose de définir le comportement d’un doublon à pleine capacité. Attribuer une clé séquentielle à chaque dépôt consomme une place par exemplaire et simplifie le comptage. Le plafond de 16 limite le coût des doublons.

## Proposition de l’IA

L’assistant propose un compteur local démarrant à 1 et une table associant les chaînes aux programmes. Il a préparé cette entrée, le code et les tests. La valeur de référence de HALT a été calculée indépendamment avec hashlib sur les 13 octets du fichier.

## Choix proposé et raisons

Déduire le prochain numéro de la taille de la table, car aucune session ne peut être retirée en v1. Comparer les clés comme des chaînes pour distinguer « 01 » de « 1 ». Calculer le SHA-256 du fichier complet et prendre la longueur du code dans le programme chargé. Conserver uniquement les programmes dans la connexion. Vérifier la capacité annoncée dans READY avant de solliciter le chargeur.

## Quand revoir ce choix

Un protocole avec suppression individuelle nécessiterait un compteur indépendant pour éviter les collisions. Si des essais montrent que les doublons saturent les connexions usuelles, envisager la déduplication et ajouter des tests de saturation avec des fichiers différents.
