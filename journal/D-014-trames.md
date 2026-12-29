# D-014 — Cadrage binaire du serveur

- Date de proposition : 29 décembre 2026
- Auteur de la proposition : assistant IA, pour revue par Celhaya
- Statut : proposée
- Commits concernés : « Lire les trames binaires et contrôler les longueurs », « Écrire les réponses binaires et vider le tampon »

## Contexte

Le serveur doit échanger des messages selon [K.0 à K.3](https://github.com/haveneer-training/palestre/blob/master/SPEC-PBC-v1.md#k2).
TCP peut livrer un en-tête en plusieurs lectures. Un client peut aussi annoncer une taille excessive ou se déconnecter pendant la lecture. K.8 distingue ces situations.

## Options envisagées

- Les fichiers et FIFO texte facilitent la lecture manuelle, mais imposent le traitement des lignes bornées et du PBC hexadécimal. Les FIFO interactives demandent un environnement POSIX.
- TCP binaire transporte directement le PBC et fonctionne aussi sous Windows. Il faut gérer les lectures partielles et les longueurs gros-boutistes.
- Pour TCP, travailler directement avec TcpStream simplifie la signature. Accepter Read et Write permet en plus de reproduire précisément une coupure ou une écriture partielle sans ouvrir de port.

## Proposition de l’IA

L’assistant a proposé TCP séquentiel, un module de cadrage sur Read et Write et des tests en mémoire. Il a préparé cette entrée et le code. Les plafonds et le traitement des coupures viennent de K.2 et K.8.

## Choix proposé et raisons

Lire le type et la taille avant de réserver le corps. Reconnaître tous les types de K.3 pour que la session puisse ensuite distinguer un type inconnu d’un message interdit dans son état. Garder les octets intacts jusqu’au décodage applicatif. Séparer fin de flux, erreur de transport et cadrage invalide pour éviter de répondre à une coupure. Vider le tampon après chaque réponse pour que le client puisse répondre immédiatement.

## Quand revoir ce choix

Si un groupe partenaire ne dispose que des FIFO, envisager un second codage partageant la même gestion de session. Si les mesures montrent que les allocations par rappel sont coûteuses, passer à un tampon réutilisable en conservant les tests de limites.
