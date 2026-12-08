# Issue #30 — icônes d'état de la barre du haut

Deux vérifications : des rendus (Chromium de Playwright, vue `bar` construite, pont Tauri simulé), puis le banc Windows du propriétaire le 8 décembre 2026 (build de debug de la branche, WebView2 réel, vraies icônes de la zone de notification).

## Planches

`node tools/render/bar-icons.cjs <sortie.png>` : la droite de la barre (icônes épinglées de la zone de notification, puis volume, réseau, batterie) aux écrans à 100, 125 et 150 % fois une barre à 75, 100, 110 et 150 %, puis le haut-parleur (muet, 0, 20, 50, 90 %) et le Wi-Fi (1 à 4 barres, hors ligne). Chaque capture est agrandie 4 fois, pixel pour pixel. Les icônes de la zone de notification sont des images bitmap à la taille que Windows donne aux applications pour l'écran (16, 20 ou 24 px), avec des traits d'un pixel.

- Avant (`main` à 4746c5d) : [`captures/issue-30/bar-icons-before.png`](captures/issue-30/bar-icons-before.png). Le haut-parleur est le même à tous les niveaux ; les traits droits tombent sur deux rangées de pixels ; à une barre de 110 %, les icônes de 20 px sont étirées à 22.
- Après : [`captures/issue-30/bar-icons-after.png`](captures/issue-30/bar-icons-after.png).

## Mesure

Part des pixels gris (ni fond ni trait, seuil 30 à 225 sur 255) dans les pictogrammes d'état, volume à 90 %, câble, batterie à 80 %, blanc sur noir. Les trois ondes et les diagonales du haut-parleur restent lissées : c'est le plancher.

| Écran | Barre 75 % | 90 % | 100 % | 110 % | 125 % | 150 % |
|---|---|---|---|---|---|---|
| 100 %, avant | 78 % | 74 % | 71 % | 70 % | 62 % | 17 % |
| 100 %, après | 43 % | 34 % | 31 % | 35 % | 21 % | 19 % |
| 125 %, avant | 64 % | 59 % | 64 % | 62 % | 50 % | 48 % |
| 125 %, après | 43 % | 33 % | 21 % | 21 % | 21 % | 17 % |
| 150 %, avant | 71 % | 56 % | 17 % | 52 % | 47 % | 46 % |
| 150 %, après | 35 % | 21 % | 19 % | 18 % | 17 % | 13 % |

## Banc, 8 décembre 2026

Écran principal 3840 × 2160 à 125 % (barre de 40 px), écran portrait 2160 × 3840 à 150 % (barre de 48 px). Le propriétaire a donné son accord dans la session de Lu pour arrêter son Berth installé.

Préparation, puis remise en état :

- `settings.json` et `usage.json` du Berth installé et `settings.json` de `Berth-dev` sauvegardés, sha256 `9e0c3d71…`, `5be2f021…`, `de0b8840…`. Volume noté : 30 %, son actif.
- Berth installé (pid 33568, le principal, pas la garde 34124) arrêté avec `taskkill /F /T`, puis `--restore` : barres des tâches natives revenues. Build de debug lancé par `tools/win/berth-win run`.
- À la fin : debug arrêté par `berth-win stop`, `settings.json` de `Berth-dev` remis, `--restore` du debug, Berth installé relancé (pid 32416 et sa garde). Les trois fichiers ont relu le même sha256 que la sauvegarde. Volume relu à 30 %, son actif. Premier plan rendu à la fenêtre qui l'avait.

Le volume est réglé par l'API du point de terminaison audio (`IAudioEndpointVolume`, script PowerShell hors dépôt), comme le ferait le clavier ou une autre application : Berth le lit par la même notification.

| # | Vérification | Attendu | Observé | Capture |
|---|---|---|---|---|
| 1 | Volume à 0, 20, 50, 90 %, puis muet, aux deux écrans | Aucune onde, puis 1, 2 et 3 ondes ; une croix en muet ; changement dès que le volume bouge | Conforme sur les deux barres, moins de 1,5 s après chaque réglage | `bench-levels-125.png`, `bench-levels-150.png` |
| 2 | Netteté à 125 et 150 %, capture agrandie | Traits droits sur des pixels entiers | Haut-parleur, câble et barres des icônes nets agrandis ×10 (125 %) et ×8 (150 %) ; seules les ondes (des courbes) sont lissées | `bench-levels-125.png`, `bench-levels-150.png` |
| 3 | Curseur du centre de contrôle poussé vers la droite | L'icône de la barre et celle du curseur passent à trois ondes | Volume relu à 88 %, trois ondes aux deux endroits | `bench-cc-slider.png` |
| 4 | Taille de barre 75, 110, 150 % (réglage de `Berth-dev`), aux deux écrans | Pictogrammes et icônes de la zone de notification nets | Nets à chaque taille à la capture ×2 ; agrandies ×8 à 110 % sur l'écran à 125 %, les icônes de la zone de notification gardent des bords francs (avant : étirées de 20 à 22 px) | `bench-bar-sizes.png` |

Pas fait : la touche de volume du clavier. Elle aurait demandé d'envoyer une touche avec une fenêtre au premier plan qui n'était pas celle du banc. Elle passe par la même notification que le réglage du test 1.
