# D-015 — Séparer l’ouverture des commandes de session

- Date de proposition : 29 décembre 2026
- Auteur de la proposition : assistant IA, pour revue par Celhaya
- Statut : proposée
- Commits concernés : « Valider OPEN et répondre READY ou ERROR », « Filtrer les commandes après READY »

## Contexte

Les sections [K.3 et K.4](https://github.com/haveneer-training/palestre/blob/master/SPEC-PBC-v1.md#k4) imposent un seul OPEN avant les commandes. Une coupure ne doit pas produire de réponse. Le serveur doit encore pouvoir traiter plusieurs commandes après READY.

## Options envisagées

Une boucle avec un état explicite facilite la lecture de toutes les transitions, mais chaque tour doit distinguer ouverture et session. Deux fonctions successives permettent de terminer l’ouverture une fois pour toutes et de rendre le flux disponible uniquement après READY.

## Proposition de l’IA

L’assistant propose de rendre une connexion ouverte qui emprunte le lecteur et le rédacteur. Il propose serde_json pour vérifier les champs des objets et encoder les réponses. Il a préparé cette entrée et l’implémentation.

## Choix proposé et raisons

La première fonction traite OPEN. La connexion obtenue ne laisse passer que SUBMIT et EXEC au repos. Une erreur fatale termine la lecture de cette connexion, même si d’autres trames sont déjà disponibles. Le propriétaire du flux doit alors le fermer. Le serveur annonce 16 sessions, valeur de l’exemple K.3 à réutiliser lors du stockage des programmes. La version des règles reste indépendante du numéro de protocole.

## Quand revoir ce choix

Si les rappels conduisent à dupliquer la gestion des erreurs ou si un test autorise une commande pendant une exécution, revoir les transitions avec un état d’exécution explicite.
