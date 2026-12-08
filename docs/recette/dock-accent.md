# Recette de l'accent sur le dock en verre (issue #10)

Date : 2026-12-08, de 16:31 à 16:52, sur la machine du propriétaire. Banc complet, refait de zéro : les captures des deux bancs interrompus n'ont pas servi.

Build : `main` à `4746c5d` en release (`tools/win/berth-win tauri build`, dossier `berth-target-c2`), lancé depuis son dossier de build, une fois par variante, avec ou sans `BERTH_DOCK_ACCENT`. Le Berth installé a été arrêté par son pid (`taskkill /F /T`), puis `--restore` (code 0). Après chaque arrêt du build : `--restore` (code 0).

Machine :
- Windows 26H2, thème sombre, surface Translucide (celle du propriétaire).
- Écran principal : 3840 × 2160 à 125 %, à l'origine. Le dock y est seul : `[1685,1995 469x165]`, plaque `[1729,2075 382x73]` avec les sept icônes du banc.
- Écran portrait : 2160 × 3840 à 150 %, à x = −2160. Pas mesuré (le dock n'y va pas).

## Règles de banc tenues

Fenêtres de test, toutes créées par le banc :
- `berth-bench-10`, formulaire WinForms *per-monitor v2* (`benchwin.ps1`), posé sous le dock sur `[1300,1700 1240x460]`. Un clic dans la fenêtre fait passer son fond de blanc à noir, puis à sept bandes de couleur ;
- `berth-bench-full`, le même formulaire sans bordure sur tout l'écran principal, pour le plein écran ;
- la Table des caractères (`charmap.exe`), pour ajouter une icône au dock.

Avant chaque clic, `bt fg` devait rendre `berth-bench-10` (hwnd `0x6800d0`, pid 31900), sinon le script s'arrêtait. Les clics ont tous été faits dans cette fenêtre, en (1400,1780), loin du dock. Aucune touche n'a été envoyée pour ce banc. Les fenêtres de test ont été fermées par `WM_CLOSE`. Aucune fenêtre du propriétaire n'a reçu de clic ni de touche. Win+D n'a pas servi, et Explorer n'a pas été redémarré.

Captures : `CopyFromScreen` (GDI), en pixels physiques. Une valeur est la couleur d'un pixel de la plaque, entre deux icônes, en haut.

## Les cinq variantes

| Variante | `BERTH_DOCK_ACCENT` | Journal | Blanc | Noir | Bande bleue (30,90,220) |
|---|---|---|---|---|---|
| acrylique DWM à 30 % | (aucune) | `acrylic accepted` | 116,115,114 | 51,50,49 | 38,72,162 |
| accent acrylique, tinte 0 | `acrylic:00` | `accent Acrylic(0) on` | 73,72,71 | 38,37,36 | 19,49,125 |
| accent acrylique, tinte 0x20 | `acrylic:20` | `accent Acrylic(32) on` | 73,72,70 | 38,37,36 | 24,49,116 |
| accent acrylique, tinte 0x40 | `acrylic:40` | `accent Acrylic(64) on` | 73,72,70 | 38,37,35 | 26,49,107 |
| flou sans teinte | `blur` | `accent Blur on` | 167,166,165 | 19,18,17 | 36,67,151 |

Windows a accepté les quatre accents : aucune ligne `refused` dans le journal.

Planche : `captures/dock-accent/b10-variants.png` (lignes : les variantes ; colonnes : blanc, noir, bandes).

Ce que la planche montre :
- Les trois `acrylic:AA` se ressemblent : la tinte de 0 à 0x40 change à peine le gris (73 sur blanc pour les trois) et ne fonce qu'un peu les couleurs. L'accent acrylique de Windows garde sa propre couche sombre, sous la tinte.
- Sur blanc, les `acrylic:AA` sont nettement plus foncés que l'acrylique DWM (73 contre 116) : la plaque se lit comme un gris sombre, pas comme du verre. Sur les bandes, les couleurs passent mieux qu'avec l'acrylique DWM.
- `blur` est le plus transparent : clair sur blanc (167), presque noir sur noir (19), et les bandes passent presque telles quelles.
- L'acrylique DWM porte l'ombre de DWM, bien visible sur blanc. Les accents n'en ont presque pas (pixel au coin, sur blanc : 220 contre 247).

## Coins arrondis

Les cinq variantes ont les coins arrondis de DWM, au même rayon : le coin de la plaque est au fond dans les cinq cas, et la courbe suit le contour de la coque. Zoom ×8 sur le coin haut gauche, sur blanc et sur noir : `captures/dock-accent/b10-corners.png`.

## Ajout et retrait d'une icône

La Table des caractères ouverte, puis fermée, sous des rafales de 40 à 60 captures du dock, environ 30 ms d'écart.

| Variante | Ajout | Retrait |
|---|---|---|
| acrylique DWM | un seul saut | un seul saut |
| `acrylic:00`, `:20`, `:40` | une image intermédiaire, puis la largeur finale (voir plus bas) | un seul saut |
| `blur` | un seul saut | un seul saut |

Sur aucune image la plaque et la coque ne sont décalées l'une par rapport à l'autre : l'anneau de la coque et le bord de la plaque restent sur la même colonne de pixels, avant, pendant et après.

**Constat 1** : à l'ajout, dans les trois essais `acrylic:AA`, une image montre le dock entier (coque et plaque ensemble) décalé de 27 px vers la gauche, avec les anciennes icônes, avant la largeur finale. La fenêtre semble s'élargir et se recentrer avant que la vue ne redessine la coque. Aucune image de ce genre dans les essais acrylique DWM et `blur`, mais il n'y en a eu qu'un par variante, et une image de 16 ms peut tomber entre deux captures. Rien ne montre que cela dépend de la variante. Trois images de l'essai `acrylic:00` : `captures/dock-accent/b10-add-icon-acrylic00.png` (avant, pendant, après).

## Plein écran

Une fenêtre sans bordure sur tout l'écran principal (`[0,0 3840x2160]`), au premier plan : le dock et la plaque passent à `vis=False`, dans les cinq variantes. Fenêtre fermée : les deux reviennent au même rectangle, et la plaque montre à nouveau le fond qui est derrière elle (même pixel qu'avant).

