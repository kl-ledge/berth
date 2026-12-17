# Recette du mouvement, lot A (surfaces)

Date : 2026-12-16 à 23:55 puis 2026-12-17 jusqu'à 00:16, sur la machine du propriétaire, en son absence (accord : « Je vais dormir, tu peux tester sur mon pc à tes besoins »). Personne ne regardait l'écran : tout ce qui suit vient de captures GDI (`CopyFromScreen`, pixels physiques) et des journaux. Ce qui demande un œil humain est marqué **à confirmer par le propriétaire**.

## Build et machine

- Build : `bench/motion-ab` à `bef0322` (lots A et B complets), en debug (`tools/win/berth-win tauri build --debug`), dossier `berth-target-motion-bench`. Application séparée `dev.berth.app.dev`, réglages `Berth-dev`.
- Trois variantes locales, jamais versées :
  - A1 « transformée » : `probe-motion.css` importé en dernier, `transform: translateY(-8px) scale(.95) !important; transform-origin: 14px 0 !important` sur `.berth-menu`, `.berth-panel-window .berth-panel`, `.berth-preview` ;
  - A1 « fondu » : la même feuille avec `opacity: .5 !important; transform: none !important` ;
  - banc A13 et lot B : `bef0322` plus une ligne de journal par image du cadre d'accent (`bench: accent frame t=… put=… size=…`, dans `placement/preview.rs`) et un interrupteur `BERTH_BENCH_MINRECT=1` pour le lot B (voir `motion-lot-b.md`). Le tout retiré après le banc : `git status` propre.
- Windows 26H2, thème sombre, transparence activée. Écran principal 3840 × 2160 à 125 % ; écran portrait 2160 × 3840 à 150 % à x = −2160.
- **Le Berth installé (0.13.0) est resté en marche** pendant tout le banc (consigne : ne jamais l'arrêter). Les deux Berth tournaient ensemble : deux barres empilées (celle du debug en `[0,40 3840x32]`, sous celle de l'installé), deux docks superposés au même endroit, zone de travail `[0,72 3840x2088]` pendant le banc. Le dock visible était tantôt l'un, tantôt l'autre (ordre topmost). Tout clic du banc visait la barre ou le dock du build debug, vérifiés par `bt wins berth`.
- Changement de configuration : `berth-win stop`, l'exe debug avec `--restore`, `settings.json` de `Berth-dev` réécrit depuis la copie du début (champs `surface`, `glassPct`, `theme`, `motion`, `dockHide`), `berth-win run`, 14 s d'attente.
- Garde : `bt idle 120` avant la première action ; ensuite chaque action exigeait une inactivité au moins égale au temps écoulé depuis l'action précédente du banc (à 2 s près). Aucun refus de toute la nuit.
- Fenêtres créées par le banc : `bench-min` et `bench-p`, formulaires WinForms (`benchwin.ps1`). Fermées par `WM_CLOSE` à la fin.
- Captures : `docs/recette/captures/motion-ab-2026-12-17/` (local, hors git). Rafales prises par une aide du banc qui fait l'action puis capture en boucle dans le même processus (`burst.ps1`, une image toutes les 15 à 60 ms selon la taille de la zone) ; planches `*-s.png`, `*-sheet.png`.
- Porte complète (`tools/check.sh`) non relancée pendant le banc : le contrôleur l'a passée sur `bef0322`.

## Tâche 1 : le verre autour d'une carte qui bouge

