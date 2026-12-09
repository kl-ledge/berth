# Recette du lot 6 bis : tiers, glisser sur le portrait, zones de dépôt avec Ctrl

Date : 2026-12-08, sur la machine du propriétaire, avec la release installée (issues #8 et #9).

Machine :
- Windows 26H2.
- Écran principal : 3840 × 2160 à 125 %, à l'origine. Zone libre de y = 40 (sous la barre) à y = 2075 (haut du dock).
- Écran portrait : 2160 × 3840 à 150 %, à x = −2160. Zone libre de y = 48 jusqu'en bas.

Fenêtres de test, créées par le banc : `berth-bench-7b`, formulaire WinForms *per-monitor v2*, et une fenêtre de l'Explorateur ouverte sur `C:\Windows\Web`. Avant chaque touche ou glisser, `bt fg` devait rendre l'une d'elles.

Mesures en pixels physiques, sur le cadre visible DWM. La marge du propriétaire est de 10, soit 12 px sur le principal et 15 px sur le portrait.

Après le banc : marge remise à 10, réglages identiques à ceux du début (vérifiés après le plantage volontaire de #9), fenêtres de test fermées, Berth installé relancé.

## Tiers au clavier (#8)

| Marge | Écran | Ctrl Alt D | F | G | R | T |
|---|---|---|---|---|---|---|
| 10 | paysage | `(12,52 1264x2011)` | `(1288,52 1264x2011)` | `(2564,52 1264x2011)` | `(12,52 2540x2011)` | **rien** |
| 10 | portrait | `(-2145,63 2130x1244)` | `(-2145,1322 2130x1244)` | `(-2145,2581 2130x1244)` | `(-2145,63 2130x2503)` | **rien** |
| 0 | paysage | `(0,40 1280x2035)` | `(1280,40 1280x2035)` | `(2560,40 1280x2035)` | `(0,40 2560x2035)` | — |
| 0 | portrait | `(-2160,48 2160x1264)` | `(-2160,1312 2160x1264)` | `(-2160,2576 2160x1264)` | `(-2160,48 2160x2528)` | — |
| 24 | paysage | `(30,70 1240x1975)` | `(1300,70 1240x1975)` | `(2570,70 1240x1975)` | `(30,70 2510x1975)` | — |
| 24 | portrait | `(-2124,84 2088x1216)` | `(-2124,1336 2088x1216)` | `(-2124,2588 2088x1216)` | `(-2124,84 2088x2468)` | — |

Les tiers sont côte à côte sur le paysage et empilés sur le portrait, avec la marge partout, y compris entre eux. Les mesures sont justes à toutes les marges.

**Constat 1** : Ctrl Alt T ne fait rien, sur les deux écrans, tapé seul ou après une autre place. Le code l'inscrit bien (`0x54`, `PlaceKey::LastTwoThirds`), et le journal ne montre aucune ligne `hotkeys: cannot register`. Un raccourci déjà pris par une autre application n'est pas journalisé : il passe en silence dans la liste `taken`. L'hypothèse la plus probable est qu'une application du propriétaire tient déjà Ctrl+Alt+T. À confirmer, puis journaliser les raccourcis pris.

Suite (#26) : les raccourcis refusés sont maintenant journalisés (#28), et les deux tiers de droite passent sur Ctrl Alt Y, la touche voisine de T, libre avec AltGr sur l'AZERTY belge.

## Glisser contre le bord gauche du portrait (#8)

Fenêtre glissée par sa barre de titre jusqu'au bord gauche de l'écran portrait, à cinq hauteurs :

| Pointeur | Place | Cadre |
|---|---|---|
| y = 300 | quart haut | `(-2145,63 1057x1873)` |
| y = 1300 | tiers haut | `(-2145,63 2130x1244)` |
| y = 1900 | tiers du milieu | `(-2145,1322 2130x1244)` |
| y = 3000 | tiers bas | `(-2145,2581 2130x1244)` |
| y = 3700 | quart bas | `(-2145,1951 1057x1874)` |

Le tiers suit la hauteur du pointeur, et les huitièmes haut et bas gardent les quarts.

## AltGr (#8)

**Non vérifiable au banc**, comme Win+← et →. Le crochet clavier laisse passer les touches injectées, et `bt key` ne peut pas reproduire AltGr d'un clavier AZERTY belge. À faire par le propriétaire : AltGr sur D, F, G, R, Y, U, I, J, K et E ne place rien, et tape les caractères attendus, dont « € » avec AltGr+E.

## Zones de dépôt avec Ctrl (#9)

Glisser par la barre de titre, Ctrl enfoncé après le début du glisser, bouton relâché dans la zone.

| # | Scénario | Attendu | Observé | Capture |
|---|---|---|---|---|
| 1 | Paysage, moitié gauche (900,1000) | `(12,52 1902x2011)` | Zone et aperçu affichés ; cadre juste quand la fenêtre part du même écran. **Rien** quand elle vient du portrait (constat 2) | `l6b-zone-left.png` |
| 2 | Paysage, moitié droite (2800,1000) | `(1926,52 1902x2011)` | `(1926,52 1902x2011)` | preuve : `bt wins` |
| 3 | Portrait, moitié haute (y = 1900, dans la bande centrale) | `(-2145,63 2130x1873)` | `(-2145,63 2130x1873)` | preuve : `bt wins` |
| 4 | Portrait, moitié basse (y = 2050) | `(-2145,1951 2130x1874)` | `(-2145,1951 2130x1874)` | preuve : `bt wins` |
| 5 | Portrait, tiers du milieu (y = 2300) | `(-2145,1322 2130x1244)` | `(-2145,1322 2130x1244)` | preuve : `bt wins` |
| 6 | Portrait, tiers bas (y = 3300) | `(-2145,2581 2130x1244)` | `(-2145,2581 2130x1244)` | preuve : `bt wins` |
| 7 | Portrait, tiers haut (y = 800), fenêtre venue du paysage | `(-2145,63 2130x1244)` | **Rien** : la fenêtre reste où Windows l'a lâchée, avec une pause de 0,5 s comme de 2,5 s avant le relâchement (constat 2) | preuve : `bt wins` |
| 8 | Ctrl relâché avant le bouton | Retour au glisser par les bords | Non concluant : le relâchement s'est fait loin des bords, la fenêtre n'a pas été posée, ce qui est attendu dans les deux cas | — |
| 9 | Échap pendant le glisser | Annule | Non concluant pour la même raison | — |
| 10 | Ctrl+Échap | À mesurer | **Ouvre Démarrer** (la recherche passe au premier plan). Pour annuler : relâcher Ctrl, puis Échap | preuve : `bt fg` |
| 11 | Redimensionner par un bord avec Ctrl | Aucune zone | Aucune couche de zone ouverte, rien n'est posé | preuve : `bt wins` |
| 12 | Temps de dessin | Sans délai visible | Les zones sont là dès la première capture, prise sans attente. Pas de mesure plus fine | — |
| 13 | Berth tué par son pid pendant un glisser avec Ctrl | Zones et aperçu disparaissent | Neuf couches de zone ouvertes avant ; plus aucune fenêtre de Berth après. La garde rend la barre des tâches de Windows. Berth relancé, réglages identiques | preuve : `bt wins` |
| 14 | Glisser avec Ctrl une fenêtre de l'Explorateur | Rien ne casse | Rien ne casse. La fenêtre n'a pas été posée dans la moitié droite : le point saisi, à 18 px du haut, était peut-être sur un onglet plutôt que sur la barre de titre. Non concluant pour la pose | — |
| 15 | Glisser avec Ctrl une fenêtre de navigateur | Rien ne casse | Non joué : le banc n'ouvre pas de navigateur du propriétaire | — |

**Constat 2** : un dépôt avec Ctrl ne pose pas la fenêtre quand le glisser a changé d'écran (paysage vers portrait et portrait vers paysage). Sur le même écran, toutes les zones posent la fenêtre au cadre attendu. À reproduire, puis à corriger : la zone est peut-être calculée pour l'écran de départ.

## Widget Système (#9)

| Point | Observé | Capture |
|---|---|---|
| Barres de 3 px | 3 px en CSS (`System.tsx`), mesurées à 6 et 7 px physiques avec le widget à 140 % sur l'écran à 125 % (3 × 1,4 × 1,25 ≈ 5,3, arrondi par le rendu) | `l6b-system-widget.png` |
| D: seulement si disque fixe | C: et D: sont des disques fixes (`DriveType` 3) et sont affichés ; E: est amovible (`DriveType` 2) et n'est pas affiché | `l6b-system-widget.png` |

## À faire par le propriétaire

- AltGr sur les touches de placement (voir plus haut).
- Ctrl+Alt+Y : les deux tiers de droite, à la place de T (#26), sur les deux écrans ; le journal ne doit montrer aucune ligne `hotkeys: cannot register Ctrl+Alt+Y`.
- Un glisser avec Ctrl d'une fenêtre de navigateur et d'une fenêtre de l'Explorateur saisie par sa barre de titre.
- Ctrl relâché avant le bouton, puis Échap, près d'un bord.

## AltGr et Ctrl Alt Y avec le mode banc (issue #8)

Date : 2026-12-09, même série que la section « Win+← et Win+→ avec le mode banc » de `lot-6.md`, même fenêtre de test. Disposition active : AZERTY belge (`fr-BE`, `0000080C`) ; A, Z, E injectés tapent bien « aze ». AltGr injecté comme Ctrl gauche plus Alt droite.

| # | Scénario | Attendu | Observé |
|---|---|---|---|
| 1 | Ctrl Alt Y (#26) | Les deux tiers de droite | `(1288,52 2540x2011)` |
| 2 | AltGr+D, F, G, R, Y | Aucun placement | **Défaut** : la fenêtre est placée comme par Ctrl Alt : D `(12,52 1264x2011)`, F `(1288,52 1264x2011)`, G `(2564,52 1264x2011)`, R `(12,52 2540x2011)`, Y `(1288,52 2540x2011)` |
| 3 | AltGr+U, I, J, K | Aucun placement | **Défaut** : quarts `(12,52 1902x999)`, `(1926,52 1902x999)`, `(12,1063 1902x1000)`, `(1926,1063 1902x1000)` |
| 4 | AltGr+E | « € » tapé, aucun placement | « € » tapé, la fenêtre ne bouge pas |
| 5 | Touches après la série | Aucune touche bloquée | Aucune |

**Constat 3** : `RegisterHotKey` reçoit AltGr comme Ctrl Alt, car AltGr arrive à Windows comme Ctrl plus Alt droite. Correctif : PR #65 (une pression reçue avec Alt droite enfoncée ne place rien). Seul AltGr+E a été joué pour la frappe ; ce que tapent AltGr+D à K en AZERTY belge n'est pas vérifié.

Reste à faire, banc interrompu à la demande du propriétaire (démo) :
- AltGr après le correctif ;
- glisser avec Ctrl une fenêtre de navigateur (Edge, profil temporaire vide créé par le banc) et une fenêtre de l'Explorateur saisie par sa barre de titre (#9) ;
- Ctrl relâché avant le bouton, puis Échap, près d'un bord (#9).
