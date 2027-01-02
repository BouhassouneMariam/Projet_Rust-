# D-017 — Synchroniser les rappels avec le client

- Date de proposition : 2 janvier 2027
- Auteur de la proposition : assistant IA, pour revue par Celhaya
- Statut : proposée
- Commits concernés : « Relayer les rappels du moteur vers le client » et « Tester le dialogue et les interruptions des rappels »

## Contexte

En K.6, chaque demande de la VM attend sa propre réponse. Une faute de capteur est une réponse valide, une coupure interrompt le calcul.

## Options envisagées

Enregistrer les demandes puis les envoyer ensemble limiterait les échanges, mais une réponse peut modifier le prochain saut. Un adaptateur synchrone conserve cet ordre au prix d’un aller-retour par demande.

## Proposition de l’IA

Implémenter Environnement sur deux flux empruntés et vérifier le type avant la charge. L’assistant a préparé cette entrée, le code et ses tests.

## Choix proposé et raisons

L’adaptateur utilise les types de contrats et ne détient aucun plateau. Le code de session décidera de la fermeture et de la réponse ERROR pour éviter les doubles envois. Les fautes de chargement ne sont jamais des lectures de capteur.

## Quand revoir ce choix

Si la sérialisation des rappels pèse sur les tests de charge, mesurer les allocations du transport et réutiliser ses tampons.
