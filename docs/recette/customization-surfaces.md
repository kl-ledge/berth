# Recette de la personnalisation (lots A et B)

Date : 2026-12-16, de 17:24 à 17:48, sur la machine du propriétaire, en son absence (accord : « Tu as l'autorisation de vérifier sur mon windows »). Premier banc **interrompu** à 17:48 : le propriétaire est revenu (entrée clavier ou souris qui n'était pas celle du banc, puis premier plan passé à sa fenêtre Ledge Desktop). Le banc s'est arrêté à ce moment et a tout remis en place ; tout ce qui suit « Non fait » reste à jouer.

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

Les colonnes Liquide sombre (tuiles, menu de tuile) et Liquide clair viennent du retest (build `2fa4e01`, préfixes `rld`, `rll`).

Thème : « sombre » = thème de Windows (Auto en `td`, Sombre forcé en `od` et `ld`) ; « clair » = Clair forcé contre Windows sombre. Accent Corail, transparence 100, animations Comme Windows.

| Surface | Translucide sombre | Translucide clair | Opaque sombre | Opaque clair | Liquide sombre | Liquide clair |
|---|---|---|---|---|---|---|
| Tuiles | respecte (`c1-bg2`) | respecte (`tl-overview`) | respecte (`od-tiles`) | respecte (`ol-tiles`) | respecte, retest (`rld-tiles`) | respecte, retest (`rll-overview`) |
| Barre (bande) | respecte, panneau ouvert compris (`td-clock-w`) | respecte (`tl-bar`) | respecte (`od-bar`) | respecte (`ol-bar`) | respecte (`ld-bar`) | respecte, retest (`rll-bar`) |
| Menu Berth, menu de l'app, Fenêtre, Aide | respecte ; Aide 55 / 52 (`td-sheet-bar`) | respecte (`tl-berth-w`, `tl-flash-berthmenu`) | respecte (`od-berth-w`, `od-aide-*`) | respecte (`ol-berth-*`) | respecte (`ld-berth-w`) | respecte, retest (`rll-berth-w`, `rll-aide-*`) |
| Liste de la zone de notification | respecte, 56 / 51 (`td-tray-*`) | respecte, 252 / 236 (`tl-tray-*`) | respecte, 44 / 44 (`od-tray-*`) | respecte, 255 / 255 (`ol-tray-*`) | respecte (`ld-tray-w`) | respecte, 253 / 246, retest (`rll-tray-*`) |
| Centre de contrôle | respecte, 57 / 41 (`td-cc-*`) | respecte, 252 / 236 (`tl-cc-*`) | respecte, 56 / 56 (`od-cc-*`) | respecte, 246 / 246 (`ol-cc-*`) | respecte, 49 / 45 (`ld-cc-*`) | respecte, 253 / 247, retest (`rll-cc-*`) |
| Panneau de l'horloge | respecte, 57 / 41 (`td-clock-*`) | respecte, 252 / 236 (`tl-clock-*`) | respecte, 56 / 56 (`od-clock-*`) | respecte, 246 / 246 (`ol-clock-*`) | respecte, 50 / 46 (`ld-clock-*`) | respecte, 253 / 247, retest (`rll-clock-*`) |
| Dock (plaque) | respecte (`c1-dock`) | respecte (`tl-dock`) | respecte (`od-dock`) | respecte (`ol-dock`) | respecte (`ld-dock`) | respecte, retest (`rll-dock`) |
| Aperçu des fenêtres du dock | respecte, 57 / 41 (`td-preview-*`) | respecte, 252 / 236 (`tl-preview-*`) | respecte, 44 / 44 (`od-preview-*`) | respecte, 255 / 255 (`ol-preview-*`) | respecte, 31 / 25 (`ld-preview-*`) | respecte, 253 / 247, retest (`rll-preview-*`) |
| Menu clic droit d'une tuile | respecte, 57 / 41 (`td-tilemenu-*`) | respecte, 252 / 236 (`tl-tilemenu-*`) | respecte, 44 / 44 (`od-tilemenu-*`) | respecte, 255 / 255 (`ol-tilemenu-*`) | respecte, 34 / 29, retest (`rld-tilemenu-*`) | respecte, 253 / 247, retest (`rll-tilemenu-*`) |
| Menu du dock | respecte à l'œil, fond = dock, pas de mesure blanc / noir (`td-dockmenu-*`) | respecte à l'œil (`tl-dockmenu-*`) | respecte à l'œil (`od-dockmenu-*`) | respecte à l'œil (`ol-dockmenu-*`) | respecte à l'œil (`ld-dockmenu-w`) | respecte à l'œil, retest (`rll-dockmenu-w`) |
| Recherche | respecte, 51 / 44 (`td-search-*`) | respecte, 246 / 239 (`tl-search-*`) | respecte, 44 / 44 (`od-search-*`) | respecte, 255 / 255 (`ol-search-*`) | respecte, 33 / 27 (`ld-search-*`) | respecte, 247 / 240, retest (`rll-search-*`) |
| Aperçu de placement | respecte ; retest 86 / 36 (`rtd-placement`, `rtd-2-placement-b`) | respecte ; retest 251 / 227 (`rtl-placement`, `rtl-2-placement-b`) | **ne respecte pas**, avant et après `da106bd` : retest 87 / 37 (`rod-placement`, `rod-2-placement-b`) | **ne respecte pas**, avant et après `da106bd` : retest 251 / 227, mêmes valeurs qu'en Translucide (`rol-placement`, `rol-placement-b`) | retest : verre, 66 / 16 (`rld-placement`, `rld-placement-b`) | retest : verre, 251 / 227, comme le Translucide (`rll-placement`, `rll-placement-b`) |
| Réglages | sans objet : opaque voulu (`td-settings`, `rtd-settings`) | sans objet : opaque, clair (`tl-settings`) | non capturé | non capturé | non capturé | non capturé |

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

