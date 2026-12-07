# Zones de dépôt (Ctrl pendant un glisser)

Pendant qu'on glisse une fenêtre par sa barre de titre, Ctrl maintenu affiche des zones de dépôt sur l'écran du pointeur. Les zones sont **spatiales** : chacune est dessinée là où la fenêtre atterrira, à l'intérieur de la place qu'elle donne. Elles pavent la zone libre (entre la barre et le dock) sans se chevaucher : chaque point de la zone libre appartient à une seule zone.

Le jeu de zones est réduit, au choix du propriétaire : « Garde uniquement /2 sur paysage et /3 et /2 sur portrait ».

- Paysage : moitié gauche et moitié droite, rien d'autre.
- Portrait : moitié haute et moitié basse autour du milieu, les trois tiers ailleurs.
- Les quarts (coins), « Remplir », les deux tiers et « Centrer » restent au clavier seulement.

Survoler une zone la remplit, et l'aperçu (la plaque acrylique du glisser vers les bords) se pose sur le **cadre final exact** de la fenêtre, celui que `place_frame` calcule, marge comprise.

## Comportement

- On appuie sur Ctrl à n'importe quel moment du glisser, même avant de le commencer : les zones s'affichent sur l'écran du pointeur seulement, et suivent le pointeur d'un écran à l'autre.
- La zone sous le pointeur est remplie, et l'aperçu montre la place exacte qu'elle donne. Pas d'attente : sur un bord partagé entre deux écrans, la zone agit tout de suite.
- On relâche le bouton dans une zone : la fenêtre y est posée.
- On relâche le bouton hors de la zone libre (sur la barre, sur la bande du dock) : rien n'est posé.
- On relâche Ctrl avant le bouton : les zones disparaissent et le glisser redevient normal (bords et coins de l'écran, avec l'attente de 400 ms sur un bord partagé, qui repart de zéro).
- Pour annuler : relâcher Ctrl, puis appuyer sur Échap. Windows remet la fenêtre où elle était, Berth ne pose rien et les zones disparaissent. Échap avec Ctrl encore enfoncé fait Ctrl+Échap, qui peut ouvrir le menu Démarrer : Berth n'intercepte aucune des deux touches.
- AltGr ne compte pas comme Ctrl : Windows le signale comme Ctrl + Alt droite, et Berth ignore Ctrl quand Alt droite est enfoncée.
- Berth lit l'état de Ctrl, il ne le retient jamais : l'application glissée et les autres le reçoivent comme d'habitude.

## Bandes

`u` est la coordonnée le long de l'axe de découpe : x sur un écran paysage, y sur un écran portrait. En pixels physiques, une longueur logique vaut `round(logique × échelle)` ; la marge vaut `floor(écart × échelle)` (`margin_px`).

| Grandeur | Logique | Principal, 125 % | Portrait, 150 % |
|---|---|---|---|
| H, demi-hauteur de la bande des moitiés (`HALVES_BAND_HALF`) | 120 | 150 (inutilisée en paysage) | 180 |
| Bande des moitiés, 2H | 240 | 300 (inutilisée en paysage) | 360 |
| m, marge (écart de 10) | 10 | 12 | 15 |

Positions, en pixels physiques, sur l'axe `u` :

- `c = début + floor(longueur / 2)`, le milieu de la zone libre ;
- `b_k = début du tiers k + longueur du tiers k + floor(m / 2)`, le milieu de la marge entre le tiers k et le tiers k + 1 (les tiers de `thirds::span`).

La valeur de H est celle du propriétaire, qui peut la régler : elle vit dans une seule constante, `HALVES_BAND_HALF` dans `crates/berth-core/src/placement/drop.rs`.

## Règle de choix

Le pointeur est en `(x, y)`, la zone libre de son écran est `zone`. Toutes les bornes sont semi-ouvertes : `x` dans `[zone.x, zone.x + zone.w)`, `y` dans `[zone.y, zone.y + zone.h)`.

1. Hors de la zone libre : aucune zone.
2. Paysage (`u = x`) : `u < c` donne la moitié gauche, sinon la moitié droite. Deux zones seulement, qui couvrent toute la zone libre.
3. Portrait (`u = y`) : si `c − H <= u < c + H`, la moitié haute quand `u < c`, la moitié basse sinon.
4. Portrait, ailleurs : `u < b_0` donne le tiers haut, `u < b_1` le tiers du milieu, sinon le tiers bas.

La bande des moitiés passe avant les tiers (règle 3 avant règle 4). Sur une petite zone, elle peut dépasser `b_0` ou `b_1` et couvrir tout le tiers du milieu : il reste alors joignable par Ctrl Alt F. Sur 480 × 640 logiques à 100 %, c'est le cas pour un écart de 0 à 24.

## Écran principal (paysage, 3840 × 2160 à 125 %)

Zone libre `(0, 40, 3840, 2035)`, de y = 40 à 2075 (le dock est en dessous). m = 12. Centre : `c = 0 + 1920 = 1920`.

Dessin hors d'échelle ; les nombres sont les coordonnées physiques des traits.

```
     x = 0                                 1920                                  3840
y = 40   +-------------------------------------+-------------------------------------+
         |                                     |                                     |
         |                                     |                                     |
         |            Moitié gauche            |            Moitié droite            |
         |                                     |                                     |
         |                                     |                                     |
y = 2075 +-------------------------------------+-------------------------------------+
```

