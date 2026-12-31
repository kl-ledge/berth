# Berth — fenêtre « Quoi de neuf » et vidéo des nouveautés

Date : 2026-12-18, révisée le 2026-12-19 · État : **maquette validée par le propriétaire le 2026-12-19, plan écrit, à construire.** Rien de cette fenêtre n'est dans l'app.

- Maquette : [`docs/mockups/whats-new-window/README.md`](../../mockups/whats-new-window/README.md) (canevas : sombre, clair, mouvement réduit, plusieurs versions, ligne de « À propos »).
- Plan : [`docs/superpowers/plans/2026-12-19-whats-new-window.md`](../plans/2026-12-19-whats-new-window.md).

Côté release, la règle et les étapes sont dans [`CONTRIBUTING.md`](../../../CONTRIBUTING.md), « Releasing », et dans `AGENTS.md`. Ce document fixe ce que la fenêtre fait.

## Intention

Une nouvelle fonctionnalité passe inaperçue : la mise à jour s'installe seule (ADR 0014) et rien ne dit ce qui a changé. Le propriétaire veut qu'une release qui apporte une fonctionnalité la fasse connaître par une courte vidéo en motion design, montrée dans une fenêtre de mise à jour au premier démarrage de la nouvelle version.

## Ce que livre une release

Une release finale avec au moins un commit `feat:` depuis le tag final précédent livre, avant `pnpm release-version` :

- `apps/berth/public/whats-new/<x.y.z>.json` : les nouveautés en français, une par ligne de la section Features du CHANGELOG ;
- `apps/berth/public/whats-new/<x.y.z>.webm` : la vidéo, 15 à 45 s, VP8 (VP9 échoue sur certaines cartes graphiques), 1280×720, 30 i/s, sans piste son, 3 Mo au plus ;
- `docs/mockups/whats-new/<x.y.z>/` : sa source (la scène et la commande qui la rend).

Une release qui ne corrige que des bugs n'en livre pas. Une pré-version `-rc` n'est pas tenue d'en livrer : elle n'est pas dans le flux de mise à jour. Le paquet ne garde qu'une vidéo, la plus récente ; les `.json` restent tous.

Format des notes :

```json
{
  "version": "0.17.0",
  "video": "0.17.0.webm",
  "poster": 1.6,
  "features": [{ "title": "Le widget Mercedes", "text": "La batterie, la charge et l'autonomie de ta Mercedes électrique…" }]
}
```

- `features` : au moins une entrée. `title` est court ; `text` est un court paragraphe, **une à trois phrases**, au tutoiement comme dans la vidéo.
- `video` : le nom du fichier de la vidéo, à côté du `.json`. Il reste dans le `.json` quand une release plus récente retire la vidéo du paquet : la fenêtre ne la cherche que si le fichier est embarqué.
- `poster` (nouveau, facultatif, 0 par défaut) : l'instant de la vidéo, en secondes, montré comme image fixe quand la vidéo ne démarre pas seule. Les scènes s'ouvrent sur un fond vide à 0 s : on choisit l'instant du carton titre (1,6 s pour la 0.17.0).

Un test Vitest vérifie chaque `.json` de `public/whats-new/` : nom de fichier égal à `version`, au moins une nouveauté, `title` et `text` non vides, `poster` positif quand il est donné.

## Quand la fenêtre s'ouvre

- `berth-core` garde dans les réglages la dernière version vue (`lastSeenVersion`, `SETTINGS_VERSION` **18**). La décision est une fonction pure de `berth-core`, testée sous Linux : version installée, dernière version vue, versions qui ont des notes (et celle dont la vidéo est embarquée) → ouvrir ou non, avec quelles notes.
- Les versions qui ont des notes sont lues au build : le `build.rs` de l'app liste `apps/berth/public/whats-new/*.json` et `*.webm`. Aucune liste à tenir à la main.
- Elle s'ouvre une fois, au premier démarrage dont la version installée est **au-dessus** de la dernière vue, et seulement si une version de l'intervalle `(dernière vue, installée]` a des notes. Elle liste les nouveautés de toutes ces versions, la plus récente en haut, et joue la vidéo embarquée si sa version est dans l'intervalle.
- **Première installation : pas de fenêtre.** Sans fichier de réglages, ou avec un fichier illisible mis de côté, la dernière version vue prend la version installée, sans rien montrer.
- **Réglages d'avant ce champ** (migrés depuis le schéma 17 ou plus ancien, `lastSeenVersion` absent) : ils comptent comme une version antérieure, sans savoir laquelle. La fenêtre montre alors les notes **les plus récentes à ou sous la version installée**, une seule version. Exemple : réglages de la 0.17.3, mise à jour vers une 0.18.1 qui ne corrige que des bugs, la 0.18.0 a des notes → la fenêtre montre la 0.18.0.
- Même version, ou version plus basse (retour en arrière) : pas de fenêtre. La dernière version vue ne descend jamais.
- Une version installée qu'on ne sait pas lire (autre chose que `x.y.z` ou `x.y.z-suffixe`) : pas de fenêtre, une ligne au journal. Une dernière version vue illisible compte comme absente.
- Une pré-version (`x.y.z-rc.N`) est sous la version finale `x.y.z`.
- La dernière version vue est écrite quand la fenêtre se ferme, ou au démarrage quand il n'y a rien à montrer. Berth arrêté pendant qu'elle est ouverte : elle revient au démarrage suivant.
- Elle s'ouvre après la barre et le dock, sur l'écran principal, centrée. Une version de débogage suit la même règle avec ses propres réglages (`Berth-dev`).
- **Plein écran : différer.** Tant qu'une fenêtre en plein écran couvre l'écran principal (le même suivi que la barre, `berth-core::bar::fullscreen`), Berth attend, puis ouvre la fenêtre quand plus rien ne le couvre. Berth arrêté entre-temps : la dernière version vue n'a pas été écrite, la fenêtre revient au démarrage suivant. La décision d'attendre reste une fonction pure de `berth-core`.

