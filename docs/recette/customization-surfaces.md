# Recette de la personnalisation (lots A et B)

Date : 2026-12-16, de 17:24 à 17:48, sur la machine du propriétaire, en son absence (accord : « Tu as l'autorisation de vérifier sur mon windows »). **Banc interrompu** à 17:48 : le propriétaire est revenu (entrée clavier ou souris qui n'était pas celle du banc, puis premier plan passé à sa fenêtre Ledge Desktop). Le banc s'est arrêté à ce moment et a tout remis en place ; tout ce qui suit « Non fait » reste à jouer.

## Build et machine

- Build : `feat/customization` à `cbeeebc`, en debug (`tools/win/berth-win tauri build --debug`, exe du 2026-12-16 17:20, après le commit de 17:16), dossier `berth-target-custom`. Application séparée `dev.berth.app.dev`, réglages `Berth-dev`. Lancée par `tools/win/berth-win run`, sans le mode banc des touches injectées (aucune touche de placement jouée).
- Le Berth installé était arrêté (`taskkill` puis `--restore`) par le contrôleur avant le banc ; le banc n'y a pas touché, ni à son `settings.json`.
- Chaque changement de configuration : `berth-win stop`, l'exe debug avec `--restore` (code 0 à chaque fois), modification du `settings.json` de `Berth-dev` (`surface`, `theme`, `accent`), `berth-win run`, 12 s d'attente.
- Windows 26H2, thème **sombre** (`AppsUseLightTheme` = 0, `SystemUsesLightTheme` = 0), transparence activée, accent de Windows **rouge** (`AccentPalette` : `FAA683 F38064 E73D2E E2241A C21C14 9A120D 6B0605`). Rien de cela n'a été changé.
- Écran principal 3840 × 2160 à 125 %, à l'origine ; écran portrait 2160 × 3840 à 150 % à x = −2160 (pas utilisé).
- Contrôle automatique : le contrôleur a passé la porte complète après les derniers commits (cargo test du workspace, clippy, fmt, tsc, `pnpm -r test`, eslint, prettier : tout vert). `tools/check.sh` n'a pas été relancé pendant le banc (une seule suite lourde à la fois).

## Règles tenues

- Fenêtres créées par le banc : `bench-bg`, formulaire WinForms *per-monitor v2* (`benchwin.ps1`) sur `[360,40 3480x1980]`, dont le fond passe de blanc à noir à chaque clic ; `bench-2`, le même formulaire en petit, pour donner deux fenêtres à l'icône PowerShell du dock (l'aperçu ne s'ouvre qu'à partir de deux fenêtres) et pour l'aperçu de placement. Les deux ont été fermées par `WM_CLOSE`.
- Garde avant chaque action (clic, clic droit, appui, relâchement, touche, lancement) : avant la première, `bt idle 120` a répondu `inactif depuis 3099 s`. Ensuite, comme dans `lot-6.md`, chaque action exigeait qu'aucune entrée ne soit venue depuis l'action précédente du banc (`bt idle` ≥ temps écoulé depuis cette action, à 2 s près), sinon le script s'arrêtait. `SetCursorPos` (survols) ne compte pas comme entrée, les clics oui.
- Deux arrêts de la garde :
  - 17:31, une entrée inexpliquée 8 s après un clic du banc ; le banc a attendu, sans rien faire, `inactif depuis 134 s`, et le premier plan était toujours `bench-bg`, puis a repris ;
  - 17:48, nouvelle entrée étrangère, puis le premier plan à `Ledge Desktop` (0x30078) : arrêt définitif.
