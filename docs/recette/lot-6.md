# Recette du lot 6 : placement des fenêtres avec marge

Date : 2026-12-07, entre 17:40 et 18:15, sur la machine du propriétaire, banc donné par Nova.

Machine :
- Windows 26H2.
- Écran principal (`DISPLAY2`) : 3840 × 2160 à 125 %, à l'origine.
- Écran portrait (`DISPLAY1`) : 2160 × 3840 à 150 %, à x = −2160.

Outils :
- `tools/win-test/bt` ;
- la sonde `probe --window <hwnd>` et `--place`, qui lit le rectangle de la fenêtre et son cadre visible DWM ;
- une aide du banc qui relit `SPI_GETWINARRANGING`, glisse avec une pause réglable, capture pendant le glisser et tue le build de debug pendant un glisser.

Fenêtres de test, toutes créées par le banc (formulaires WinForms lancés par PowerShell) :
- `berth-lot6-dpi` : redimensionnable, qui gère l'échelle écran par écran (*per-monitor v2*) ;
- `berth-lot6-fixed` : de taille fixe ;
- `berth-lot6-max` : agrandie avant le lancement de Berth, puis gardée en fond pour que les captures ne montrent aucune fenêtre du propriétaire ;
- `berth-lot6-test` : redimensionnable, sans gestion de l'échelle (voir le constat 1).

Précautions :
- Avant chaque touche ou glisser, `bt fg` devait rendre le hwnd d'une fenêtre de test.
- Avant chaque clic, la fenêtre sous le point devait être une fenêtre de test ou une fenêtre de Berth.
- Un seul point a été refusé : un widget de Berth recouvert par une fenêtre Tauri d'un autre processus. Rien n'y a été envoyé ; la marge a été changée dans les réglages de debug à la place.

Avant le banc :
- Berth installé et sa garde arrêtés par leur chemin, puis `--restore`.
- Réglages de debug sauvegardés (`settings.json`, sha256 `de0b8840…`).
- Presse-papiers sauvegardé.
- Valeurs relevées :

  | Réglage | Valeur |
  |---|---|
  | Ancrage de Windows (`SPI_GETWINARRANGING`) | activé (1) |
  | Zones de travail (`bt mon`) | `[0,40 3840x2035]` et `[-2160,48 2160x3792]` |
  | Masquage automatique | actif |

Après le banc :
- Build de debug arrêté, puis `--restore`.
- Réglages de debug remis à l'identique (même sha256).
- Presse-papiers inchangé (même image) ; il n'a pas été réécrit.
- Fenêtres de test fermées et leurs processus terminés.
- Berth installé relancé tel quel.
- État de référence retrouvé : mêmes zones de travail, masquage automatique actif, ancrage de Windows à 1.

## Build recetté

Build de debug du banc (identité `dev.berth.app.dev`) construit depuis `274b4d4`, branche feat/lot-6.

## Résultats

Mesures en pixels physiques, sur le cadre visible DWM. Sur le principal, la zone libre va de y = 40 (sous la barre) à y = 2075 (haut du dock).