## La fenêtre

- Une fenêtre Berth réutilisée (étiquette `whats-new`), créée à la première ouverture puis cachée et montrée, sans cadre et transparente comme les réglages : la vue dessine la carte, coins de 16 px. Largeur 640 px logiques, hauteur 700 px au plus, réduite à la zone de travail moins 48 px. Sa capability ne permet que de se fermer et d'être déplacée par son en-tête.
- De haut en bas (maquette) :
  1. En-tête : logo, titre « Quoi de neuf dans Berth x.y.z » (version installée), bouton × « Fermer ».
  2. La vidéo, 16:9, sur toute la largeur moins 20 px de chaque côté, coins de 12 px. Elle garde ses couleurs (rendue en sombre) quel que soit le thème.
  3. Sous la vidéo, ses contrôles : un bouton lecture/pause (« Lire la vidéo » / « Mettre la vidéo en pause »), la barre d'avancement, le temps « 0:07 / 0:25 ».
  4. Les nouveautés : titre en gras, texte en couleur secondaire. Avec une seule version, pas d'intertitre ; avec plusieurs, un intertitre « Berth x.y.z » par version, la plus récente en haut. La liste défile quand elle dépasse la place.
  5. Pied : « À revoir dans Réglages › À propos. » à gauche, bouton « Continuer » à droite (couleur d'accent).
- Sans vidéo embarquée pour l'intervalle : pas de vidéo ni de contrôles, la liste seule.
- Fermeture : bouton ×, bouton « Continuer », touche Échap. Accessible au clavier : le focus arrive sur la fenêtre, Tab parcourt les contrôles de la vidéo, la liste et les boutons ; Espace lit ou met en pause quand le focus est sur le bouton lecture/pause.
- Mouvement : la vidéo démarre seule, sans son, et **boucle**, quand le niveau de mouvement est complet. En « Réduit » ou « Aucun », ou quand Windows coupe les animations, elle montre l'image de `poster` avec un bouton « Lire » au milieu ; le bouton la lance.
- Pas de réseau : la vidéo et les notes viennent de `dist/`, servis par `'self'`. La CSP ne change pas ; aucun `media-src` distant.

## Rouvrir depuis « À propos »

- Dans le groupe « Mises à jour » de la page « À propos », sous la ligne de mise à jour, une ligne « Quoi de neuf » : en description, le titre de la première nouveauté et sa version (« Le widget Mercedes, arrivé avec la 0.17.0. ») ; à droite, un bouton « Voir ».
- « Voir » rouvre la fenêtre sur les notes de la version installée, avec sa vidéo si elle est embarquée ; sans notes pour la version installée, sur les dernières notes embarquées sous elle. Aucune note embarquée : pas de ligne.
- Rouvrir ne change pas la dernière version vue, sauf si la fenêtre du démarrage attendait encore (plein écran) : la fermer compte alors comme l'avoir vue.

## Décidé par le propriétaire

- 2026-12-18 : rouvrir depuis « À propos » : oui. Vidéo jointe à la release GitHub : non (elle ne vit que dans l'app ; `release.yml` ne change pas). Plein écran au démarrage : différer.
- 2026-12-19, sur la maquette : image fixe choisie par `poster` ; texte d'une à trois phrases (le texte de la 0.17.0 reste tel quel) ; la vidéo boucle ; titre à la version installée, intertitres seulement à plusieurs versions ; la vidéo reste sombre en thème clair.