Retest, build `2fa4e01`, Translucide, thème Auto, écran principal. État relevé par `bt wins berth` (fenêtre du dock `[0,2028 3840x132]` et plaque) et capture du bas de l'écran. Fenêtre du banc : `bench-2`, 340 × 400.

| Mode | Cas | Dock | Capture |
|---|---|---|---|
| Fenêtre qui le touche | fenêtre loin du dock | visible | `bt-touch-0` |
| Fenêtre qui le touche | fenêtre glissée sur la plaque (`[1750,1815 340x400]`) | caché (`vis=False`, glissé à y = 2096) | `bt-touch-on` |
| Fenêtre qui le touche | même fenêtre glissée à côté (`[2730,1815]`), dans la bande du bas sans toucher la plaque | visible | `bt-touch-beside` |
| Fenêtre qui le touche | fenêtre agrandie | caché | `bt-touch-max` |
| Fenêtre qui le touche | pointeur au bord bas (1920,2159), puis remonté (1920,1200) | revient, puis repart | `bt-touch-reveal`, `bt-touch-leave` |
| Toujours | au repos | caché | `bt-always-0` |
| Toujours | pointeur au bord bas en x = 1920, puis en x = 1000 ; remonté | revient les deux fois, repart | `bt-always-reveal`, `bt-always-reveal-x1000`, `bt-always-leave` |
| Toujours | fenêtre posée sur la moitié droite par glisser au bord | descend jusqu'en bas : `[1918,42 1919x2115]`, contre `1919x2047` avec la bande retirée | `bt-always-snapped` |
| Fenêtre agrandie (défaut) | fenêtre glissée sur la plaque | visible (inchangé) | `bt-max-on` |
| Fenêtre agrandie (défaut) | fenêtre agrandie ; pointeur au bord bas ; remonté | caché ; revient ; repart | `bt-max-max`, `bt-max-reveal`, `bt-max-leave` |

L'écran portrait n'a pas de dock dans ces réglages (`dockScreens` par défaut) : sans objet. Le plein écran n'a pas été rejoué.

## Lot B — touches

Retest, build `2fa4e01` lancé avec `BERTH_BENCH_INJECTED_AS_PHYSICAL=1` : `placement: bench mode, injected keys count as physical for the placement keys` dans `berth.log`. Le mode éprouve les décisions du crochet, pas un vrai clavier. Fenêtre de frappe : `bench-type`, formulaire du banc avec un champ de texte dont le contenu est écrit dans `bench-type.txt` à chaque changement (pas le Bloc-notes : le Bloc-notes de Windows 11 peut ouvrir un onglet dans une fenêtre existante du propriétaire, et le fichier donne le texte exact). Disposition du fil de la fenêtre : `Français (Belgique) fr-BE`, l'AZERTY belge du propriétaire. `bt fg` vérifié avant chaque touche. Touches par `keybd_event` sans code de balayage ; AltGr = Ctrl gauche (`A2`) + Alt droite (`A5`).

