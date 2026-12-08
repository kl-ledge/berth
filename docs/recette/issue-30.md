# Issue #30 — icônes d'état de la barre du haut

Rendu, pas banc : Chromium de Playwright (le moteur de WebView2), vue `bar` construite, pont Tauri simulé. Le banc Windows n'a pas tourné pour cette branche.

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

## Ce qu'il reste à voir au banc

À l'écran principal à 125 % : changer le volume au clavier et dans le centre de contrôle, l'icône doit passer par 0, 1, 2 et 3 ondes ; capture de la barre agrandie, traits nets ; régler la taille de la barre (75, 110, 150 %), icônes de la zone de notification nettes.