| # | Scénario | Attendu | Observé | Capture |
|---|---|---|---|---|
| 1 | Ctrl Alt ← et → sur le principal (125 %) | 12 px des bords, de la barre et du dock ; moitiés égales | Gauche `(12,52 1902x2011)`, droite `(1926,52 1902x2011)` : 12 px partout, y compris entre les moitiés et au-dessus du dock (2063 + 12 = 2075). Marge 0 : `(0,40 1920x2035)` et `(1920,40 1920x2035)`. Marge 24 : 30 px partout, `(30,70 1875x1975)` et `(1935,70 1875x1975)` | preuve : sonde |
| 2 | Ctrl Alt ↑ et ↓ | Remplir ; centrer en gardant la taille | Remplir : `(12,52 3816x2011)`. Centrer une fenêtre 984 × 692 : `(1428,711)`, soit (3840 − 984) / 2 et 40 + (2035 − 692) / 2 | preuve : sonde |
| 3 | Ctrl Alt U I J K | Quatre quarts, 12 px entre eux | `(12,52 1902x999)`, `(1926,52 1902x999)`, `(12,1063 1902x1000)`, `(1926,1063 1902x1000)` : 12 px entre les quarts | preuve : sonde |
| 4 | Le même sur le portrait (150 %) | 15 px | Gauche `(-2145,63 1057x3762)`, droite `(-1073,63 1058x3762)`, quarts à 15 px. Pas de dock sur cet écran : la zone libre descend jusqu'en bas (3825 + 15 = 3840) | preuve : sonde |
| 5 | Fenêtre agrandie, puis Ctrl Alt ← | Restaurée, puis posée | **Défaut** : premier appui `(11,43 1904x2021)` au lieu de `(12,52 1902x2011)`. Le second appui est juste. Voir le constat 2 | preuve : sonde |
| 6 | Fenêtre de taille fixe, puis Ctrl Alt U | Centrée dans le quart | 584 × 392 à `(671,355)`, au centre du quart haut gauche. Quart bas droit : `(2585,1367)`. Remplir : `(1628,861)`. Taille gardée | preuve : sonde |
| 7 | Glisser par la barre de titre | Aperçu, puis la place | Bord droit : aperçu affiché pendant le glisser, puis moitié droite exacte. Haut (pointeur à y = 2) : remplir. Coin haut droit : quart. Bord gauche partagé avec le portrait : pas de place après 100 ms, moitié gauche après 700 ms. Redimensionner par le bord droit : rien n'est placé | `l6-07-preview-right.png` |
| 8 | Ancrage de Windows coupé | Pas de barre d'ancrage de Windows en haut | `SPI_GETWINARRANGING` = 0 pendant que Berth tourne ; pas de barre d'ancrage au glisser vers le haut ; 1 après chaque arrêt | `l6-08-top-fill.png` |
| 9 | Fenêtre agrandie | Sous la barre jusqu'en bas ; dock masqué ; révélé par le bas ; rendu à la restauration | Cadre `(0,40 3840x2120)`. Dock et sa plaque cachés. Pointeur à y = 2159 : dock visible ; pointeur remonté à 1500 : caché. Restaurer : **défaut** dans un cas, voir le constat 3 | preuve : `bt wins` |
| 10 | Tuiles de widgets | Aucune sous le dock | Les tuiles du principal s'arrêtent à y = 898, loin du dock (2075). La disposition de debug n'a aucune tuile près du bas : la règle n'est pas mise à l'épreuve ici. Les tests de `berth-core` la couvrent | preuve : `bt wins` |
| 11 | Menu de l'application active, « Ancrer à gauche » | La moitié gauche | `(12,52 1902x2011)` ; le premier plan revient à la fenêtre de test. Le menu affiche les raccourcis Ctrl Alt ← et → | `l6-11-appmenu.png` |
| 12 | Plantage pendant un glisser, aperçu affiché | L'aperçu disparaît ; la garde rend l'ancrage et la barre native | Application de debug tuée par son pid, bouton toujours tenu : l'aperçu disparaît. Journal : `guard: parent exited, restored 4 action(s)`. Ancrage relu à 1, barre native revenue, plus aucun processus de debug | `l6-12-crash-before.png`, `l6-12-crash-after.png` |
| 13 | Fenêtre agrandie avant le lancement | Au démarrage, jusqu'en bas ; à l'arrêt, au-dessus de la barre native | Avant : `(0,0 3840x2100)`. Berth lancé : `(0,40 3840x2120)`. Après le plantage du scénario 12, puis après une sortie normale par « Quitter Berth » : `(0,0 3840x2100)`. La sortie normale journalise `arranging: Windows' snapping given back` | preuve : sonde |
| 14 | Win+← → ↑ ↓ | Moitiés, agrandir, restaurer puis réduire | Les quatre raccourcis sont refusés à l'inscription : l'Explorateur les garde (journal : `placement: Win+← could not be registered`). Win+↑ agrandit et Win+↓ restaure puis réduit, parce que Windows les traite lui-même. **Win+← et → ne font rien** tant que l'ancrage de Windows est coupé. Voir le constat 4 | preuve : sonde, journal |

