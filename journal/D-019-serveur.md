# D-019 — Servir les clients TCP successivement

- Date de proposition : 2 janvier 2027
- Auteur de la proposition : assistant IA, pour revue par Celhaya
- Statut : proposée
- Commits concernés : « Accepter les connexions TCP en série » et « Tester la reprise du serveur et les rappels sur socket »

## Contexte

K.0 autorise une seule connexion à la fois. Une faute de dialogue ne doit pas empêcher le prochain client de se connecter.

## Options envisagées

Un thread par client éviterait le blocage par un client lent mais demanderait une limite de concurrence. Une boucle séquentielle permet de raisonner sur une seule session active à la fois.

## Proposition de l’IA

Accepter les sockets en série et fournir un nouveau moteur par connexion. L’assistant a préparé cette entrée, le code et ses tests.

## Choix proposé et raisons

La boucle distingue une erreur d’écoute du départ d’un client. Une source finie de sockets permet de tester l’arrêt du serveur sans temporisation arbitraire. Le chargeur est emprunté en lecture seule.

## Quand revoir ce choix

Si un client lent empêche les scénarios d’interopérabilité, envisager une concurrence bornée dans une décision dédiée.