## Fond resté figé

**Constat 2** : il arrive que la plaque garde le fond précédent après un changement de la fenêtre qui est derrière elle. Par exemple, avec `blur`, la fenêtre de test est revenue au blanc, et la plaque montrait encore les bandes plus de 8 s après, même avec le pointeur passé sur le dock. Une autre fois, avec `acrylic:20`, seul le milieu de la plaque était resté figé.

| Variante | Changements de fond relevés | Fond resté figé |
|---|---|---|
| acrylique DWM | 23 | 1 |
| `acrylic:00` | 5 | 0 |
| `acrylic:20` | 13 | 2 |
| `acrylic:40` | 5 | 0 |
| `blur` | 23 | 3 |

Ces cas arrivent par séries, puis plus du tout pendant 20 à 30 changements. On les voit aussi avec l'acrylique DWM : ils ne départagent pas les variantes. Le banc ne sait pas si c'est l'écran ou seulement la capture GDI qui retarde ; c'est au propriétaire de regarder.

## Non mesuré

- Le redémarrage d'Explorer : exclu pour ce banc par la consigne du propriétaire.
- Win+D et l'écran portrait : exclus par décision (issue #10).
- Le thème clair : pas demandé dans l'issue.
- Les planches sur le fond réel du propriétaire : il faudrait découvrir le bureau, donc réduire ses fenêtres. Le banc ne l'a pas fait.

## Remise en état

Build arrêté (`berth-win stop`), `--restore` (code 0), Berth installé relancé (pid 32896, sa garde 12096). Le dock et la plaque sont revenus au même rectangle qu'au départ (`[1757,2075 327x73]`). `settings.json` et `usage.json` sont identiques à la sauvegarde du début (sha256). Le premier plan est rendu à la fenêtre qui l'avait.

## À faire par le propriétaire

- Choisir la variante par défaut à partir de la planche, puis compléter l'ADR 0007.
- Regarder à l'œil un fond resté figé sous la plaque (constat 2) : changer de fenêtre derrière le dock et voir si la plaque suit.
- Regarder à l'œil l'ajout d'une icône (constat 1) : un recul du dock d'une image, vers la gauche.
- Le dock après un redémarrage d'Explorer, sans dossier ouvert.
- Les planches sur son fond réel.