## Constats

1. Une fenêtre qui ne gère pas l'échelle (WinForms sous PowerShell 5.1) arrive à 1 px près : en haut, au milieu et au-dessus du dock. Windows convertit ses coordonnées depuis l'échelle 125 % et les arrondit. Une fenêtre *per-monitor v2* arrive au pixel près. Ce n'est pas un défaut de Berth.
2. Défaut : la première place d'une fenêtre agrandie reprend les bords invisibles de l'état agrandi (9 px de chaque côté, haut compris) au lieu de ceux de la fenêtre restaurée (8, 0, 8, 8). Ces bords ne se lisent qu'après la restauration.
3. Défaut : le dock reste caché quand on restaure une fenêtre qui était déjà agrandie au moment où elle est passée au premier plan. L'état « agrandi » mémorisé était celui de la dernière fenêtre déplacée, pas celui de la fenêtre au premier plan.
4. `RegisterHotKey` ne peut pas prendre les raccourcis Win+flèches. Couper l'ancrage de Windows coupe aussi Win+← et Win+→.
5. Le crochet WinEvent du glisser reçoit bien le début, les déplacements et la fin.
6. L'ancrage de Windows peut être coupé pour la session seulement : le repli prévu au Ruling 13 n'a pas servi.
7. La plaque d'aperçu s'ouvre avec l'acrylique accepté, sous la fenêtre glissée.

## Non vérifié

- Glisser au clavier ou au toucher : aucun placement par conception, non joué.
- Un écran débranché pendant un glisser, la veille, le verrouillage.
- Une application lancée en administrateur : Berth ne peut pas la déplacer (UIPI), non joué.

## Suite donnée

- Constats 2 et 3 : corrigés après le banc (`40ded73`, `191d23b`).
  - Une fenêtre agrandie est d'abord restaurée. Berth attend la fin de la restauration, au plus 300 ms, puis relit ses bords. La place se calcule sur l'écran où la fenêtre était agrandie.
  - L'état « agrandi » se mémorise pour chaque fenêtre, et à chaque changement de fenêtre au premier plan.
- Constat 4 : Win+← et → sont pris par un crochet clavier bas niveau (`2a53650`, `c53e4f4`, ADR 0011).
  - Win+↑ et ↓ restent à Windows.
  - Une touche neutre empêche le relâchement de Win d'ouvrir Démarrer.
- Ces corrections ont été relues et passent les tests sans fenêtre sur Windows. Elles n'ont pas encore été revérifiées au banc : cette vérification courte se fera sur la version installée après la fusion. Elle doit couvrir :
  - Ctrl Alt ← sur une fenêtre agrandie, attendu au premier appui : `(12,52 1902x2011)` ;
  - le dock qui revient après la restauration d'une fenêtre déjà agrandie au premier plan, y compris quand elle a été agrandie en arrière-plan ;
  - Win+← et → ;
  - Démarrer qui reste fermé au relâchement de Win ;
  - Win+Maj+← et → qui changent toujours d'écran ;
  - aucune touche qui reste enfoncée.

## Vérification courte (issue #7)

Date : 2026-12-08, sur la machine du propriétaire, avec la release installée et la marge du propriétaire (10). Mêmes écrans que plus haut. Fenêtres de test créées par le banc : deux formulaires WinForms *per-monitor v2*, `berth-bench-7` et `berth-bench-7b`. Avant chaque touche, `bt fg` devait rendre l'une d'elles.

