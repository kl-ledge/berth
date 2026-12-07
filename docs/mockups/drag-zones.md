# Zones de dépôt (Ctrl pendant un glisser)

Pendant qu'on glisse une fenêtre par sa barre de titre, Ctrl maintenu affiche des zones de dépôt sur l'écran du pointeur. Les zones sont **spatiales** : chacune est dessinée là où la fenêtre atterrira, à l'intérieur de la place qu'elle donne. Elles pavent la zone libre (entre la barre et le dock) sans se chevaucher : chaque point de la zone libre appartient à une seule zone.

Survoler une zone la remplit, et l'aperçu (la plaque acrylique du glisser vers les bords) se pose sur le **cadre final exact** de la fenêtre, celui que `place_frame` calcule, marge comprise. Ce cadre peut déborder la zone survolée : survoler la bande « Remplir » allume tout l'écran, survoler un coin allume tout le quart.

## Comportement

- On appuie sur Ctrl à n'importe quel moment du glisser, même avant de le commencer : les zones s'affichent sur l'écran du pointeur seulement, et suivent le pointeur d'un écran à l'autre.
- La zone sous le pointeur est remplie, et l'aperçu montre la place exacte qu'elle donne. Pas d'attente : sur un bord partagé entre deux écrans, la zone agit tout de suite.
- On relâche le bouton dans une zone : la fenêtre y est posée.
- On relâche le bouton hors de la zone libre (sur la barre, sur la bande du dock) : rien n'est posé.
- On relâche Ctrl avant le bouton : les zones disparaissent et le glisser redevient normal (bords et coins de l'écran, avec l'attente de 400 ms sur un bord partagé, qui repart de zéro).
- Échap annule : Windows remet la fenêtre où elle était, Berth ne pose rien et les zones disparaissent.
- AltGr ne compte pas comme Ctrl : Windows le signale comme Ctrl + Alt droite, et Berth ignore Ctrl quand Alt droite est enfoncée.
- Berth lit l'état de Ctrl, il ne le retient jamais : l'application glissée et les autres le reçoivent comme d'habitude.

## Bandes, en pixels logiques

`u` est la coordonnée le long de l'axe de découpe des tiers : x sur un écran paysage, y sur un écran portrait. `v` est l'autre axe. En pixels physiques, une bande vaut `round(logique × échelle)`.

| Bande | Logique | Principal, 125 % | Portrait, 150 % |
|---|---|---|---|
| C, coin (depuis chacun des deux bords) | 120 | 150 | 180 |
| T, bande du haut | 48 | 60 | 72 |
| H, demi-largeur de la bande des moitiés (bande de 2H = 64) | 32 | 40 | 48 |
| W, demi-largeur d'une bande des deux tiers (bande de 2W = 48) | 24 | 30 | 36 |
| m, marge (écart de 10, `margin_px`, arrondi vers le bas) | 10 | 12 | 15 |

Les bandes sont semi-ouvertes : « à moins de C du bord gauche » veut dire `x < zone.x + C`, « à moins de C du bord droit » `x >= zone.x + zone.w − C` ; la bande des moitiés est `c − H <= u < c + H`, exactement 2H pixels. Même lecture en y.

## Règle de choix

Le pointeur est en `(x, y)`, la zone libre de son écran est `zone`. On teste dans cet ordre ; la première règle qui répond l'emporte.

1. Hors de la zone libre : aucune zone.
2. Coins : le pointeur est à moins de C d'un bord vertical **et** d'un bord horizontal de la zone libre : le quart de ce coin.
3. Bande du haut : à moins de T du haut de la zone libre : « Remplir », sur les deux orientations.
4. Bande des moitiés : `c − H <= u < c + H`, où `c = début + longueur / 2` (division entière) le long de `u` : la moitié du côté du pointeur (`u < c` donne la première).
   - Paysage : moitié gauche ou moitié droite.
   - Portrait : moitié **haute** ou moitié **basse**, deux places nouvelles sans raccourci clavier. Elles coupent la hauteur de la zone libre comme les moitiés gauche et droite coupent sa largeur ; le pixel de reste va à la moitié basse.
