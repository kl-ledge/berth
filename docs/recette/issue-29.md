# Recette de l'issue #29 : glissement du dock (PR #32)

Date : 2026-12-08, sur la machine du propriétaire, avec le build debug de la branche `feat/dock-show-animation` (`Berth-dev`).

Machine :
- Écran principal : 3840 × 2160 à 125 %. Bandeau du dock : 85 px physiques, fenêtre du dock sur `(1685,1995 469x165)`, plaque sur `(1729,2075 382x73)`.
- Effets d'animation Windows (`SPI_GETCLIENTAREAANIMATION`) : activés au début, remis activés à la fin.

Avant le banc : Berth installé arrêté avec l'accord du propriétaire (arbre du processus principal ; le pid annoncé, 12096, était sa garde), `--restore`, `settings.json` et `usage.json` sauvegardés. Après : build debug arrêté puis `--restore`, réglages `Berth-dev` remis (surface translucide), Berth installé relancé, `settings.json` et `usage.json` identiques à la sauvegarde (sha256).

Fenêtre de test, créée par le banc : `Pim banc`, formulaire WinForms dans son propre processus. Le script de mesure (`captures/issue-29/logs/slide.ps1`, *per-monitor v2*) déclenche l'action, puis relève à chaque tour `GetWindowRect` du dock et de la plaque, et une capture recadrée sur le dock (`1680,1980 480x180`). Les journaux sont dans `captures/issue-29/logs/` : numéro, millisecondes depuis l'action, rectangles.

## Mesures

| Cas | Surface | Résultat |
|---|---|---|
| Fenêtre agrandie (`glass-hide`) | translucide | Descend de 1995 à 2080 en ~190 ms, lent au départ et à l'arrivée, puis masqué avec la plaque. |
| Retour par le bas de l'écran (`reveal-up`) | translucide | Remonte de 2080 à 1995 en ~200 ms. |
| Pointeur qui remonte (`reveal-down`) | translucide | Redescend en ~200 ms, puis masqué. |
| Loupe : pointeur sur la coque, fenêtre agrandie (`magnify-held`) | translucide | Ne bouge pas ; la plaque suit la loupe (382 → 458 px de large). |
| Le pointeur quitte la coque (`magnify-go`) | translucide | Descend aussitôt, la plaque suit à la fois le glissement et la coque qui se resserre. |
| Bouton enfoncé sur la fenêtre de test, fenêtre agrandie (`drag-held`) | translucide | Ne bouge pas tant que le bouton est enfoncé ; masqué après le relâchement. |
| Effets d'animation coupés (`noanim-show`, `noanim-hide`) | translucide | Aucun glissement : affiché ou masqué d'un coup, sur sa place. |
| Fenêtre agrandie puis restaurée (`opaque-hide`, `opaque-show`) | opaque | Même glissement, sans plaque. |

**Plaque collée** : à chaque relevé, l'écart entre la plaque et la fenêtre du dock reste (+44, +80), à la descente, à la montée, pendant la loupe. Les captures en pleine course ne montrent aucun décalage (`glass-hide-107ms.png`, `reveal-125ms.png`).

**Constat corrigé** : au premier passage, le retour par le bas s'arrêtait 1 px plus haut. Le pointeur posé sur le bord bas se retrouvait sur la coque qui montait, et la retenue de la loupe figeait le retour. Depuis, le pointeur sur la coque ne retient qu'un masquage, jamais un retour (`slide_held`, test `the_cursor_on_the_shell_never_holds_a_return`). Le second passage le confirme : ~200 ms.

**Vu une fois** : juste après le démarrage du build, un clic sur la fenêtre de test, déjà agrandie, ne masquait pas le dock. Le même geste, plus tard, l'a masqué. Ce chemin (observation du premier plan) n'est pas touché par la PR.

## Points de la PR #35 (Max)

- **Une image du dock recule de 27 px à l'ajout d'une icône** : reproduit, dock au repos, opaque. Une icône s'ajoute, la fenêtre s'élargit et se recentre d'un coup (`1685 → 1658`, `469 → 524`) ; pendant une image, l'ancienne image (sans la nouvelle icône) s'affiche à la nouvelle place, 27 px plus à gauche (`add-icon-old-picture.png`), puis la vue se redessine (`add-icon-repainted.png`). Le glissement n'y est pour rien : dock affiché, son décalage est nul et le placement est celui d'avant.
- **La plaque garde parfois le fond précédent** : pas vu dans ces passages. Après chaque retour, la plaque montrait le fond présent (`glass-rest.png`). Pas cherché de façon ciblée.

## Captures

`captures/issue-29/` : `glass-hide-107ms`, `reveal-125ms`, `glass-rest`, `magnify-held`, `opaque-hide-107ms`, `opaque-rest`, `add-icon-old-picture`, `add-icon-repainted`.