| Zone | Où elle est dessinée | Cadre final allumé |
|---|---|---|
| Moitié gauche | 0 ≤ x < 1920 | `(12, 52, 1902, 2011)` |
| Moitié droite | 1920 ≤ x < 3840 | `(1926, 52, 1902, 2011)` |

## Écran portrait (2160 × 3840 à 150 %)

Zone libre `(-2160, 48, 2160, 3792)`, de x = −2160 à 0 et de y = 48 à 3840. m = 15. Tiers : `(-2145, 63, 2130, 1244)`, `(-2145, 1322, 2130, 1244)`, `(-2145, 2581, 2130, 1244)`. Frontières : `b_0 = 63 + 1244 + 7 = 1314`, `b_1 = 1322 + 1244 + 7 = 2573`. Centre : `c = 48 + 1896 = 1944`. Bande des moitiés : `c − 180 = 1764` à `c + 180 = 2124` (240 logiques, 360 physiques).

```
       x = -2160                                               0
y = 48     +---------------------------------------------------+
           |                                                   |
           |                    Tiers haut                     |
           |                                                   |
y = 1314   +---------------------------------------------------+
           |                   Tiers milieu                    |
y = 1764   +---------------------------------------------------+
           |                   Moitié haute                    |
y = 1944   +---------------------------------------------------+
           |                   Moitié basse                    |
y = 2124   +---------------------------------------------------+
           |                   Tiers milieu                    |
y = 2573   +---------------------------------------------------+
           |                                                   |
           |                     Tiers bas                     |
           |                                                   |
y = 3840   +---------------------------------------------------+
```

Le tiers du milieu est une seule zone en deux morceaux, de part et d'autre des moitiés.

| Zone | Où elle est dessinée | Cadre final allumé |
|---|---|---|
| Tiers haut | 48 ≤ y < 1314 | `(-2145, 63, 2130, 1244)` |
| Tiers du milieu | 1314 ≤ y < 1764 et 2124 ≤ y < 2573 | `(-2145, 1322, 2130, 1244)` |
| Moitié haute | 1764 ≤ y < 1944 | `(-2145, 63, 2130, 1873)` |
| Moitié basse | 1944 ≤ y < 2124 | `(-2145, 1951, 2130, 1874)` |
| Tiers bas | 2573 ≤ y < 3840 | `(-2145, 2581, 2130, 1244)` |

Chaque zone est dessinée à l'intérieur de son cadre final, marge comprise.

## Points de test

Les 22 points de la page du propriétaire, écart de 10 logiques, pointeur en pixels physiques. Ce sont, tels quels, ceux de `owner_test_points` dans `crates/berth-core/src/placement/drop/tests.rs`.

| Écran | Pointeur | Place | Pourquoi |
|---|---|---|---|
| principal | (100, 39) | aucune | sur la barre (règle 1) |
| principal | (100, 2075) | aucune | sur la bande du dock (règle 1) |
| principal | (0, 40) | moitié gauche | premier pixel de la zone libre |
| principal | (1919, 1000) | moitié gauche | dernier pixel avant `c` |
| principal | (1920, 1000) | moitié droite | `c` |
| principal | (3839, 2074) | moitié droite | dernier pixel de la zone libre |
| principal | (1920, 60) | moitié droite | plus de bande « Remplir » |
| principal | (100, 2000) | moitié gauche | plus de coin |
| portrait | (-1000, 47) | aucune | sur la barre (règle 1) |
| portrait | (0, 1000) | aucune | x = 0 est sur l'écran principal, hors de cette zone |
| portrait | (-2160, 48) | tiers haut | premier pixel, plus de coin |
| portrait | (-1000, 1313) | tiers haut | dernier pixel avant `b_0` |
| portrait | (-1000, 1314) | tiers du milieu | `b_0` |
| portrait | (-1000, 1763) | tiers du milieu | dernier pixel avant la bande des moitiés |
| portrait | (-1000, 1764) | moitié haute | `c − H` |
| portrait | (-1000, 1943) | moitié haute | dernier pixel avant `c` |
| portrait | (-1000, 1944) | moitié basse | `c` |
| portrait | (-1000, 2123) | moitié basse | dernier pixel de la bande |
| portrait | (-1000, 2124) | tiers du milieu | `c + H` |
| portrait | (-1000, 2572) | tiers du milieu | dernier pixel avant `b_1` |
| portrait | (-1000, 2573) | tiers bas | `b_1` |
| portrait | (-1, 3839) | tiers bas | dernier pixel, plus de coin |

## Dessin à l'écran

- Une couche transparente aux clics couvre la zone libre de l'écran du pointeur, sous la fenêtre glissée. Elle trace le contour de chaque zone (un trait là où deux zones différentes se touchent, et au bord de la zone libre) et remplit légèrement la zone survolée. Pas de texte : la place se lit à l'aperçu.
- Les traits suivent les bornes de la règle : en paysage, x = `c` ; en portrait, y = `b_0`, `c − H`, `c`, `c + H`, `b_1`.
- L'aperçu acrylique, sous la couche, se pose sur le cadre final exact de la zone survolée.
- Aucune zone survolée (pointeur sur la barre ou le dock) : les contours restent, l'aperçu se cache.
