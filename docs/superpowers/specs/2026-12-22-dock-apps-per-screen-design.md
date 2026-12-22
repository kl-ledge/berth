# Berth — les applications de l'écran dans chaque dock

Date : 2026-12-22 · État : **construit le 2026-12-22 (ADR [0020](../../adr/0020-dock-apps-per-screen.md)), d'après la maquette validée le même jour ; vérification sur le Windows du propriétaire à faire ([recette](../../recette/dock-apps-per-screen.md)).**

- Spec mère : [`2026-12-06-berth-shell-design.md`](2026-12-06-berth-shell-design.md), section « Dock ».
- Prolonge l'ADR [0015](../../adr/0015-dock-on-every-screen.md) (un dock sur chaque écran), qui donne la même liste à tous les docks.
- Maquette interactive : [`docs/mockups/berth-dock-screens.html`](../../mockups/berth-dock-screens.html), validée le 2026-12-22 : elle sert de référence.

## Intention

Avec un dock sur chaque écran, le propriétaire veut que celui d'un écran secondaire montre ce qui est ouvert sur cet écran, et que celui de l'écran principal continue de tout montrer.

Exemple, avec Chrome épinglé, VS Code et le terminal non épinglés, VS Code étant sur l'écran 1, le terminal sur le 2 et Chrome sur le 3 :

```
Écran 1 (principal)   [Chrome •] | [VS Code •] [Terminal •]
Écran 2               [Chrome  ] | [Terminal •]
Écran 3               [Chrome •]
                               • = ouverte
```

## Décidé par le propriétaire

- Le dock principal montre toutes les applications ouvertes.
- Les applications épinglées restent sur tous les docks.
- Un clic sur une application épinglée ouverte seulement sur un autre écran amène sa fenêtre devant, là où elle est. Il n'en ouvre pas une nouvelle.
- Berth calcule une liste par dock (approche 1 ci-dessous).
- Un réglage active ce comportement ; par défaut, rien ne change.

## Hors périmètre

- Des épinglées, un ordre ou une taille propres à chaque écran.
- Déplacer une fenêtre vers l'écran du dock cliqué, ou choisir l'écran où s'ouvre une nouvelle fenêtre.
- Filtrer le dock principal.

## Anti-objectifs

- Une fenêtre ouverte qu'aucun dock ne montre.
- Un dock secondaire dont le clic, les aperçus ou le menu contredisent ce que montre l'icône.
- Un travail permanent en arrière-plan pour surveiller les fenêtres.

## Comportement

### Réglage

Page Dock, sous « Écrans », visible seulement avec « Tous les écrans » :

- Libellé : « Applications ouvertes ». Choix : « Toutes » (défaut) / « Celles de l'écran ».
- Description : « Le dock de l'écran principal les montre toujours toutes. »
- Le choix est gardé si l'on repasse à « Écran principal ».

La suite décrit « Celles de l'écran ». Avec « Toutes », tout reste comme aujourd'hui.

### Ce que montre un dock secondaire

Sauf mention contraire, les points de cette section et des suivantes sont des choix de l'agent.

- Les épinglées et leurs séparateurs, dans l'ordre commun, puis les applications non épinglées qui ont au moins une fenêtre sur cet écran.
- Le point « ouverte » : l'application a une fenêtre sur cet écran. L'état « active » : la fenêtre au premier plan est sur cet écran.
- Épingler une application, y compris en la glissant, vaut pour tous les docks, comme aujourd'hui.

### L'écran d'une fenêtre

- C'est celui qui contient la plus grande partie de la fenêtre. L'icône change donc de dock pendant le glisser, dès que la fenêtre passe majoritairement de l'autre côté.
- Une fenêtre réduite garde l'écran où elle était.
- Une fenêtre dont l'écran est inconnu n'apparaît que dans le dock principal.
- Si un écran est débranché, les fenêtres sont relues et suivent l'écran où Windows les a mises.
- La fenêtre des réglages de Berth suit la même règle que les autres.

### Clic, aperçus et menu