- Clics : sur les fenêtres du banc et sur les fenêtres de Berth-dev (barre, dock, tuiles, réglages). Touches : Alt+Espace avec `bench-bg` au premier plan (`bt fg` vérifié), Échap avec la recherche ou un panneau de Berth-dev au premier plan. Le centre de contrôle a été ouvert et capturé, jamais touché à l'intérieur (pas de « Mode sombre », pas de curseur).
- **Écart** : dans la configuration Verre liquide sombre, le clic droit sur la tuile horloge, en (260,120), est tombé sur la fenêtre console du build debug (Windows Terminal, créée par `berth-win run`), venue au premier plan à ce lancement au-dessus des tuiles. Le clic droit de Windows Terminal peut coller le presse-papiers dans cette console ; c'est l'entrée standard du Berth debug, pas une fenêtre du propriétaire. Aucune fenêtre du propriétaire n'a reçu de clic ni de touche.
- Pas de Win+D, pas de redémarrage d'Explorer, pas de changement du thème, de l'accent ni de la disposition clavier de Windows.
- Captures : `CopyFromScreen` (GDI), pixels physiques, dans `%TEMP%\berth-trial\test\` (hors git). Préfixes : `td` Translucide sombre, `tl` Translucide clair, `od` Opaque sombre, `ol` Opaque clair, `ld` Liquide sombre ; suffixe `-w` sur fond blanc, `-b` sur fond noir. Une valeur « blanc / noir » est la couleur d'un même pixel du panneau sur les deux fonds : égale = opaque, différente = verre.

## Lot A — surfaces

Thème : « sombre » = thème de Windows (Auto en `td`, Sombre forcé en `od` et `ld`) ; « clair » = Clair forcé contre Windows sombre. Accent Corail, transparence 100, animations Comme Windows.

| Surface | Translucide sombre | Translucide clair | Opaque sombre | Opaque clair | Liquide sombre | Liquide clair |
|---|---|---|---|---|---|---|
| Tuiles | respecte (`c1-bg2`) | respecte (`tl-overview`) | respecte (`od-tiles`) | respecte (`ol-tiles`) | non mesuré : console debug devant (`ld-tiles`) | non fait |
| Barre (bande) | respecte, panneau ouvert compris (`td-clock-w`) | respecte (`tl-bar`) | respecte (`od-bar`) | respecte (`ol-bar`) | respecte (`ld-bar`) | non fait |
| Menu Berth, menu de l'app, Fenêtre, Aide | respecte ; Aide 55 / 52 (`td-sheet-bar`) | respecte (`tl-berth-w`, `tl-flash-berthmenu`) | respecte (`od-berth-w`, `od-aide-*`) | respecte (`ol-berth-*`) | respecte (`ld-berth-w`) | non fait |
| Liste de la zone de notification | respecte, 56 / 51 (`td-tray-*`) | respecte, 252 / 236 (`tl-tray-*`) | respecte, 44 / 44 (`od-tray-*`) | respecte, 255 / 255 (`ol-tray-*`) | respecte (`ld-tray-w`) | non fait |
| Centre de contrôle | respecte, 57 / 41 (`td-cc-*`) | respecte, 252 / 236 (`tl-cc-*`) | respecte, 56 / 56 (`od-cc-*`) | respecte, 246 / 246 (`ol-cc-*`) | respecte, 49 / 45 (`ld-cc-*`) | non fait |
| Panneau de l'horloge | respecte, 57 / 41 (`td-clock-*`) | respecte, 252 / 236 (`tl-clock-*`) | respecte, 56 / 56 (`od-clock-*`) | respecte, 246 / 246 (`ol-clock-*`) | respecte, 50 / 46 (`ld-clock-*`) | non fait |
| Dock (plaque) | respecte (`c1-dock`) | respecte (`tl-dock`) | respecte (`od-dock`) | respecte (`ol-dock`) | respecte (`ld-dock`) | non fait |
| Aperçu des fenêtres du dock | respecte, 57 / 41 (`td-preview-*`) | respecte, 252 / 236 (`tl-preview-*`) | respecte, 44 / 44 (`od-preview-*`) | respecte, 255 / 255 (`ol-preview-*`) | respecte, 31 / 25 (`ld-preview-*`) | non fait |
| Menu clic droit d'une tuile | respecte, 57 / 41 (`td-tilemenu-*`) | respecte, 252 / 236 (`tl-tilemenu-*`) | respecte, 44 / 44 (`od-tilemenu-*`) | respecte, 255 / 255 (`ol-tilemenu-*`) | non mesuré (clic sur la console, voir plus haut) | non fait |
| Menu du dock | respecte à l'œil, fond = dock, pas de mesure blanc / noir (`td-dockmenu-*`) | respecte à l'œil (`tl-dockmenu-*`) | respecte à l'œil (`od-dockmenu-*`) | respecte à l'œil (`ol-dockmenu-*`) | respecte à l'œil (`ld-dockmenu-w`) | non fait |
| Recherche | respecte, 51 / 44 (`td-search-*`) | respecte, 246 / 239 (`tl-search-*`) | respecte, 44 / 44 (`od-search-*`) | respecte, 255 / 255 (`ol-search-*`) | respecte, 33 / 27 (`ld-search-*`) | non fait |
| Aperçu de placement | respecte (`td-placement`) | respecte, clair (`tl-placement`) | **ne respecte pas** : acrylique, 146 sur fond blanc (`od-placement`) | **ne respecte pas** : acrylique, 227 comme en Translucide (`ol-placement`) | verre, mais rendu identique au Translucide (146 sur blanc, comme `od`) (`ld-placement`) | non fait |
| Réglages | sans objet : opaque voulu (`td-settings`) | sans objet : opaque, clair (`tl-settings`) | non capturé | non capturé | non capturé | non fait |

Lecture :
- Les panneaux de la barre ont bien leur fenêtre à eux (`[3524,38 308x414]` pour l'horloge, coins arrondis DWM) et la bande de la barre garde son verre pendant qu'ils sont ouverts.
- En Translucide sombre, les menus de la barre et la recherche portent un verre très teinté : 3 à 7 niveaux d'écart entre blanc et noir, contre 16 pour le panneau de l'horloge et le centre de contrôle. Le texte reste lisible sur les deux fonds.
- En Translucide clair, le menu Berth posé sur les tuiles laisse nettement voir le « 16 » de la tuile horloge au travers (`tl-flash-berthmenu`, dernières images) ; le texte du menu reste lisible, mais c'est la surface la plus transparente du banc.
- En Opaque, les deux fonds donnent exactement le même pixel partout, sauf pour l'aperçu de placement.
- Les fenêtres des panneaux sont un peu plus grandes en Opaque (marge d'ombre : horloge `[3516,38 324x442]`).

## Lot A — réglages

- **Accent Corail** : le rendu de toutes les configurations ci-dessus.
- **Accent Bleu**, choisi dans la page Apparence, en direct : la page, le soulignement de l'app active dans le dock et le jour courant du panneau de l'horloge passent au bleu sans relance (`td-sheet-blue` : `td-accent-blue-settings`, `-dock`, `-clock`). `settings.json` : `"accent": "blue"`.
- **Accent Windows**, lecture seule : avant le choix, la pastille Windows montre un bleu `#0078d4` (valeur de repli du code) alors que l'accent de Windows est rouge (`td-settings`). Une fois choisie, la pastille montre `#c21c14` (nuance foncée de la palette de Windows, celle du thème clair) et l'interface prend une nuance claire de ce rouge (`td-accent-win-settings`, `td-accent-win-dock`). Le suivi en direct d'un changement de l'accent de Windows n'a pas été joué (interdit au banc).
- **Thème forcé Clair** contre Windows sombre : tuiles, barre, dock, panneaux, menus, aperçu des fenêtres et aperçu de placement passent en clair (`tl-*`, `ol-*`). Ouverture du menu Berth et du panneau de l'horloge filmée en rafale (14 et 12 images, toutes les 30 ms environ) : le menu apparaît en fondu, déjà clair ; aucune image sombre (`tl-flash-berthmenu`, `tl-flash-clock`).
- **Thème forcé Sombre** avec Windows sombre : rendu identique à Auto (`od`, `ld`).
- Les icônes de la zone de notification restent dessinées pour la barre des tâches sombre de Windows : en Clair forcé, celles de Claude et de « Retirer le périphérique » sont presque invisibles (`tl-tray-w`). Accepté par la spec (§ 1), et dit sous le réglage.

