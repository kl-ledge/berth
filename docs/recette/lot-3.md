# Recette du lot 3 : le dock

Date : 2026-12-07, sur la machine du propriétaire. Quatre séances :
- banc de la sonde et banc de la tâche 6 (build de debug `9d17b0b`) ;
- banc de recette du contrôleur (build de debug `f9e2ca3`) ;
- deuxième banc intégré, mené par Nova, de 12:19 à 12:52, sur la release intégrée `f88676d`.

Les heures des deux premières séances n'ont pas été notées.

Machine :
- Windows 26H2, build 26300, thème sombre.
- Écran principal (`DISPLAY2`) : 3840 × 2160 à 125 %, à l'origine. Le dock vit sur cet écran (décision 4A).
- Écran portrait (`DISPLAY1`) : 2160 × 3840 à 150 %, à x = −2160.
- Explorer tourne. Le Berth installé masque la barre native (masquage automatique activé).

Commandes au banc : `tools/win-test/bt` (`wins`, `mon`, `taskbars`, `fg`, `shot`, `click`, `rclick`, `drag`), la sonde de `berth-shell` (`--appbar bottom 85`, `--dock`, `--dock-events`) et le journal `berth.log`.
- Avant chaque passage du build de debug, le Berth installé est arrêté (`taskkill` sur son `berth.exe`, puis `berth.exe --restore`). Le propriétaire a donné sa permission le 2026-12-07. Le Berth installé est relancé à la fin.
- Les réglages de debug (`%APPDATA%\Berth-dev\settings.json`) sont sauvegardés avant le passage et remis après. Le build du lot 2 qui partage cette identité garde ainsi un fichier qu'il sait lire.
- Les clics ne visent que le dock, une fenêtre Explorateur de test ouverte par le banc ou le bureau.
- Après chaque passage, l'état de référence est contrôlé. Avant l'installation de l'intégration : zones de travail `[0,40 3840x2120]` et `[-2160,48 2160x3792]`. Après (08:25) : `[0,40 3840x2035]` et `[-2160,48 2160x3792]`. Dans les deux cas, masquage automatique activé et barres natives masquées.
- Règle ajoutée par Nova après l'incident C7 du banc intégré 2 : une action du banc s'arrête si `bt fg` ne montre pas une fenêtre créée par le banc lui-même (pid ou handle). Aucune action sur un processus entier (« Quitter ») hors d'un processus de test dédié.

## Builds recettés

