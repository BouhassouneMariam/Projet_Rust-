# D-009 — Vérifier les sauts au moment de les prendre

- Date de proposition : 28 décembre 2026
- Autrice du projet concernée : Mariam
- Statut : proposée à l’équipe
- Commit associé : `Ajout des sauts relatifs et absolus`

## Contexte

Un programme peut sauter sur un octet 0x43 situé dans un opérande. Une condition fausse peut aussi éviter un saut vers une adresse invalide. Ces deux cas sont permis par l’[annexe B.4](https://github.com/haveneer-training/palestre/blob/master/SPEC-PBC-v1.md#b4).

## Options envisagées

Indexer les instructions au chargement donnerait des adresses connues à l’avance, mais exclurait des cibles autorisées et demanderait une table. Lire l’octet à chaque saut coûte un accès au code et évite cette table.

## Proposition de l’IA

L’assistant a proposé de faire avancer le compteur dès que le décodage et le paiement ont réussi. L’adresse obtenue sert de base pour le déplacement signé et d’adresse de retour pour un appel.

## Choix pour la branche

Le moteur vérifie seulement les sauts pris. Il calcule la cible relative avec une addition vérifiée ou convertit l’adresse absolue dépilée. Il lit ensuite l’octet de destination avec `get`. Une destination valide sera exécutée au prochain passage dans la boucle, avec son propre coût. RETURN reprend directement l’adresse sauvegardée.

## Quand revoir ce choix

Un changement de format imposant des frontières d’instructions aux sauts justifierait de réexaminer l’indexation.