5. Bandes des deux tiers : `b_k − W <= u < b_k + W`, où `b_k` est le milieu de la marge entre le tiers k et le tiers k + 1 (fin du tiers k + m / 2, division entière) : « deux tiers » premiers pour la première frontière, derniers pour la seconde.
6. Sinon : le tiers qui contient `u` (avant `b_0` le premier, avant `b_1` celui du milieu, après le dernier).

« Centrer » reste au clavier seulement.

La bande des moitiés tombe dans le tiers du milieu, loin des bandes des deux tiers ; un test le vérifie sur la plus petite zone prise en charge (640 × 480 logiques à 100 %, et 480 × 640, marges 0 à 24).

## Écran principal (paysage, 3840 × 2160 à 125 %)

Zone libre `(0, 40, 3840, 2035)`, de y = 40 à 2075 (le dock est en dessous). m = 12. Tiers : `(12, 52, 1264, 2011)`, `(1288, 52, 1264, 2011)`, `(2564, 52, 1264, 2011)`. Frontières : `b_0 = 1276 + 6 = 1282`, `b_1 = 2552 + 6 = 2558`. Centre : `c = 1920`.

Dessin hors d'échelle ; les nombres sont les coordonnées physiques des traits. Chaque zone porte son nom à l'endroit où elle est dessinée.

```
     x = 0    150         1252   1312        1880  1920  1960        2528   2588        3690   3840
y = 40   +-----+-----------------------------------------------------------------------+-----+
         | QHG |                               Remplir                                 | QHD |
y = 100  |     +------------+------+------------+-----+-----+------------+------+------+     |
         |     |            |      |            |     |     |            |      |      |     |
y = 190  +-----+            |      |            |     |     |            |      |      +-----+
         |                  |      |            |     |     |            |      |            |
         |      Tiers       |  ⅔   |   Tiers    |  ½  |  ½  |   Tiers    |  ⅔   |   Tiers    |
         |      gauche      |  g.  |   milieu   |  g. |  d. |   milieu   |  d.  |   droit    |
         |                  |      |            |     |     |            |      |            |
y = 1925 +-----+            |      |            |     |     |            |      |      +-----+
         | QBG |            |      |            |     |     |            |      |      | QBD |
y = 2075 +-----+------------+------+------------+-----+-----+------------+------+------+-----+
```

QHG, QHD, QBG, QBD : quarts haut gauche, haut droit, bas gauche, bas droit. ⅔ g. et ⅔ d. : deux tiers gauches et droits. ½ g. et ½ d. : moitiés gauche et droite. Le tiers du milieu est une seule zone en deux morceaux, de part et d'autre des moitiés.

Ce que chaque zone allume (le cadre final, `place_frame`, fenêtre redimensionnable) :

| Zone | Où elle est dessinée (x, y) | Cadre final allumé |
|---|---|---|
| Quart haut gauche | x < 150, y < 190 | `(12, 52, 1902, 999)` |
| Quart haut droit | x ≥ 3690, y < 190 | `(1926, 52, 1902, 999)` |
| Quart bas gauche | x < 150, y ≥ 1925 | `(12, 1063, 1902, 1000)` |
| Quart bas droit | x ≥ 3690, y ≥ 1925 | `(1926, 1063, 1902, 1000)` |
| Remplir | 150 ≤ x < 3690, y < 100 | `(12, 52, 3816, 2011)` |
| Moitié gauche | 1880 ≤ x < 1920, y ≥ 100 | `(12, 52, 1902, 2011)` |
| Moitié droite | 1920 ≤ x < 1960, y ≥ 100 | `(1926, 52, 1902, 2011)` |
| Deux tiers gauches | 1252 ≤ x < 1312, y ≥ 100 | `(12, 52, 2540, 2011)` |
| Deux tiers droits | 2528 ≤ x < 2588, y ≥ 100 | `(1288, 52, 2540, 2011)` |
| Tiers gauche | x < 1252, hors coins et bande du haut | `(12, 52, 1264, 2011)` |
| Tiers du milieu | 1312 ≤ x < 1880 et 1960 ≤ x < 2528, y ≥ 100 | `(1288, 52, 1264, 2011)` |
| Tiers droit | x ≥ 2588, hors coins et bande du haut | `(2564, 52, 1264, 2011)` |