Méthode : variante « transformée » (la première image de l'entrée, tenue), menu Berth (clic sur le logo de la barre debug) et centre de contrôle (icône réseau), capture et zoom ×4 sur le coin bas-droit de la fenêtre (rectangle relu par `bt fg`). Aperçu du dock : survol de l'icône PowerShell (deux fenêtres), zoom sur le coin bas-droit de sa fenêtre `[1692,1897 434x175]`.

| Transparence | Thème | Menu Berth | Centre de contrôle | Aperçu du dock |
|---|---|---|---|---|
| 100 | sombre | déborde (`a1-t-d100-menu-z`) | déborde (`a1-t-d100-cc-z`) | indéterminé (`a1-t-d100-prev-z`) |
| 50 | sombre | déborde (`a1-t-d50-menu-z`) | déborde (`a1-t-d50-cc-z`) | indéterminé |
| 0 | sombre | ne déborde pas (`a1-t-d0-menu-z`) | ne déborde pas (`a1-t-d0-cc-z`) | indéterminé |
| 100 | clair | déborde (`a1-t-l100-menu-z`) | déborde (`a1-t-l100-cc-z`) | indéterminé |
| 50 | clair | déborde (`a1-t-l50-menu-z`) | déborde (`a1-t-l50-cc-z`) | indéterminé |
| 0 | clair | ne déborde pas (`a1-t-l0-menu-z`) | ne déborde pas (`a1-t-l0-cc-z`) | indéterminé |

Lecture :
- Au-dessus de 0, la bande entre le bord de la carte réduite et le bord de la fenêtre est un rectangle flou, avec le liseré arrondi de DWM à son bord : le verre reste à la taille de la fenêtre, la carte bouge dedans. À 0, le texte du fond se lit jusqu'au bord de la carte.
- Aperçu du dock : la carte touche le bord de sa fenêtre dans toutes les configurations ; la sonde ne semble pas l'avoir réduite (la carte de l'aperçu est peut-être enveloppée autrement que `.berth-preview`). Pas de conclusion pour lui.
- Variante « fondu » (`a1-o-*-menu`, `a1-o-*-cc`, Transparence 100 et 50 sombre, 100 clair, 0 sombre) : sous verre, le fond derrière la carte à moitié transparente reste flou à pleine force (le code du fond n'est qu'une tache colorée) ; à 0, le fond se lit net à travers la carte. **Un fondu ne cache pas le fond flou de DWM.**

Décision proposée : **`GLASS_MOVES=no`**, comme l'interrupteur actuel (ADR 0004, « interim ») : le flou se voit autour d'une carte réduite à 50 et 100, dans les deux thèmes. À reporter dans l'ADR 0004 par le contrôleur, avec, sous « Not decided here », le constat du fondu : sous verre, le rectangle flou apparaît et disparaît d'un coup sous la carte qui fond ; seul le propriétaire peut décider d'ôter le fondu sous verre. **À confirmer par le propriétaire** : l'effet à l'œil.

## Tâche 13 : banc du lot A

Joué : menu Berth et centre de contrôle sous les trois niveaux à Transparence 0 sombre, sous Comme Windows à 100 sombre ; menu de l'application et « Fenêtre » (marche ← →) à 100 ; aperçu du dock à 100 ; cadre d'accent du placement à 100. Rafales d'images toutes les 30 à 45 ms.