| # | Scénario | Attendu | Observé | Capture |
|---|---|---|---|---|
| 1 | Fenêtre agrandie, premier Ctrl Alt ← | `(12,52 1902x2011)` dès le premier appui | `(12,52 1902x2011)` au premier appui. Le défaut 1 (constat 2) est corrigé | preuve : `bt wins` |
| 2 | Restaurer une fenêtre agrandie | Le dock revient | Dock caché tant que la fenêtre est agrandie, visible après la restauration | preuve : `bt wins` |
| 3 | Fenêtre déjà agrandie au moment où elle passe au premier plan, puis restaurée | Le dock revient | Seconde fenêtre agrandie, premier plan rendu par Alt+Tab : dock caché ; restaurée : dock visible. Le défaut 2 (constat 3) est corrigé | preuve : `bt wins` |
| 4 | Curseur de marge de la page Fenêtres | La marge s'applique | Curseur poussé à 24 : `windowGap` vaut 24 dans `settings.json`, et Ctrl Alt ← pose la fenêtre à `(30,70 1875x1975)`. Marge remise à 10 ensuite | `l6-c7-gap24.png` |
| 5 | Win+↑ et Win+↓ | Restent ceux de Windows | Win+↑ agrandit, Win+↓ restaure | preuve : `bt wins` |
| 6 | Win+← et Win+→ par le crochet | Moitiés ; Démarrer fermé ; aucune touche bloquée | **Non vérifiable au banc** : le crochet laisse passer toute touche injectée (`win_arrows.rs`, test `an_injected_event_always_passes`), donc la fenêtre ne bouge pas sous `bt key`. C'est voulu : la touche neutre de Berth est elle-même injectée | — |

À faire par le propriétaire, au clavier physique :
- Win+← et Win+→ donnent les moitiés ;
- Démarrer ne s'ouvre pas au relâchement de Win ;
- aucune touche ne reste enfoncée ;
- Win+Maj+← et → changent toujours la fenêtre d'écran.

## Win+← et Win+→ avec le mode banc (issue #7)

Date : 2026-12-09, sur la machine du propriétaire. Build debug de main (a73abf8) lancé avec `BERTH_BENCH_INJECTED_AS_PHYSICAL=1` : la ligne `placement: bench mode` est dans `berth.log`. Marge par défaut des réglages de banc. Fenêtre de test créée par le banc : `berth-bench-type`, un formulaire WinForms *per-monitor v2* avec un champ de texte, au premier plan et en topmost. Touches injectées avec `keybd_event` (codes de balayage, drapeau étendu pour Win et les flèches). Avant la série, le propriétaire était inactif depuis plus de 150 s ; avant chaque touche, aucune autre entrée depuis l'action précédente du banc, et la fenêtre de test au premier plan.

| # | Scénario | Attendu | Observé |
|---|---|---|---|
| 1 | Ctrl Alt ← (référence) | Moitié gauche | `(12,52 1902x2011)` |
| 2 | Win+→ par le crochet | Moitié droite ; Démarrer fermé ; aucune touche bloquée | `(12,52)` → `(1926,52 1902x2011)`. La fenêtre de test garde le premier plan : Démarrer reste fermé, inféré du premier plan (scénario 15 de l'ADR 0011, touche neutre injectée depuis le crochet). Aucune touche enfoncée après (`GetAsyncKeyState` sur Win, Maj, Ctrl, Alt, flèches et E8) |
| 3 | Win+← par le crochet | Moitié gauche ; Démarrer fermé | `(12,52 1902x2011)`, premier plan gardé, aucune touche enfoncée |
| 4 | Win+← tenu 600 ms (trois répétitions), puis relâché | Un seul placement | Fenêtre restée à `(12,52 1902x2011)`, premier plan gardé, aucune touche enfoncée. **Preuve faible** : la fenêtre était déjà à gauche, un double placement donnerait le même rectangle. À rejouer depuis la moitié droite |
| 5 | Win+Maj+←, puis Win+Maj+→ | La fenêtre change d'écran (Windows) | **La fenêtre ne change pas d'écran** : `(12,52 1902x2011)` après les deux. Le crochet laisse passer Win+Maj (test `win_with_shift_ctrl_or_alt_is_left_to_windows`). Reste à savoir si Windows agit sur un Win+Maj+flèche injecté : à comparer sous le Berth release, non joué |

Reste à faire :
- le point 5, sous le Berth release ;
- le point 4, depuis la moitié droite ;
- tout a été joué avec des touches injectées : un passage au clavier physique reste à faire.
