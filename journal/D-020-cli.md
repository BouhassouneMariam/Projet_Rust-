# D-020 — Analyser les commandes du binaire

- Date de proposition : 2 janvier 2027
- Auteur de la proposition : assistant IA, pour revue par Celhaya
- Statut : proposée
- Commits concernés : « Analyser les commandes exec et match » et « Distinguer erreurs d’usage et services non raccordés »

## Contexte

Le jury doit distinguer une erreur de syntaxe d’un service en attente d’intégration. Les chemins des agents peuvent contenir des espaces.

## Options envisagées

Clap génère l’aide et les erreurs mais ajoute une dépendance. Pour deux formes fixes, une correspondance sur les arguments suffit et se teste sans lancer de serveur.

## Proposition de l’IA

Analyser les arguments système avec std et conserver les chemins en PathBuf. L’assistant a préparé cette entrée, le code et ses tests.

## Choix proposé et raisons

Utiliser SocketAddr pour une adresse IP explicite avec port et un nombre de tours strictement positif. Trois tours par défaut pour la démo de l’équipe. Le mode TCP est le seul transport annoncé. Ne jamais substituer les simulations au lancement normal.

## Quand revoir ce choix

Si le nombre d’options augmente ou si une résolution DNS est demandée, réexaminer le parseur et les tests d’usage.