| Cas | Niveau | Attendu | Observé | Verdict |
|---|---|---|---|---|
| Menu Berth, ouverture, opaque | Comme Windows | entre depuis son ancre | 2ᵉ image (~100 ms) : carte plus petite, à demi transparente, collée au logo ; pleine taille à la 4ᵉ (`a13-o0-full-mi`) | respecte |
| Menu Berth, fermeture (Échap), opaque | Comme Windows | sort en un mouvement | 2ᵉ image (~50 ms) estompée et réduite, partie à ~95 ms (`a13-o0-full-mo`) | respecte |
| Centre de contrôle, ouverture et fermeture, opaque | Comme Windows | entre depuis son ancre, sort en un mouvement | même lecture (`a13-o0-full-cc`) | respecte |
| Menu Berth, fermeture, opaque | Réduites | fondu seul | même taille, estompé à ~40 ms, parti à ~110 ms (`a13-o0-reduced`) | respecte |
| Menu Berth, ouverture, opaque | Réduites | fondu seul | ouverture non saisie (la rafale finit avant l'apparition) | non mesuré |
| Menu Berth, fermeture, opaque | Aucune | instantané | absent dès la 1ʳᵉ image (13 ms) (`a13-o0-none`) | respecte |
| Menu Berth, ouverture, opaque | Aucune | instantané | **trois images de transition** (faible, moitié, pleine) sur ~70 ms avant la carte complète (`a13-o0-none`, images 04 à 06) | à confirmer : probablement l'apparition de la fenêtre par DWM, pas la vue |
| Menu Berth, fermeture, verre 100 | Comme Windows | fondu seul (`GLASS_MOVES=no`) | même place, estompé, parti à la 3ᵉ image (`a13-g100-full`) | respecte |
| ← → depuis le menu Berth vers le menu de l'app, puis « Fenêtre », verre 100 | Comme Windows | pas de fenêtre vide pendant que la liste charge | menu de l'app estompé à la 1ʳᵉ image puis plein ; « Fenêtre » `[227,78 260x44]` montre sa seule ligne dès la 1ʳᵉ image (~16 ms), aucune image de verre vide (`a13-walk1-s`, `a13-walk2-s`) | respecte (une seule fenêtre listée) |
| Échap après un menu | — | le clavier revient quelque part | `bt fg` : la fenêtre au premier plan avant le menu (la console du build debug) dans les quatre cas | respecte ; le cas « menu ouvert sans fenêtre étrangère » n'a pas été joué |
| Aperçu du dock, images des fenêtres | Comme Windows | les images arrivent après leur carte | 1ʳᵉ image : carte de `bench-min` vide, image de `bench-p` déjà là ; image de `bench-min` à la suivante (~40 ms après) (`a13-prev2-s`) | respecte ; **à confirmer par le propriétaire** : l'effet à l'œil |

### Cadre d'accent sur une demi-zone 4K (Comme Windows, verre 100, sombre, Corail)

Glisser de `bench-min` vers le bord droit de l'écran principal : demi-zone droite, cible `1905 × 2000` pixels physiques. Une ligne de journal par image (`bench: accent frame`) :

- Sans capture en parallèle (`bt drag`) : **14 images en 156 ms**, `put` (`UpdateLayeredWindow` du cadre entier) de **10,8 à 12,8 ms** par image, taille .94 → 1 et opacité 13 → 255 régulières. Puis la fenêtre est posée (`placement: glide … 37 frames in 245 ms`).
- Avec une rafale de captures GDI plein écran en même temps : **5 images en 204 ms**, `put` de 20 à 59 ms (`a13-half-r-s`).

Lecture : pas de saccade mesurée quand la machine est libre (une image toutes les 11 à 13 ms), mais chaque image prend 11 à 13 ms du fil principal, l'essentiel d'une image à 60 Hz ; sous charge, l'animation tombe à 4 ou 5 images. La solution de repli (fondu seul, sans échelle, au-dessus d'un seuil de surface) reste à décider : **à confirmer par le propriétaire** à l'œil, de préférence pendant une compilation.

Le glisser vers le bord gauche du principal ne place rien : ce bord touche l'écran portrait, la fenêtre passe dessus (attendu).

## Non fait

- Tâche 1 : l'aperçu du dock (sonde inopérante sur sa carte, voir plus haut).
- Tâche 13 : menu d'application, tuile, dock (app et fond), liste de la zone de notification, horloge (mois suivant), jauge du volume au clic et au glisser, deuxième ouverture rapide pendant une sortie, clic à l'extérieur ; les niveaux Réduites et Aucune sous verre ; le placement dans un coin, en haut, avec Ctrl, en clair, accent Bleu, sur l'écran portrait à 150 % (rayon et trait) ; les autres niveaux pour le cadre.
- Tout ce qui est marqué « à confirmer par le propriétaire » ci-dessus.

## Remise en état

Fenêtres du banc fermées (`WM_CLOSE`, `bt wins powershell` : plus aucune). Build debug arrêté (`berth-win stop`), `--restore`. `settings.json` de `Berth-dev` remis depuis la copie du début (`cmp` identique). Zones de travail revenues à `[0,40 3840x2120]` et `[-2160,50 2160x3790]`, masquage automatique activé, barres natives masquées par le Berth installé, qui tourne toujours (pid 30992). Premier plan rendu à `Ledge Desktop` (0x30078), qui l'avait avant le banc.