## Lot B — dock

Non fait (banc interrompu avant).

## Lot B — touches

Non fait (banc interrompu avant). Le build n'a pas été lancé en mode banc des touches injectées.

## Non fait

- La colonne Verre liquide clair entière ; les tuiles et le menu de tuile en Liquide sombre ; les Réglages en Opaque et en Liquide.
- Accent Personnalisé (couleur libre) et « Ajustée pour rester lisible ».
- Transparence 0 et 50 (100 = toutes les configurations ci-dessus).
- Animations : Comme Windows, Réduites, Aucune (loupe, bulle).
- Lot B en entier : les trois modes de « Masquer le dock » sur les deux écrans, fenêtre posée sur la plaque, à côté, agrandie, plein écran, retour par le bas de l'écran ; les touches sur AZERTY belge (AltGr+é, AltGr+", AltGr+E ; Ctrl + Alt gauche + D F G R Y U I J K et flèches).
- US-International (AltGr+D = ð) : non fait, demande le go du propriétaire (changement de disposition).
- Lisibilité des menus de la barre de gauche sur fond blanc ou noir : ils tombent sur les tuiles, hors de la fenêtre de fond du banc.

## Écarts trouvés

1. **Menu de tuile : la rangée de taille déborde de la carte.** « Grande » est coupé au bord droit du menu, dans toutes les configurations jouées (`td-tilemenu-w`, `tl-tilemenu-w`, `od-tilemenu-w`, `ol-tilemenu-w`). Les tailles proposées sont « Petite / Large / Grande ».
2. **Aperçu de placement acrylique en Opaque** (`od-placement`, `ol-placement`) : `placement/preview.rs` l'habille toujours en acrylique, quelle que soit la surface ; il suit bien le thème forcé. En Liquide, il est rendu comme en Translucide (`ld-placement`).
3. **Le menu du dock recouvre le dock** : sa fenêtre descend sur la plaque et le haut de l'icône cliquée (`td-dockmenu-w` : menu `[1690,2050 220x68]`, plaque à partir de y = 2092 ; `od-dockmenu-b` : `[1682,2022 236x96]`).
4. **Pastille Windows bleue tant qu'elle n'est pas choisie** (`td-settings`) : elle montre `#0078d4` au lieu de l'accent réel de Windows (rouge sur cette machine).
5. À noter, sans être un défaut : en Translucide clair, le menu Berth laisse voir nettement le contenu des tuiles au travers (`tl-flash-berthmenu`).

## Remise en état

Fenêtres du banc fermées par `WM_CLOSE` (`bt wins powershell` : aucun processus). Build debug arrêté (`berth-win stop`, deux processus), `--restore` (code 0), plus aucune console du build debug ouverte. `settings.json` de `Berth-dev` remis depuis la copie du début, identique octet pour octet (`cmp`). Le premier plan était déjà à `Ledge Desktop` (0x30078), rendu par le propriétaire lui-même. Le Berth installé n'a pas été relancé par le banc : c'est au contrôleur de le faire.
