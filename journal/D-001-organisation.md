# D-001 — Tester chaque partie séparément

- Date de proposition : 28 décembre 2026
- Responsable : Mariam
- Statut : proposée à l’équipe
- Commit associé : `Initialisation du projet Rust`

## Contexte

Thea doit pouvoir tester le plateau même si le serveur est en chantier. Celhaya doit pouvoir tester le protocole sans charger de vrai agent.

## Options envisagées

Un seul paquet avec des modules donne moins de fichiers à gérer. En revanche, Cargo doit compiler toute la bibliothèque pour tester un module. Un espace de travail Cargo demande plusieurs manifestes mais permet de compiler une partie avec ses seules dépendances.

## Proposition de l’IA

L’assistant a proposé de séparer les paquets et de placer les types communs dans `contrats`. Il a préparé la structure et cette première version du journal à partir de la demande de Mariam.

## Choix pour la base

Le projet utilise un espace de travail. Seul le binaire `palestre` réunit le chargeur, la VM, l’arène et le réseau. Les bibliothèques utilisent la même édition de Rust et un seul fichier Cargo.lock.

## Quand revoir ce choix

Si les tests d’un paquet obligent à compiler le code en chantier d’une autre personne, vérifier d’abord les dépendances. Si deux paquets évoluent toujours ensemble, étudier leur regroupement.