Chaque zone est dessinée à l'intérieur de son cadre final, marge comprise.

Points de test (pointeur → place) :

| Pointeur | Place | Pourquoi |
|---|---|---|
| (100, 39) | aucune | sur la barre (règle 1) |
| (100, 2075) | aucune | sur la bande du dock (règle 1) |
| (0, 40) | quart haut gauche | coin |
| (149, 189) | quart haut gauche | dernier pixel du coin |
| (150, 189) | tiers gauche | x = 150 n'est plus à moins de C |
| (149, 190) | tiers gauche | y = 190 n'est plus à moins de C |
| (3689, 40) | Remplir | bande du haut, à côté du coin |
| (3690, 40) | quart haut droit | le coin passe avant la bande du haut |
| (0, 1924) | tiers gauche | juste au-dessus du coin bas |
| (0, 1925) | quart bas gauche | coin |
| (3839, 2074) | quart bas droit | dernier pixel de la zone libre |
| (1000, 99) | Remplir | dernier pixel de la bande du haut |
| (1000, 100) | tiers gauche | sous la bande du haut |
| (1920, 60) | Remplir | la bande du haut passe avant les moitiés |
| (1282, 60) | Remplir | et avant les deux tiers |
| (1251, 1000) | tiers gauche | |
| (1252, 1000) | deux tiers gauches | bord de la bande |
| (1311, 1000) | deux tiers gauches | bord de la bande |
| (1312, 1000) | tiers du milieu | |
| (1879, 1000) | tiers du milieu | |
| (1880, 1000) | moitié gauche | bord de la bande des moitiés |
| (1919, 1000) | moitié gauche | |
| (1920, 1000) | moitié droite | centre |
| (1959, 1000) | moitié droite | bord de la bande |
| (1960, 1000) | tiers du milieu | |
| (1920, 2000) | moitié droite | pas de bande du bas |
| (2527, 1000) | tiers du milieu | |
| (2528, 1000) | deux tiers droits | bord de la bande |
| (2587, 1000) | deux tiers droits | bord de la bande |
| (2588, 1000) | tiers droit | |
| (100, 1000) | tiers gauche | colonne des coins, hors des coins |

## Écran portrait (2160 × 3840 à 150 %)

Zone libre `(-2160, 48, 2160, 3792)`, de x = −2160 à 0 et de y = 48 à 3840. m = 15. Tiers : `(-2145, 63, 2130, 1244)`, `(-2145, 1322, 2130, 1244)`, `(-2145, 2581, 2130, 1244)`. Frontières : `b_0 = 1307 + 7 = 1314`, `b_1 = 2566 + 7 = 2573`. Centre : `c = 48 + 1896 = 1944`.

```
       x = -2160  -1980                                   -180   0
y = 48     +--------+---------------------------------------+--------+
           |  QHG   |               Remplir                 |  QHD   |
y = 120    |        +---------------------------------------+        |
y = 228    +--------+                                       +--------+
           |                                                         |
           |                      Tiers haut                         |
           |                                                         |
y = 1278   +---------------------------------------------------------+
           |                    Deux tiers hauts                     |
y = 1350   +---------------------------------------------------------+
           |                     Tiers milieu                        |
y = 1896   +---------------------------------------------------------+
           |                     Moitié haute                        |
y = 1944   +---------------------------------------------------------+
           |                     Moitié basse                        |
y = 1992   +---------------------------------------------------------+
           |                     Tiers milieu                        |
y = 2537   +---------------------------------------------------------+
           |                    Deux tiers bas                       |
y = 2609   +---------------------------------------------------------+
           |                                                         |
           |                       Tiers bas                         |
           |                                                         |
y = 3660   +--------+                                       +--------+
           |  QBG   |                                       |  QBD   |
y = 3840   +--------+---------------------------------------+--------+
```

Le tiers du milieu est, là aussi, une seule zone en deux morceaux, de part et d'autre des moitiés.

