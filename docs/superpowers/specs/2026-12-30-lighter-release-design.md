# Berth — CI et release allégées

Date : 2026-12-30 · État : approche validée par le propriétaire le 2026-12-30.

## Intention

Le propriétaire trouve la CI et la release trop lourdes et demande de prendre exemple sur Hold.

Constats sur la v0.26.0 : le même code testé trois fois (PR, `main`, tag), deux PR par release, 16 min entre le tag et la publication, dont environ 7 min de vérifications déjà passées et 6 min de construction.

## Approches

1. **Hold sans son test d'installation (retenue).** La PR de release construit l'installeur à côté des tests ; le tag le signe et le publie.
2. Retirer seulement les tests de la release : moins de scripts, mais la construction reste après le tag, et son échec se voit trop tard.
3. Hold complet, avec l'installeur installé et piloté : plus sûr, mais plus lourd qu'avant, et ce test est à écrire pour une app qui remplace la barre des tâches.

## Conception

- **Preuve par l'arbre.** Un run de PR réussi garde un artefact `tested-tree-<arbre>`. Un commit de `main` au même arbre n'est pas retesté, sauf si le cache Rust doit être refait. Au moindre doute, les tests tournent.
- **Squash.** Hold fusionne par commits de merge ; Berth garde le squash. La tête de la PR est donc demandée à GitHub, pas lue dans les parents du commit.
- **Une seule PR de release**, `chore/release-vX.Y.Z` : version, CHANGELOG, « Quoi de neuf ». `pnpm release-merge` ne fusionne que si l'arbre exact a été testé et construit.
- **Le tag** vérifie les trois preuves, signe, contrôle la signature, publie. La clé et le droit d'écriture restent dans deux jobs séparés.
- **Chaque lundi**, `main` est testé quoi qu'il arrive : nouveau Rust stable, nouveaux avis de sécurité.
- **Les tests JavaScript** tournent aussi sous Windows dans `ci-windows.yml` ; seule la release les y lançait.

## Non-objectifs

- Piloter l'installeur en CI.
- Changer la mise à jour automatique des Berth installés, ou la règle de la vidéo « Quoi de neuf ».