- **Sonde de `berth-shell`** : ligne 1 (`--appbar bottom 85`), avec le Berth du lot 2 installé et en marche. Ligne 7 (`--dock`, `--dock-events`), au moment de la tâche 5.
- **Build de debug `9d17b0b`** (identité `dev.berth.app.dev`), le Berth installé du lot 2 arrêté : lignes 2 à 6 et 22.
- **Build de debug `f9e2ca3`**, après le rebase sur `feat/lot-2` (`8f3a655`), le Berth intégré installé arrêté : lignes 2, 6 à 8, 11, 12, 14 à 19 et 21 (scénarios R1 à R9 du journal). Captures locales `dock-rest`, `dock-hover`, `dock-menu`, `dock-menu2`, `m3`, `dock-pinned` et `s2` dans `%TEMP%\berth-trial\test`, non versées.
- **Release intégrée `f88676d`** (`integration/lots-2-5`, le lot 3 jusqu'à `b19c566`), installée par Nova : lignes 22, 23, 28 à 31. Installeur `Berth_0.1.0_x64-setup-integration.exe`, 4 202 169 octets, sha256 `e4bb684f…80dbb37`. Compte rendu : `docs/recette/integration-lots-2-5-run2.md` (scénarios A, B et C), sur la branche d'intégration.
- **Aucun build installé ni passé au banc** ne contient les commits qui suivent `b19c566` : `e5decf5`, `ff5b545`, `1efb334`, `789310b`, `7bb73d3`, `85dace2`, `5543ae3`, `84f0662` et `b2521fb`. Ils ne sont vérifiés que par les tests (lignes 9, 26, 27, 29 et 30).
- Les commits `08a1ceb`, `135bc78`, `0426258` et `b19c566` ont été écrits dans Cursor (Rio pour les trois premiers, Sol pour le dernier), en dehors du suivi du lot. Ils ont été relus après coup (`fix-wave-b-review.md`). La relecture a trouvé un défaut critique dans `b19c566` (ligne 26), corrigé par `e5decf5`. Leurs lignes `Co-Authored-By` (Rio, Sol, Cursor) n'ont pas été réécrites.

Réglages :
- Build de debug : réglages de debug en version 3, surface translucide. Ils ont été sauvegardés avant chaque passage et remis après. Les épinglages, l'ordre et le séparateur des lignes 16 à 18 ont été écrits dans ce fichier, puis effacés par la remise.
- Release intégrée : réglages du propriétaire, en version 4 (schéma de l'intégration), surface translucide. Nova les a sauvegardés, et la surface n'a pas été changée pendant le banc 2.

## Résultats

33 lignes :
- 14 réussies ;
- 10 échecs puis corrections :
  - 3 rejouées au banc : lignes 3, 6 et 23. La ligne 23 n'a été rejouée qu'au repos.
  - 7 vérifiées par les tests seulement : lignes 9, 13, 15, 19, 24, 29 et 30.
- 2 partielles : lignes 8 et 31 ;
- 7 non mesurées : lignes 10, 20, 25, 26, 27, 32 et 33.

Captures : seules celles du banc intégré 2 sont versées, dans `docs/recette/captures/integration-2/`, et elles sont à Nova. Les captures du banc de recette du contrôleur sont restées sur la machine. Les lignes sans capture nomment la preuve relevée (`bt wins`, `bt mon`, journal, sortie de test).

| # | Scénario | Attendu | Observé | Capture |
|---|---|---|---|---|
| 1 | Sonde : réserve en bas de 85 px sur le principal (`--appbar bottom 85`) | Bande accordée en bas, zone de travail réduite de 85 px, rendue à la sortie | Accordée `(0,2075,3840,85)`. Travail `[0,40 3840x2035]` (2120 − 85), puis `[0,40 3840x2120]` à la sortie. **Non mesuré** : le travail `[0,0 3840x2015]` avec la barre native visible, que le Berth installé garde masquée | sans capture ; preuve : `bt mon` |
| 2 | Dock au démarrage : sa bande et la zone de travail | Dock de 85 px (68 × 1,25) posé sur sa bande, centré. Travail du principal réduit d'autant, portrait inchangé | `9d17b0b` : dock `[1685,2075 469x85]`, visible, centré. Travail `[0,40 3840x2035]`, portrait `[-2160,48 2160x3792]`. `f9e2ca3` (R1) : dock `[1630,2075 579x85]` sur sa bande, même travail | `dock-rest` (locale) ; preuve : `bt wins`, `bt mon` |
| 3 | Dock placé après son affichage | Le dock reste sur sa bande quand il s'affiche, au départ et quand il revient | **Échec puis correction.** La sonde a montré qu'une fenêtre de barre déjà placée puis affichée est remontée par Explorer au-dessus de sa réserve : y = 2075 après le placement, y = 1990 après `ShowWindow`. Corrigé par `ead5f49` (placement après chaque affichage). Le rebase l'a ensuite repris dans `show_at` du lot 2 (`5790114`, `3210ac9`). Rejoué : y = 2075 au premier affichage et au retour du plein écran (`9d17b0b`), puis y = 2075 sur `f9e2ca3` (R1) | sans capture ; preuve : trace de la sonde, `bt wins` |
| 4 | Fenêtre agrandie | Elle s'arrête au-dessus du dock | Explorateur de test agrandi : bas du cadre à 2075 | sans capture ; preuve : `bt wins explorer` |
| 5 | Réserves de la barre et du dock | Pas d'aller-retour de `PosChanged` entre la barre et le dock | 4 lignes `reserve`/`set_rect` sur tout le passage (`9d17b0b`) | sans capture ; preuve : journal |
| 6 | Barres du haut avec le dock (code du lot 2) | Barres à y = 0 | **Échec puis correction (lot 2).** Sur `9d17b0b` : barres accordées en (0,0…) mais posées une barre plus bas, `[0,40 3840x40]` et `[-2160,48 2160x48]` (Explorer les déplace à l'affichage). Signalé à Nova. Corrigé par `05259ee` du lot 2, que le rebase a apporté. Rejoué sur `f9e2ca3` (R1) : barres à y = 0 | sans capture ; preuve : `bt wins` |
| 7 | Icônes, marques et séparateur automatique | Vraies icônes. Épinglées, séparateur automatique, puis applications ouvertes avec un point. Marque corail sur l'application au premier plan | R2 : Explorateur épinglé, séparateur automatique, applications ouvertes avec leurs points gris, marque corail sur l'application au premier plan. Sonde `--dock` : icônes justes. `--dock-events` : `WindowsChanged` 244 ms après un lancement, 2391 ms après une fermeture. **Non mesuré** : icônes et titres des applications du Store, délai de rafraîchissement avec une quinzaine d'applications | `dock-rest` (locale) ; preuve : sonde |
| 8 | Survol et loupe | La loupe grossit les icônes sous le pointeur, la bulle du nom s'affiche | **Partiel.** R2 et R3 sur `f9e2ca3` : la fenêtre passe à `[1630,1995 579x165]`, avec loupe et bulle du nom. Depuis `b19c566`, la fenêtre reste sur ce rectangle et ne laisse passer les clics que hors de la coque (ligne 27). Avec ce modèle, la loupe et la bulle ne sont pas mesurées (le banc 2 s'est arrêté avant) | `dock-hover` (locale) |
| 9 | Le dock ne bouge pas au survol | La coque ne bouge pas d'un pixel avant, pendant et après le survol | **Échec puis correction, vérifiée par les tests seulement.** Le propriétaire a vu tout le dock monter puis redescendre au survol. Cause, établie par la lecture du code : la fenêtre grandissait de 80 px vers le haut, et WebView2 montrait sa dernière image au nouveau coin haut-gauche avant de repeindre. Corrigé par `b19c566` (Sol) : la fenêtre reste sur `hover_rect` et ne laisse passer les clics qu'hors de la coque. Repris par `e5decf5`, `ff5b545` et `1efb334`. Tests : `pointer::the_window_lets_clicks_through_only_off_a_reported_shell`, `pointer::the_watch_checks_only_a_shown_dock_under_a_moved_cursor`, et la vue « hovering the shell magnifies, leaving puts it back, and neither tells Rust ». **Non mesuré** : les captures avant, pendant et après le survol | — |
| 10 | Clic : lancer une application épinglée fermée | L'application démarre | **Non mesuré** : pas joué au banc de recette. Seule la sonde a observé `WindowsChanged` après un lancement (ligne 7) | — |
| 11 | Clic : activer une application ouverte derrière | Elle passe devant | R4 : le premier clic amène l'Explorateur de test devant | sans capture ; preuve : `bt fg`, `bt wins explorer` |
| 12 | Clic : réduire l'application au premier plan | Elle se réduit | R4 : le second clic réduit l'Explorateur de test | sans capture ; preuve : `bt wins explorer` |
| 13 | Clic : rendre une application réduite | L'application revient au premier plan | **Échec puis correction, vérifiée par les tests seulement.** Le propriétaire a constaté que le clic réduisait l'application, mais ne la rendait pas. Le banc de recette n'avait joué que « derrière → devant » et « devant → réduite ». Cause : `decide` choisissait « réduire » quand la fenêtre au premier plan était déjà réduite. Corrigé par `981e594`. Tests : `click_decision`, `a_minimized_window_still_in_front_is_restored_not_minimized_again`, `is_minimized_follows_the_window_and_a_stale_one_is_not` (berth-shell). **Non mesuré** au banc, ni le correctif ni sa cause (`GetForegroundWindow` toujours sur la fenêtre réduite) | — |
| 14 | Menu du clic droit | Au-dessus du dock : en-tête, fenêtres, « Nouvelle fenêtre », ligne du séparateur, « Désépingler du dock » ou « Garder dans le dock », « Fermer » | R5 : menu au-dessus du dock (bas de la carte à 2075), avec toutes ces lignes | `dock-menu`, `dock-menu2` (locales) |
| 15 | Bulle du nom pendant que le menu est ouvert | La bulle disparaît sous un menu ouvert | **Échec puis correction, vérifiée par les tests seulement.** R5 : la bulle du nom restait visible sous le menu. Corrigé par `0426258` (Rio) : Rust envoie `dock-menu` à l'ouverture et à la fermeture du menu. Test : `DockWindow.test.tsx`, avec le vrai écouteur. **Non mesuré** au banc (banc 2 arrêté) | — |
| 16 | « Garder dans le dock » | L'application est épinglée et l'épinglage enregistré | R6 : Teams épinglé, écrit dans les réglages | `dock-pinned` (locale) ; preuve : réglages |
| 17 | Glisser pour réordonner | L'ordre suit le glisser et il est enregistré | R7 : Teams glissé avant l'Explorateur, ordre `[Teams, Explorer]` enregistré, fenêtre revenue au repos | sans capture ; preuve : réglages, `bt wins` |
| 18 | Ajouter un séparateur, le retirer | Il s'affiche, il est enregistré, un clic le retire | R8 : séparateur après Teams, enregistré, visible ; un clic dessus le retire | sans capture ; preuve : réglages |
| 19 | « Ajouter un séparateur après » sur le dernier épinglé | La ligne ne propose rien d'impossible | **Échec puis correction, vérifiée par les tests seulement.** R8 : sans effet (`normalize` retire un séparateur final). Corrigé par `135bc78` (Rio) : la ligne est cachée quand aucune application épinglée ne suit. Un séparateur existant se retire toujours, par « Retirer le séparateur après ». Tests : `separator.test.ts`, `DockMenu.test.tsx`. **Non mesuré** au banc (banc 2 arrêté) | — |
| 20 | Clavier : Alt+← et Alt+→ dans WebView2, Échap pendant un glisser | Le focus suit l'icône déplacée ; Échap annule le glisser | **Non mesuré** : pas joué au banc de recette. Savoir si le clavier atteint un dock `WS_EX_NOACTIVATE` reste ouvert | — |
| 21 | Garde | Le processus tué seul, la garde rend la barre native et libère les réserves | R9 : `taskkill` de l'application seule, puis `guard: parent exited, restored 3 action(s)`. Barre native revenue, réserves libérées. Sur `9d17b0b`, `berth-win stop` tuait aussi la garde : ce passage-là n'avait pas mesuré la garde | sans capture ; preuve : journal, `bt mon`, `bt taskbars` |
| 22 | Plein écran sur le principal | Le dock se masque, puis revient sur sa bande | `9d17b0b` : F11, dock masqué avec la barre du haut ; à la sortie, dock visible à y = 2075. `f88676d` (banc 2, C3) : fenêtre en `[0,0 3840x2160]`, barre et plaque du dock masquées, puis revenues | sans capture ; preuve : `bt wins` |
| 23 | Plaque de verre sous « Translucide » | La plaque est en acrylique : le fond transparaît, flouté | **Échec puis correction, rejouée au repos seulement.** Au banc de recette, aucune fenêtre de plaque n'était listée. C'était un défaut du banc : `bt` saute les fenêtres sans titre, et la plaque n'en avait pas. Au premier banc intégré (`2bb4ea2`), la plaque était plate, de luminance 47 partout. Corrigé par `9b95e7a` : la plaque a les styles d'une tuile (`WS_CAPTION`, fond flou sur une région vide, plus de `WS_EX_TOOLWINDOW`) et le titre « Berth plate ». Rejoué au banc 2 sur `f88676d`, au repos, sur le fond du bureau : fenêtre `[1630,1995 579x165]`, plaque `[1674,2075 492x73]`, alignées et rendues correctement. Tests : `a_plate_is_captioned_like_a_tile_and_all_client`, `a_plate_is_titled_for_the_bench` | `docs/recette/captures/integration-2/int2-base-dock.png` |
| 24 | Verre liquide | Teinte 80 % en clair, `#12100c` à 90 % en sombre, reflet à 135°, liseré clair en haut, bord blanc 26 % | **Échec puis correction, vérifiée par les tests et les rendus seulement.** Le propriétaire a vu les deux verres en défaut sur le dock. Corrigé par `9b95e7a` (même plaque, jetons de la coque d'après la spec). Tests : ceux de la ligne 23, plus `shellShape` (vitest). Six rendus (trois surfaces × deux thèmes) regardés, avec un flou CSS à la place de l'acrylique. **Non mesuré** au banc : la surface est restée translucide pendant le banc 2 | — |
| 25 | Verre sur une page Edge claire, puis sombre | La luminance de la plaque suit la page. Ink 2 ≥ 4,5:1 et point ≥ 3:1 en liquide | **Non mesuré** : banc arrêté par l'incident C7 du banc intégré 2 | — |
| 26 | Dock cliquable sous la surface opaque (`e5decf5`) | Sous opaque, la valeur par défaut, le dock prend clics, clic droit, loupe et glisser | **Non mesuré** : corrigé après le banc 2, en attente du banc après installation. Défaut critique trouvé à la relecture de `b19c566`, pas au banc : la vue n'envoyait le rectangle de la coque que sous verre, donc sous opaque la fenêtre laissait passer tous les clics. Corrigé par `e5decf5` : le rectangle est envoyé sous toutes les surfaces, et la fenêtre reste cliquable tant qu'aucun rectangle n'est arrivé. Tests : `pointer::the_window_lets_clicks_through_only_off_a_reported_shell`, et deux tests de vue, « under opaque the shell reports its rectangle too » et « after the acrylic goes off, the shell keeps reporting its changes » | — |
| 27 | Clics hors de la coque (click-through) | Au-dessus, à gauche et à droite de la coque, dans la fenêtre du dock, un clic atteint ce qui est dessous. La marge reste transparente | **Non mesuré** : corrigé après le banc 2, en attente du banc après installation. Le premier passage à click-through ajoute `WS_EX_LAYERED` et `SetLayeredWindowAttributes(255, LWA_ALPHA)` à une fenêtre que tao rend transparente sans couche. **Risque : une marge noire ou opaque au-dessus de la coque.** `ff5b545` relit le style réel à chaque appel. Tests : `click_through_adds_both_flags_and_clearing_keeps_layered` (berth-shell, compilé mais pas exécuté depuis sa dernière modification), `pointer::the_watch_checks_only_a_shown_dock_under_a_moved_cursor` | — |
| 28 | Redémarrage d'Explorer : réserves et barres | Réserves refaites, zones de travail justes | `f88676d`, trois redémarrages (banc 2, A2 et A3) : `[0,40 3840x2035]` et `[-2160,48 2160x3792]`, barres natives masquées. Rafale d'environ 75 lignes `dock: reserve … granted` dans la seconde, qui s'arrête ensuite. Ce n'est pas une boucle (analyse du journal) : chaque ligne accorde exactement ce qui est demandé, et la rafale suit la lutte avec la barre native qui se réaffiche | sans capture ; preuve : journal, `bt mon` |
| 29 | Redémarrage d'Explorer : tuiles | Les tuiles gardent leur place | **Échec puis correction, vérifiée par les tests seulement.** Au premier banc intégré, puis au banc 2 (A4) avec `08a1ceb` : tuiles de y = 1555 à y = 1595. Le diagnostic a montré que 1595 est la bonne place, et 1555 la fausse, à chaque démarrage. La grille part du haut de la zone de travail : la ligne 6 tombe à 1555 sans la bande de la barre, à 1595 avec. Au démarrage, la zone de travail était lue avant les réserves. Corrigé par `7bb73d3` (les tuiles attendent que toutes les bandes soient réservées, au démarrage comme au redémarrage) et `5543ae3` (au démarrage, la dernière lecture est posée si les bandes ne se libèrent pas). Tests : `the_bench_tiles_sit_at_1555_without_the_bar_strip_and_1595_with_it`, `the_strips_are_clear_only_once_every_work_area_leaves_them_out`, `a_start_holds_the_tiles_until_the_strips_are_reserved`, `a_start_that_gives_up_places_the_latest_reading`. **Non mesuré** : le redémarrage d'Explorer avec ces commits | `docs/recette/captures/integration-2/int2-tiles-after-A.png` (avant) |
| 30 | Redémarrage d'Explorer : plaque de verre | La plaque reste sous la coque, à y = 2075 | **Échec puis correction, vérifiée par un test Win32 seulement.** Banc 2 (A5) : plaque en `[1674,2002 492x73]`, 73 px au-dessus de la coque immobile, et un rectangle d'acrylique vide au-dessus du dock. Corrigé par `85dace2` : la plaque garde l'origine que Berth lui a donnée, comme une barre. `84f0662` ajoute `try_with` et rend `Plate` `!Send`. Test `plate::tests::a_plate_keeps_the_origin_it_was_placed_on`, exécuté sur la machine Windows : rouge sur l'ancien `plate.rs` (`(1674, 2002, 492, 73)` au lieu de `(1674, 2075, 492, 73)`), vert ensuite (4/4). Le test prouve que l'origine résiste à un déplacement fait depuis le processus. Il ne prouve pas que le vrai déplacement, au redémarrage, passe par `WM_WINDOWPOSCHANGING`. **Non mesuré** : le redémarrage d'Explorer avec ces commits | `docs/recette/captures/integration-2/int2-dock-after-A.png` (avant) |
| 31 | Quitter puis relancer vite | Un seul Berth et sa garde, réserves justes, dock sur sa bande | **Partiel.** Banc 2 (B1, `f88676d`) : relance 0,2, 0,4, 0,6 et 1,0 s après « Quitter Berth ». 19 essais conformes : une application, une garde, deux barres, zones de travail justes (bande du dock comprise), aucune barre native visible. Un essai perdu (« Quitter Berth » non trouvé à temps). Le rectangle du dock, la plaque et les tuiles n'ont pas été relus après la relance | sans capture ; preuve : journal (banc 2) |
| 32 | Changement d'échelle 125 ↔ 150 % | Le dock change d'écran d'échelle et se replace (deux déplacements, `3210ac9`) | **Non mesuré** : changement d'échelle sans permission du propriétaire | — |
| 33 | Taille du dock ou de la barre changée à chaud (Réglages › Dock) | Dock et réserve suivent, les tuiles se replacent | **Non mesuré** : pas joué. Défaut connu (voir plus bas) : ce changement ne réarme pas le rattrapage des tuiles | — |

## Décisions du propriétaire, telles qu'appliquées

1. **Point ouvert 5 : 1A, 2A, 3A, 4A** (carte blanche donnée le 2026-12-06 à 23:29, relayée par Nova).
   - Les icônes du dock se réordonnent par glisser, et une application ouverte glissée dans la partie épinglée y est épinglée (ligne 17).
   - Pas de réordonnancement dans la zone de notification au lot 3.
   - Le menu du clic droit est celui de la ligne 14. « Retirer le séparateur après » reprend le libellé de la maquette.
   - Un seul dock, sur l'écran principal.
2. **Le dock suit les Surfaces, avec une plaque de verre** (décision directe, 2026-12-07). Sous verre, une seconde fenêtre native de la taille de la coque porte l'acrylique de DWM, et la coque a un rayon de 8 px. Sous opaque, rien ne change. La règle du plan, « le dock reste opaque au lot 3 », est abandonnée. Voir l'ADR 0007.
3. **Valeurs du verre** (relayées par Nova), telles que codées par `9b95e7a` :
   - translucide : acrylique sous une carte à 70 % ;
   - liquide : teinte 80 % en clair, `#12100c` à 90 % en sombre, reflet à 135° (moitié moins en sombre), liseré clair en haut, bord blanc 26 % ;
   - ink 2 ≥ 4,5:1.
4. **Saut au survol** : la question posée au propriétaire est devenue sans objet. `b19c566` a appliqué l'option 1 (fenêtre fixe sur `hover_rect`, click-through hors de la coque) avant sa réponse.
5. **Sans application épinglée**, une application ouverte déposée dans le dock est épinglée au rang 0. On l'annule par « Désépingler du dock ».

## Constats

- Les tuiles s'affichent désormais 40 px plus bas qu'à tous les démarrages précédents : ligne 6 à 1595 au lieu de 1555, ligne 0 à 59 au lieu de 19. C'est la place juste sous la barre du haut (ligne 29). Les cases enregistrées ne changent pas.
- Le dock n'est plus redimensionné au survol. Sa fenêtre reste sur `[1630,1995 579x165]`, et les 80 px au-dessus de la coque laissent passer les clics (lignes 8, 9 et 27).
- Le banc de recette n'a pas vu la plaque de verre, parce que `bt` saute les fenêtres sans titre. La plaque s'appelle désormais « Berth plate », et `berth.log` note son ouverture.
- Au redémarrage d'Explorer, la rafale d'environ 75 lignes de réserve ne cache pas une boucle (ligne 28). On pourrait la calmer en ne renvoyant pas `ABM_SETPOS` quand la réserve accordée resterait la même. Ce n'est pas fait.
- Que reste-t-il à vérifier sur la machine ? `tools/check.sh` en entier, dont les tests de `berth-shell` hors `plate::tests`. Les derniers passages sous Windows sont fmt, clippy, `cargo test -p berth-core -p berth` (161 + 131 + 1) et `cargo test -p berth-shell plate::tests` (4).

## Défauts connus restants

- **Rattrapage des tuiles** : un changement de taille de la barre ou du dock (`set_bar_pct`, `set_dock_pct`) et le branchement d'un écran changent une réserve sans réarmer le rattrapage. Si aucun `DisplaysChanged` ne suit, les tuiles restent sur l'ancienne zone de travail. Exemple : barre à 150 %, tuiles 20 px sous la barre. La comparaison `≥` ne voit pas une barre qui rétrécit.
- **Saut des tuiles au démarrage** : quand la première lecture de la zone de travail n'est pas encore libre, les tuiles s'affichent dessus, puis bougent jusqu'à 500 ms plus tard.
- **Délai de 500 ms du rattrapage, choisi sans mesure.** Un `DisplaysChanged` tardif qui couvre encore une bande replacerait les tuiles dessus.
- **Zone de clic = la coque** :
  - le haut d'une icône grossie et la bulle du nom, qui dépassent la coque, laissent passer les clics ;
  - la loupe ne suit plus le pointeur au-delà du bord haut de la coque ;
  - un clic dans les 16 ms environ qui suivent l'entrée dans la coque passe à travers.
- **Veille du pointeur** : un fil se réveille toutes les 16 ms pour lire la position du pointeur. Il ne poste au fil principal que si le dock est affiché et que le pointeur a bougé, même loin du dock.
- **Marque corail** sur une application réduite restée au premier plan.
- **Menu du dock** :
  - en thème clair, l'ombre utilise une couleur sombre ;
  - un menu vidé reste visible si sa cible disparaît ;
  - la ligne du fond paraît survolée ;
  - une rognure d'une image est possible à la réouverture.
- **Bulle du nom** : elle n'apparaît qu'au survol (au clavier, seul `aria-label` nomme l'icône). Son recadrage n'est pas recalculé quand les icônes voisines décalent l'icône survolée.
- **Séparateur** : sa zone de clic fait 9 × 30 px, sous la cible de WCAG 2.5.8.
- **Fenêtres listées** :
  - une fenêtre qui perd son titre ou son style reste listée jusqu'au changement suivant ;
  - les applications web installées sont regroupées sous leur navigateur ;
  - une fenêtre possédée avec `WS_EX_APPWINDOW` est comptée mais pas listée ;
  - quand une boîte de dialogue possédée est devant, le clic active au lieu de réduire.
- **Lancement** : un refus de lancement n'est noté que dans le journal. Si le fil de travail des applications ouvertes paniquait, il s'arrêterait sans trace et le dock ne serait plus mis à jour.
- **Verre** :
  - la plaque peut être transparente pendant une image au premier affichage ;
  - en translucide clair, le contraste des points est faible ;
  - la plaque n'a plus `WS_EX_TOOLWINDOW` : une entrée « Berth plate » dans Alt+Tab est possible, non vérifiée.

## Non vérifié

Correctifs jamais passés au banc, vérifiés par les tests seulement :
- `e5decf5`, dock cliquable sous opaque (ligne 26) ;
- le click-through et le risque de marge noire sous `WS_EX_LAYERED` (ligne 27) ;
- `7bb73d3`, `85dace2`, `5543ae3` et `84f0662`, le redémarrage d'Explorer pour les tuiles et la plaque (lignes 29 et 30) ;
- le verre sur des pages Edge claire et sombre (ligne 25), et le verre liquide (ligne 24) ;
- `981e594`, rendre une application réduite (ligne 13) ; `0426258`, la bulle sous le menu (ligne 15) ; `135bc78`, la ligne du séparateur (ligne 19) ; `b19c566`, le saut au survol (ligne 9).

Vérifications de banc qui restent à faire, telles que les rapports les donnent :
- **Verre** (`fix-wave-a-report.md`, « Glass fix »). Page claire puis sombre, translucide puis liquide, dans les deux thèmes :
  1. `dock plate: "Berth plate" open, acrylic accepted` dans le journal ;
  2. « Berth plate » listée par `bt wins`, sur le rectangle de la coque, juste sous le dock ;
  3. luminance qui suit la page, floue, comparée à une tuile ;
  4. coins de 8 px sans anneau extérieur ;
  5. contrastes du liquide ;
  6. pas d'entrée dans Alt+Tab ;
  7. passage à chaud entre les trois surfaces ;
  8. Win+D.
- **Application réduite** (« Restore fix ») :
  1. un clic réduit l'Explorateur de test, et `bt fg` dit si le premier plan reste sur lui ;
  2. un second clic le rend ;
  3. un troisième clic le réduit encore ;
  4. avec une autre fenêtre devant, un clic le ramène devant.
- **Click-through** (`fix-wave-b-fix-report.md`, à 125 % et 150 %, sous opaque et sous verre) :
  1. marge transparente après le premier passage ;
  2. clics gauche et droit au-dessus de la coque qui atteignent ce qui est dessous ;
  3. clic, clic droit, loupe et bulle sur la coque dès le démarrage sous opaque ;
  4. glisser qui sort de la coque par le haut ;
  5. premier clic juste après l'entrée ;
  6. haut d'une icône grossie et bulle ;
  7. style rétabli après une réécriture par tao ;
  8. processeur au repos, dock masqué ou pointeur immobile.
- **Redémarrage d'Explorer** (`explorer-restart-fix-report.md`) :
  1. au démarrage, tuiles à y = 1595 (x 1258, 1746, 2234) et ligne 0 à y = 59 ;
  2. après trois redémarrages, tuiles toujours à 1595, plaque à `[1674,2075 492x73]`, fenêtre du dock à `[1630,1995 579x165]`, pas d'acrylique vide ;
  3. `plate::tests` (déjà vert sur la machine) ;
  4. la plaque suit la coque : survol, taille et espacement, ouverture et fermeture d'une application, plein écran, passage entre translucide et opaque ;
  5. au choix, noter `DisplaysChanged` au démarrage, pour savoir si Explorer annonce `SPI_SETWORKAREA` après une réserve.
- **Survol** : captures avant, pendant et après le survol. La coque ne bouge pas d'un pixel.
- **Restes du journal** :
  - lancer une application épinglée ;
  - icônes et titres des applications du Store ;
  - délai de rafraîchissement avec une quinzaine d'applications ;
  - Alt+← et Alt+→, Échap pendant un glisser, capture du pointeur hors du dock ;
  - second déplacement entre écrans à 125 % et 150 % ;
  - dock, plaque et tuiles relus après une relance rapide ;
  - la barre du haut après un aller-retour en plein écran (lot 2).

Non joué pendant ce lot :
- **Échelle de Windows à chaud** (ligne 32) : sans permission du propriétaire.
- **Écran débranché puis rebranché**.
- **Travail avec la barre native visible** (ligne 1).
- **Alt+Tab** pour la plaque.

## État laissé

- Après le banc de recette du contrôleur, les réglages de debug ont été remis et le Berth intégré installé relancé. État de référence contrôlé : `[0,40 3840x2035]` et `[-2160,48 2160x3792]`, masquage automatique activé. L'Explorateur de test est fermé. La fenêtre Réglages du propriétaire n'a pas été touchée.
- Après le banc 2, le Berth intégré installé (`f88676d`) est en marche, dans le même état de référence, en surface translucide. Les fenêtres de test sont fermées. L'incident C7 a fermé une fenêtre du propriétaire, et `integration-lots-2-5-run2.md` dit comment la rouvrir.
- Aucun build contenant les commits qui suivent `b19c566` n'est installé.
