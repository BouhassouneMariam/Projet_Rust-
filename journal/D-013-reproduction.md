# D-013 — Rejouer les tests et les démonstrations avec Cargo

- Date de proposition : 28 décembre 2026
- Autrice du projet concernée : Mariam
- Statut : proposée à l’équipe
- Commit associé : `Ajout de la commande de compilation et de test`

## Contexte

L’équipe et le jury doivent pouvoir relancer les mêmes vérifications depuis une copie du dépôt. Les quatre agents sont déjà fournis. Les régénérer avant les tests masquerait un fichier absent ou une différence avec sa source.

## Options envisagées

Deux scripts, l’un pour PowerShell et l’autre pour le shell Unix, permettraient de lancer chaque commande directement mais obligeraient à maintenir les mêmes étapes deux fois. Un exemple Rust appelé par un alias Cargo demande une première compilation et fonctionne avec les outils déjà utilisés pour le projet.

## Proposition de l’IA

L’assistant a proposé un alias local au dépôt et une suite de commandes lancées avec `std::process::Command`. Chaque étape doit transmettre ses messages et arrêter la suite en cas d’échec.

## Choix pour la branche

Le lanceur vit avec les exemples de la VM pour permettre une démonstration indépendante du chargeur et du réseau. La vérification complète compile le binaire et teste tous les paquets. L’option `--locked` conserve les versions du fichier Cargo.lock. Les démonstrations lisent les agents tels qu’ils ont été livrés.

Le premier essai dans le dossier OneDrive a signalé des refus d’accès au cache incrémental. Une relance hors du bac à sable a passé les 86 tests. Pour limiter les écritures temporaires, le lanceur s’exécute en mode release et désactive la compilation incrémentale pour ses sous-commandes uniquement.

## Vérifications

Dans une copie du dépôt placée sous le projet, Cargo a combiné les deux définitions de l’alias écrites sous forme de listes. La forme texte a permis de relancer la commande dans cette copie. En remplaçant le fichier de l’agent inactif par celui du marcheur dans la copie, le test de l’agent inactif a échoué et le lanceur a renvoyé le code 1 avant les démonstrations. L’option `demo` a aussi fonctionné depuis le dossier `crates/vm`.

## Quand revoir ce choix

Quand le chargeur et le plateau seront intégrés, ajouter le match réel entre deux fichiers PBC et vérifier son résultat. Quand le serveur sera disponible, prévoir une vérification séparée du protocole à distance.