| Zone | Où elle est dessinée (x, y) | Cadre final allumé |
|---|---|---|
| Quart haut gauche | x < −1980, y < 228 | `(-2145, 63, 1057, 1873)` |
| Quart haut droit | x ≥ −180, y < 228 | `(-1073, 63, 1058, 1873)` |
| Quart bas gauche | x < −1980, y ≥ 3660 | `(-2145, 1951, 1057, 1874)` |
| Quart bas droit | x ≥ −180, y ≥ 3660 | `(-1073, 1951, 1058, 1874)` |
| Remplir | −1980 ≤ x < −180, y < 120 | `(-2145, 63, 2130, 3762)` |
| Moitié haute | 1896 ≤ y < 1944 | `(-2145, 63, 2130, 1873)` |
| Moitié basse | 1944 ≤ y < 1992 | `(-2145, 1951, 2130, 1874)` |
| Deux tiers hauts | 1278 ≤ y < 1350 | `(-2145, 63, 2130, 2503)` |
| Deux tiers bas | 2537 ≤ y < 2609 | `(-2145, 1322, 2130, 2503)` |
| Tiers haut | y < 1278, hors coins et bande du haut | `(-2145, 63, 2130, 1244)` |
| Tiers du milieu | 1350 ≤ y < 1896 et 1992 ≤ y < 2537 | `(-2145, 1322, 2130, 1244)` |
| Tiers bas | y ≥ 2609, hors coins | `(-2145, 2581, 2130, 1244)` |

Points de test (pointeur → place) :

| Pointeur | Place | Pourquoi |
|---|---|---|
| (-1000, 47) | aucune | sur la barre (règle 1) |
| (0, 1000) | aucune | x = 0 est sur l'écran principal, hors de cette zone |
| (-2160, 48) | quart haut gauche | coin |
| (-1981, 227) | quart haut gauche | dernier pixel du coin |
| (-1980, 227) | tiers haut | x = −1980 n'est plus à moins de C |
| (-1981, 228) | tiers haut | y = 228 n'est plus à moins de C |
| (-181, 48) | Remplir | bande du haut, à côté du coin |
| (-180, 48) | quart haut droit | le coin passe avant la bande du haut |
| (-2160, 3659) | tiers bas | juste au-dessus du coin bas |
| (-2160, 3660) | quart bas gauche | coin |
| (-1, 3839) | quart bas droit | dernier pixel de la zone libre |
| (-1000, 119) | Remplir | dernier pixel de la bande du haut |
| (-1000, 120) | tiers haut | sous la bande du haut |
| (-1000, 1277) | tiers haut | |
| (-1000, 1278) | deux tiers hauts | bord de la bande |
| (-1000, 1349) | deux tiers hauts | bord de la bande |
| (-1000, 1350) | tiers du milieu | |
| (-1000, 1895) | tiers du milieu | |
| (-1000, 1896) | moitié haute | bord de la bande des moitiés |
| (-1000, 1943) | moitié haute | |
| (-1000, 1944) | moitié basse | centre |
| (-1000, 1991) | moitié basse | bord de la bande |
| (-1000, 1992) | tiers du milieu | |
| (-1000, 2536) | tiers du milieu | |
| (-1000, 2537) | deux tiers bas | bord de la bande |
| (-1000, 2608) | deux tiers bas | bord de la bande |
| (-1000, 2609) | tiers bas | |
| (-2100, 1000) | tiers haut | colonne des coins, hors des coins |
| (-1, 1900) | moitié haute | bord partagé avec le principal : pas d'attente avec Ctrl |

## Dessin à l'écran

- Une couche transparente aux clics couvre la zone libre de l'écran du pointeur, sous la fenêtre glissée. Elle trace le contour de chaque zone (un trait là où deux zones différentes se touchent, et au bord de la zone libre) et remplit légèrement la zone survolée. Pas de texte : la place se lit à l'aperçu.
- L'aperçu acrylique, sous la couche, se pose sur le cadre final exact de la zone survolée.
- Aucune zone survolée (pointeur sur la barre ou le dock) : les contours restent, l'aperçu se cache.