| Touches | Texte | Fenêtre |
|---|---|---|
| a | `a` | inchangée |
| AltGr + é | `a@` | inchangée |
| AltGr + " | `a@#` | inchangée |
| AltGr + E | `a@#€` | inchangée |
| Ctrl + Alt gauche + D, F, G | rien | tiers gauche, milieu, droit (`[10,42 1266x2040]`, `[1286,42 1267x2040]`, `[2563,42 1267x2040]`) |
| Ctrl + Alt gauche + R, Y | rien | deux tiers gauche, droite (`[10,42 2543x2040]`, `[1286,42 2544x2040]`) |
| Ctrl + Alt gauche + U, I, J, K | rien | quarts haut gauche, haut droit, bas gauche, bas droit (`1905x1015`) |
| Ctrl + Alt gauche + ←, → | rien | moitié gauche, droite (`1905x2040`) |
| Ctrl + Alt gauche + ↑, puis ↓ | rien | `[10,42 3820x2040]` pour les deux : ↓ n'a pas changé le rectangle laissé par ↑ |
| AltGr + D (Ctrl gauche + Alt droite + D) | rien | inchangée : pas de placement |

Aucun caractère n'a été avalé et aucune combinaison de placement n'a écrit dans le champ (`bench-type.txt`). Capture finale : `bk-type`.

## Lot A — réglages, retest

