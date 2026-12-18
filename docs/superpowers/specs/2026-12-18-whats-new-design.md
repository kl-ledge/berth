# Berth — fenêtre « Quoi de neuf » et vidéo des nouveautés

Date : 2026-12-18 · État : **à construire.** Règle de release décidée par le propriétaire le 2026-12-18 ; rien de cette fenêtre n'est dans l'app. Maquette : à faire, à valider par le propriétaire avant le plan.

Côté release, la règle et les étapes sont dans [`CONTRIBUTING.md`](../../../CONTRIBUTING.md), « Releasing », et dans `AGENTS.md`. Ce document fixe ce que la fenêtre fait.

## Intention

Une nouvelle fonctionnalité passe inaperçue : la mise à jour s'installe seule (ADR 0014) et rien ne dit ce qui a changé. Le propriétaire veut qu'une release qui apporte une fonctionnalité la fasse connaître par une courte vidéo en motion design, montrée dans une fenêtre de mise à jour au premier démarrage de la nouvelle version.

## Ce que livre une release

Une release finale avec au moins un commit `feat:` depuis le tag final précédent livre, avant `pnpm release-version` :

- `apps/berth/public/whats-new/<x.y.z>.json` : les nouveautés en français, une par ligne de la section Features du CHANGELOG ;
- `apps/berth/public/whats-new/<x.y.z>.webm` : la vidéo, 15 à 45 s, VP9, 1280×720, 30 i/s, sans piste son, 3 Mo au plus ;
- `docs/mockups/whats-new/<x.y.z>/` : sa source (la scène et la commande qui la rend).

Une release qui ne corrige que des bugs n'en livre pas. Une pré-version `-rc` n'est pas tenue d'en livrer : elle n'est pas dans le flux de mise à jour. Le paquet ne garde qu'une vidéo, la plus récente ; les `.json` restent tous.

Format des notes :

```json
{
  "version": "0.17.0",
  "video": "0.17.0.webm",
  "features": [{ "title": "Batterie au survol", "text": "Posez le pointeur sur l'icône de la batterie pour lire sa charge." }]
}
```

## Quand la fenêtre s'ouvre

- `berth-core` garde dans les réglages la dernière version vue (`lastSeenVersion`). La décision est une fonction pure de `berth-core`, testée sous Linux : version installée, dernière version vue, versions qui ont des notes → ouvrir ou non, et quelles notes.
- Elle s'ouvre une fois, au premier démarrage dont la version installée est **au-dessus** de la dernière vue, et seulement si une version de l'intervalle `(dernière vue, installée]` a des notes. Elle liste les nouveautés de toutes ces versions, la plus récente en haut, et joue la vidéo embarquée si sa version est dans l'intervalle.
- **Première installation : pas de fenêtre.** Sans fichier de réglages, la dernière version vue prend la version installée, sans rien montrer. Un fichier de réglages qui existait avant ce champ (migré depuis le schéma 16) compte comme une version antérieure : la fenêtre s'ouvre si la version installée a des notes.
- Même version, ou version plus basse (retour en arrière) : pas de fenêtre. La dernière version vue ne descend jamais.
- La dernière version vue est écrite quand la fenêtre se ferme, ou au démarrage quand il n'y a rien à montrer. Berth arrêté pendant qu'elle est ouverte : elle revient au démarrage suivant.
- Elle s'ouvre après la barre et le dock, sur l'écran principal, centrée. Une version de débogage suit la même règle avec ses propres réglages (`Berth-dev`).

## La fenêtre

- Une fenêtre Berth réutilisée (étiquette `whats-new`), au style des réglages, avec sa propre capability : elle ne peut que lire ses notes et se fermer.
- Titre « Quoi de neuf dans Berth x.y.z », la vidéo, puis la liste des nouveautés (titre en gras, une phrase).
- Fermeture : bouton × , bouton « Continuer », touche Échap. Accessible au clavier : le focus arrive sur la fenêtre, Tab parcourt la vidéo, la liste et les boutons, et la vidéo a des contrôles lisibles au clavier (lecture/pause à Espace).
- Mouvement : la vidéo démarre seule, sans son, quand le niveau de mouvement est complet. En « Réduit » ou « Aucun », ou quand Windows coupe les animations, elle reste sur sa première image avec un bouton « Lire ».
- Pas de réseau : la vidéo et les notes viennent de `dist/`, servis par `'self'`. La CSP ne change pas ; aucun `media-src` distant.

## À construire

1. La maquette de la fenêtre (clair et sombre), validée par le propriétaire.
2. Un plan sous `docs/superpowers/plans/`, avec le champ de réglages (`SETTINGS_VERSION` 17 et son bras de migration), la fonction de décision et ses tests, la fenêtre, sa capability et ses commandes, le bouton « Quoi de neuf » de « À propos », et l'attente du plein écran.
3. `tools/render/whats-new.cjs <x.y.z>` : rendre la scène en WebM, image par image avec Playwright puis `ffmpeg` (écrit avec la vidéo de la 0.17.0).

## Décidé par le propriétaire (2026-12-18)

- **Rouvrir depuis « À propos » : oui.** La page « À propos » des réglages porte un bouton « Quoi de neuf » qui rouvre la fenêtre sur la version installée : ses notes, et sa vidéo si elle est embarquée (le paquet n'en garde qu'une, la plus récente). Sans notes pour la version installée, le bouton montre les dernières notes embarquées. Rouvrir ne change pas la dernière version vue.
- **Vidéo jointe à la release GitHub : non.** Elle ne vit que dans l'app ; `release.yml` ne change pas.
- **Plein écran au démarrage : différer.** Quand une application occupe tout un écran au premier plan au moment où la fenêtre devrait s'ouvrir, Berth attend qu'elle quitte le plein écran ou le premier plan, puis ouvre la fenêtre. Berth arrêté entre-temps : la dernière version vue n'a pas été écrite, la fenêtre revient au démarrage suivant. La détection du plein écran est dans `berth-shell` ; la décision d'attendre reste une fonction pure de `berth-core`.
