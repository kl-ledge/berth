# Zones de dépôt (Ctrl pendant un glisser) — proposition

Ces zones sont des cibles pour le pointeur ; elles ne se chevauchent pas. La place qu'une zone donne s'affiche en aperçu, avec la marge. Les deux écrans gardent la même structure : en haut, les coins et « Remplir » ; au milieu, les tiers ; plus bas, les moitiés ; en bas, les coins et « Centrer ». Seule la bande des tiers change de sens : des colonnes sur un écran paysage, des rangées sur un portrait. Une bande étroite posée sur la frontière de deux tiers donne le deux-tiers qui les réunit.

Proportions de la zone libre : bande du haut 1/6, bande des tiers 1/2, bande des moitiés 1/6, bande du bas 1/6. Les coins font 1/6 de la largeur, les bandes de frontière des tiers 1/12 de la longueur.

## Écran paysage (principal, 3840 × 2160)

```
+--------+------------------------------+--------+
| Quart  |           Remplir            | Quart  |
| h. g.  |                              | h. d.  |
+--------+--+--------------+--+---------+--------+
|           |              |  |                  |
|  Tiers    |    Tiers     |  |     Tiers        |
|  gauche   |    milieu    |  |     droit        |
|           |              |  |                  |
|        ⅔ gauche ^     ⅔ droit ^  (bandes de frontière)
+-----------------------+-------------------------+
|     Moitié gauche     |      Moitié droite      |
+--------+--------------+-----------------+--------+
| Quart  |            Centrer             | Quart  |
| b. g.  |                                | b. d.  |
+--------+--------------------------------+--------+
```

## Écran portrait (2160 × 3840)

```
+------+----------------+------+
| Quart|    Remplir     | Quart|
| h. g.|                | h. d.|
+------+----------------+------+
|          Tiers haut          |
|- - - - -  ⅔ haut  - - - - - -|
|         Tiers milieu         |
|- - - - -  ⅔ bas   - - - - - -|
|          Tiers bas           |
+--------------+---------------+
| Moitié gauche| Moitié droite |
+------+-------+--------+------+
| Quart|    Centrer     | Quart|
| b. g.|                | b. d.|
+------+----------------+------+
```

Comportement :
- On appuie sur Ctrl à n'importe quel moment du glisser : les zones s'affichent sur l'écran du pointeur seulement. La zone sous le pointeur est mise en avant, et la place qu'elle donne s'affiche en aperçu.
- On relâche le bouton dans une zone : la fenêtre y est posée.
- On relâche Ctrl avant le bouton : les zones disparaissent, et le glisser redevient normal (les bords et les coins de l'écran).
- Échap annule : la fenêtre reste où Windows l'a laissée.