- **Transparence** (Translucide sombre, panneau de l'horloge, même pixel sur blanc / noir) : 0 → 44 / 44 (opaque, la carte du thème) ; 50 → 51 / 42 ; 100 → 57 / 41, exactement les valeurs du premier banc (`g0-clock-*`, `g50-clock-*`, `g100-clock-*`, tuiles `g0-tiles`, `g50-tiles`, `g100-tiles`).
- **Accent Personnalisé** `#f0e68c` (kaki clair) : en Clair forcé, la page dit « Ajustée pour rester lisible » et l'accent est assombri en olive (jour courant, curseur, onglet) ; en Sombre, la couleur est gardée telle quelle avec une encre sombre (`cu-sheet` : `cu-light-settings`, `cu-dark-settings`, `cu-light-clock`, `cu-dark-clock`).
- **Animations** Comme Windows / Réduites / Aucune : rafales de 8 images sur la loupe du dock (`mo-system-mag`, `mo-reduced-mag`, `mo-none-mag`). **Non concluant** : un seul `SetCursorPos` ne déclenche pas la loupe, même avec Comme Windows ; il faut des déplacements répétés, que la rafale ne fait pas.

## Retest après correctifs

Build debug `2fa4e01` (exe du 2026-12-16 18:09), 18:13 à 18:46, propriétaire absent (`inactif depuis 564 s` au départ). Même garde qu'au premier banc ; elle n'a pas refusé. La console du build debug a été réduite (`ShowWindow`, fenêtre créée par `berth-win run`) après chaque lancement, pour ne plus recouvrir les tuiles.

| Défaut | Correctif | Résultat |
|---|---|---|
| « Grande » coupé dans le menu de tuile | `ab7a0e4`, `2fa4e01` | **corrigé** : menu à 272 px de large (288 en Opaque, avec l'ombre), la rangée tient dans la carte en sombre et en clair, en Opaque, Translucide et Liquide (`rtd-tilemenu-w`, `rol-tilemenu-w`, `rtl-tilemenu-w`, `rld-tilemenu-w`, `rll-tilemenu-w`). |
| Menu du dock sur la plaque | `24e7749` | **corrigé** : `[1732,2016 220x68]` en Translucide, bas à 2084, plaque à 2092 ; en Opaque `[1724,2016 236x96]` avec l'ombre, la carte reste au-dessus de l'icône (`rtd-dockmenu-b`, `rol-dockmenu-w`). |
| Pastille Windows bleue | `48392eb` | **corrigé** : Corail choisi, la pastille Windows montre `#c21c14` (194,28,20), le rouge de Windows (`rtd-settings`) ; idem avec l'accent Personnalisé (`cu-*-settings`). |
| Aperçu de placement acrylique en Opaque | `da106bd` | **non corrigé**. Le journal montre la nouvelle teinte (`placement preview: Opaque accent Acrylic { rgba: [255, 254, 251, 255] } on`), mais la plaque reste transparente : Opaque sombre 87 sur blanc / 37 sur noir (`rod-placement`, `rod-2-placement-b`), Opaque clair 251 / 227 (`rol-placement`, `rol-placement-b`). Ce sont les valeurs du Translucide (86 / 36 et 251 / 227 : `rtd-placement`, `rtd-2-placement-b`, `rtl-placement`, `rtl-2-placement-b`). Seul le Liquide change (66 / 16 en sombre). Comme l'avait vu `dock-accent.md`, l'accent acrylique de Windows garde son propre flou sous la teinte : même à 255, il ne rend pas une surface pleine. |

Règle non tenue pendant le retest : dans le premier passage Opaque sombre, le script cherchait les icônes du dock d'après la plaque de verre, absente en Opaque ; il a fait deux clics droits en (30,2118), hors du dock, sur le bureau de Windows (`explorer`). Le menu contextuel du bureau s'est ouvert, puis a été fermé par le clic suivant du banc, sur `bench-bg`, sans rien choisir. Le script a été corrigé (positions fixes des icônes) et le passage refait (`rod-*`).

## Non fait

- US-International (AltGr+D = ð) : non fait, demande le go du propriétaire (changement de disposition).
- Animations : mesure non concluante (voir plus haut) ; à regarder à l'œil par le propriétaire.
- Suivi en direct d'un changement de l'accent de Windows (interdit au banc).
- Dock : plein écran, écran portrait.
- Réglages en Opaque et en Liquide (fenêtre opaque voulue).
- `tools/check.sh` : pas relancé, le contrôleur l'a passé après les correctifs.

## Écarts trouvés

1. **Menu de tuile : la rangée de taille déborde de la carte.** « Grande » est coupé au bord droit du menu, dans toutes les configurations jouées (`td-tilemenu-w`, `tl-tilemenu-w`, `od-tilemenu-w`, `ol-tilemenu-w`). Les tailles proposées sont « Petite / Large / Grande ». Corrigé au retest.
2. **Aperçu de placement acrylique en Opaque** (`od-placement`, `ol-placement`) : `placement/preview.rs` l'habille toujours en acrylique, quelle que soit la surface ; il suit bien le thème forcé. En Liquide, il est rendu comme en Translucide (`ld-placement`). **Toujours là au retest**, après `da106bd` (voir « Retest après correctifs »).
3. **Le menu du dock recouvre le dock** : sa fenêtre descend sur la plaque et le haut de l'icône cliquée (`td-dockmenu-w` : menu `[1690,2050 220x68]`, plaque à partir de y = 2092 ; `od-dockmenu-b` : `[1682,2022 236x96]`). Corrigé au retest.
4. **Pastille Windows bleue tant qu'elle n'est pas choisie** (`td-settings`) : elle montre `#0078d4` au lieu de l'accent réel de Windows (rouge sur cette machine). Corrigé au retest.
5. À noter, sans être un défaut : en Translucide clair, le menu Berth laisse voir nettement le contenu des tuiles au travers (`tl-flash-berthmenu`).

## Remise en état

Fenêtres du banc fermées par `WM_CLOSE` (`bt wins powershell` : aucun processus). Build debug arrêté (`berth-win stop`, deux processus), `--restore` (code 0), plus aucune console du build debug ouverte. `settings.json` de `Berth-dev` remis depuis la copie du début, identique octet pour octet (`cmp`). Le premier plan était déjà à `Ledge Desktop` (0x30078), rendu par le propriétaire lui-même. Le Berth installé n'a pas été relancé par le banc : c'est au contrôleur de le faire.

Retest : fenêtres du banc fermées par `WM_CLOSE`, build debug arrêté (`berth-win stop`, deux processus), `--restore` (code 0), plus aucune console du build debug, `settings.json` de `Berth-dev` remis depuis la copie du début (`cmp` identique). Premier plan : `Ledge Desktop` (0x30078). Le Berth installé n'a pas été relancé.