Une seule règle donne les **fenêtres visées** : celles de l'application sur l'écran du dock ; s'il n'y en a aucune, toutes ses fenêtres. Le dock principal vise toujours toutes les fenêtres.

- **Clic** : comme aujourd'hui, sur les fenêtres visées. Mais une fenêtre située sur un autre écran que celui d'un dock secondaire n'est jamais réduite par ce dock, seulement amenée devant.
- **Aperçus** : les fenêtres visées, à partir de deux.
- **Menu** : la liste montre les fenêtres visées. « Fermer » ne ferme que celles de l'écran du dock ; il n'est pas proposé si l'application n'en a aucune sur cet écran. « Nouvelle fenêtre » ne change pas.

### Attention et invite UAC

- La pastille d'attention s'affiche sur le dock principal et sur celui de l'écran où se trouve la fenêtre qui la demande. Un dock masqué ne revient que s'il porte lui-même une pastille.
- L'invite UAC reste sur tous les docks et les fait tous revenir, où que soit sa fenêtre : la perdre est le défaut que l'ADR 0019 a corrigé.

## Approches

1. **Une liste par dock, calculée par `berth-core` (choisie).** Une seule règle pour l'affichage, le clic, les aperçus et le menu, testable sans Windows. Coût : la forme des données envoyées aux docks change.
2. **Chaque vue filtre une liste commune.** Moins de changement dans l'affichage, mais la règle existe en double, car le clic et les aperçus sont traités en Rust.
3. **Relire les positions à intervalle régulier.** Attrape tous les déplacements, avec un retard et un travail permanent.

## Où vit quoi

- **`berth-shell`** : donne l'écran d'une fenêtre, avec le même identifiant stable que `monitors()`. `MonitorFromWindow` rend, pour une fenêtre réduite, l'écran de son rectangle d'avant la réduction.
- **`berth-core`** :
  - réglage `dockApps`, `"all"` (défaut, et toute valeur inconnue) ou `"screen"` ; schéma 18 → 19 ;
  - `RunningApp` porte l'écran et l'attention de chacune de ses fenêtres, et l'écran de la fenêtre au premier plan est connu ;
  - les éléments sont calculés par écran, y compris pour `dock_targets` et la réapparition dans `dock_placement` ;
  - la règle des fenêtres visées est une fonction pure.
- **`apps/berth/src-tauri`** :
  - `ShellEvent::ForegroundMoved`, ignoré aujourd'hui dans `app/events.rs`, demande une relecture seulement quand l'écran de la fenêtre a changé : l'événement arrive à chaque pas d'un glisser ;
  - une relecture suit aussi un changement d'écrans et un déplacement de la fenêtre des réglages, que les événements du shell ne couvrent pas ;
  - clic, aperçus, liste et fermeture reçoivent l'écran du dock d'origine. Il vient de la fenêtre appelante, ou de la cible du menu pour les commandes lancées depuis le menu.
- **Vues React** : chaque dock affiche la liste de son écran ; la page Dock gagne la ligne de réglage.

La forme exacte des types est laissée au constructeur. Un ADR 0020 enregistre la décision, et la spec mère est mise à jour.

## Limite connue

Si un programme déplace lui-même une fenêtre qui n'est pas au premier plan, l'icône ne change de dock qu'à la relecture suivante (changement de premier plan, fenêtre ouverte ou fermée).

## Vérification

- Tests de `berth-core` : l'exemple ci-dessus ; une application sur deux écrans ; épinglée ouverte ailleurs ; écran inconnu ; fenêtres visées ; attention et UAC par dock ; migration 18 → 19 ; « Toutes » inchangé.
- Tests des vues : liste propre à chaque dock ; ligne de réglage masquée avec « Écran principal ».
- Sur le Windows du propriétaire, avec la version publiée : glisser une fenêtre d'un écran à l'autre ; Win+flèches ; réduire puis rouvrir depuis un dock secondaire ; clic, aperçus et « Fermer » avec une application sur deux écrans ; débrancher un écran.
