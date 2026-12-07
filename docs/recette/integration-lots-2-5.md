# Recette intégrée des lots 2 à 5

Date : 2026-12-07, de 09:37 à 09:58, sur la machine du propriétaire.

Build : la release installée de la branche `integration/lots-2-5` (`C:\Users\Desan\AppData\Local\Berth\berth.exe`, installeur `Berth_0.1.0_x64-setup-integration.exe`, voir `.superpowers/integration-report.md`). Aucun build de debug.

Machine :
- Écran principal `DISPLAY2` : 3840 × 2160 à 125 %. Écran portrait `DISPLAY1` : 2160 × 3840 à 150 %, à x = −2160. Aucune échelle changée.
- État de référence avec Berth en marche : travail `[0,40 3840x2035]` et `[-2160,48 2160x3792]`, masquage automatique activé, barres natives masquées.

Banc : `bt` (`mon`, `taskbars`, `wins`, `fg`, `shot`, `click`, `rclick`, `drag`, `key`) et un script d'appoint dans `%TEMP%\berth-int-bench\tool` (saisie Unicode par `SendInput`, presse-papiers, mesure du bord de la carte, premier plan par `AttachThreadInput` sur les fenêtres du banc, liste des fenêtres éligibles à Alt+Tab). Fenêtres du banc : un Explorateur sur `%TEMP%\berth-int-bench`, un Edge à profil temporaire sur une page locale ; fermées à la fin, profil effacé.

Réglages : sauvés dans `%TEMP%\berth-int-bench\settings.json.orig` (version 2). Le premier changement les a réécrits en version 4, comme prévu. Surface (translucide), raccourci Alt+Espace (actif) et tuiles remis à leur valeur ; le fichier ne diffère de la sauvegarde que par la version et les champs du dock et de la recherche, à leurs valeurs par défaut.

Les scénarios de la recherche joués pour Lu sont détaillés dans `.superpowers/bench-lot-5-for-Lu.md` ; ils sont repris ici (lignes A).

## Résultats

38 lignes mesurées : **34 réussies, 4 échecs** ; **4 points non mesurés**, listés sous « Non vérifié ».

Captures : `captures/integration/`, découpées aux surfaces de Berth.

| # | Scénario | Attendu | Observé | Capture |
|---|---|---|---|---|
| A1 | Alt+Espace, pointeur sur le principal | Panneau centré, carte au tiers haut | Fenêtre `[1490,458 860x484]`, centrée ; carte à y = 488 | `int-a1-main-empty-card.png` |
| A2 | Tremblement de la carte sur le principal (125 %) | La carte ne bouge pas quand le nombre de lignes change | 1 800 captures en 8,1 s pendant cinq frappes (0 à 10 lignes) : bords haut et gauche au même pixel dans toutes | — (mesure `burst`) |
| A3 | Alt+Espace, pointeur sur le portrait | Panneau sur le portrait, à 150 % | `[-1596,846 1032x579]` (860 × 1,2), centré sur x = −1080 | `int-a2-portrait-empty-card.png` |
| A4 | Tremblement sur le portrait (150 %) | Comme A2 | 1 800 captures en 8,1 s : aucun écart | `int-a2-portrait-programmes-card.png` |
| A5 | « chr » | Chrome en meilleur résultat | « Google Chrome » en Meilleur résultat | `int-a1-main-chr-card.png` |
| A6 | « programmes » | « Applications installées » avant « Applications au démarrage » | Dans cet ordre, sur les deux écrans | `int-a35-programmes-card.png` |
| A7 | Clic sur l'Explorateur de test, panneau ouvert ; Échap | Panneau fermé, l'Explorateur garde le premier plan ; Échap rend le premier plan | Conforme les deux fois (`bt fg`) | — |
| A8 | « wifi » | Wi-Fi en tête | « Wi-Fi » (Réglages) en Meilleur résultat | `int-a8-from-menu-card.png` |
| A9 | « 12*7 », Entrée | Presse-papiers = « 84 », premier plan rendu | `Get-Clipboard` = `84` ; premier plan rendu à la fenêtre d'avant. Presse-papiers du propriétaire sauvé puis remis, vérifié | `int-a6-calc-card.png` |
| A10 | « 1234567891*11 » | « = 13580246801 » | « = 13580246801 » | `int-a6b-bigmul-card.png` |
| A11 | « 2024-12-07 » | Pas de ligne de calcul | Seule la ligne Web | `int-a6b-date-card.png` |
| A12 | Fichier de l'index, puis Ctrl+Entrée | Fichiers en moins de 2 s ; dossier ouvert, fichier sélectionné | Fichiers présents à 1,5 s ; Ctrl+Entrée ouvre `electron-to-chromium`, fichier sélectionné. **Remarque** : la sélection restait sur la ligne Web (voir Constats) | `int-a7-files-card.png` |
| A13 | « Rechercher » du menu Berth | Panneau devant, clavier dedans | Panneau au premier plan, la frappe s'y inscrit. Échap : premier plan à la barre du principal (voir Constats) | `int-a8-menu-crop.png`, `int-a8-from-menu-card.png` |
| A14 | Réglages › Général, interrupteur Alt+Espace | Coupé : rien ; remis : marche | Coupé (`searchHotkey: false`) : Alt+Espace ouvre le menu système de la fenêtre active, pas le panneau. Remis : le panneau s'ouvre. Laissé actif | `int-a9-off.png`, `int-a9-on.png`, `int-a9-on-altspace-card.png` |
| B1 | Dock et deux barres | Présents | Barres `[0,0 3840x40]` et `[-2160,0 2160x48]`, dock `[1658,2075 524x85]` sur le principal | `int-b1-dock.png`, `int-bar-main-right.png`, `int-b1-bar-portrait-right.png` |
| B2 | Centre de contrôle depuis le groupe d'état du principal | S'ouvre sous le groupe | Ouvert (Réseau, Bluetooth, Mode sombre, Ne pas déranger, Son, Luminosité) ; Échap le ferme | `int-b2-cc-main-crop.png` |
| B3 | Centre de contrôle depuis le groupe d'état du portrait | S'ouvre sur le portrait, luminosité de cet écran | Ouvert sur le portrait, luminosité à mi-course (100 % sur le principal) ; Échap le ferme | `int-b2-cc-portrait-crop.png` |
| B4 | Panneau de recherche au-dessus du dock | Le panneau passe devant le dock | **Par la structure** : panneau z20, dock z23 (le panneau est plus haut dans l'ordre). Les deux ne se recouvrent pas à l'écran | — (`bt wins`) |
| B5 | Win+D | Barres, dock et tuiles restent | Barres et dock en place, tuiles devant le bureau, barres natives masquées ; second Win+D : fenêtres revenues | `int-b4-wind-main-crop.png`, `int-b4-wind-main-bar.png`, `int-b4-wind-portrait-crop.png` |
| B6 | Edge en F11 sur le principal | Barre du principal et dock masqués, puis revenus | `bar-1` et dock `vis=False`, barre du portrait en place ; sortie de F11 : tout revient, zones de travail inchangées | `int-b5-f11-main-crop.png` |
| B7 | Edge en F11 sur le portrait | Barre du portrait masquée, puis revenue | `bar-2` masquée ; barre du principal et dock (qui vit sur le principal) en place ; retour à la sortie | `int-b5-f11-portrait-crop.png` |
| B8 | Alt+Tab | Aucune barre, dock, tuile ni panneau de Berth | Seule « Réglages de Berth » (fenêtre ordinaire, ouverte à ce moment) figure. Toutes les autres fenêtres de Berth : propriétaire ou `WS_EX_TOOLWINDOW`, non éligibles | sans capture (la liste montrait les fenêtres du propriétaire) ; preuve : capture locale non versée, script `tabwins` |
| B9 | Les trois surfaces, par Réglages › Apparence | Barre, tuiles et dock suivent, à chaud | Opaque : tout plat (44,41,36). Translucide : tuiles teintées par le fond (55,56,46 à 70,60,47). Verre liquide : dégradé et liseré. Remis à translucide | `int-b7-*-bar.png`, `int-b7-*-tiles.png`, `int-b7-*-dock.png` |
| B10 | Plaque du dock sous translucide | La plaque est en verre (le fond transparaît) | **Échec, confirmé (lot 3, signalé par Bix).** Plaque uniforme, luminance 47 sur toute sa largeur, alors que le fond derrière est varié et que les tuiles, au même moment, laissent passer la teinte du fond | `int-b7-translucent-dock.png`, à comparer à `int-b7-opaque-dock.png` |
| C1 | Redémarrage d'Explorer : barre native | Reste masquée | Masquage automatique `True`, les barres natives recréées `vis=False` | — (`bt taskbars`) |
| C2 | Barres et dock reviennent en place | Mêmes rectangles, mêmes réserves | Barres à y = 0, dock `reserve (0, 2075, 3840, 85) granted` ; travail `[0,40 3840x2035]` et `[-2160,48 2160x3792]` | — (`bt wins`, `bt mon`) |
| C3 | La zone de notification se remplit | Mêmes icônes qu'avant | **Échec (lot 2).** Avant : 12 masquées et 5 épinglées. 15 s, 50 s et 2 min après : 3 masquées et 1 épinglée. Aucune ligne `tray:` au journal après le redémarrage. Une relance de Berth retrouve 12 et 5 | `int-c-tray.png`, `int-c-tray-2min.png`, `int-c-tray-portrait.png`, `int-d-relaunch-tray.png` |
| C4 | Pas de boucle `ExplorerRestarted` | Une reprise, puis le calme | Une seule `hid 2 bar(s) after an Explorer restart`. Rafale de 134 lignes (`set_rect`, `reserve`, `hid`) en 6 s, puis plus rien pendant plus de 2 min | — (journal) |
| C5 | Tuiles après le redémarrage | Mêmes positions | **Échec (lot 3).** Les trois tuiles passent de y = 1555 à y = 1595, la position d'une zone de travail sans le dock ; elles y restent alors que le dock a repris sa réserve. Une relance de Berth les remet à 1555 | — (`bt wins` : `[1258,1595 466x234]` …) |
| D1 | `taskkill /F` de Berth | La garde rend la barre native, le journal le dit | `guard: parent exited, restored 3 action(s)` ; barres natives visibles, travail `[0,0 3840x2100]` et `[-2160,0 2160x3768]` | — (journal, `bt mon`) |
| D2 | Relance | État de référence | Barres, dock, réserves, garde ; 12 + 5 icônes | `int-d-relaunch-tray.png` |
| D3 | « Quitter Berth » puis relance à 0,89 s | Pas de bande vide, barre non décalée | `quit: clean exit`, nouvelle garde ; barres à y = 0, réserves correctes. À 1 s, la barre n'est pas encore là ; ensuite elle est à sa place | `int-d-quick-bar-1s.png`, `int-d-quick-bar-after.png`, `int-d-quick-bar-portrait-after.png` |
| D4 | « Quitter Berth » puis relance à 0,38 et 0,40 s | Berth repart | **Échec (lot 2, relance rapide).** Les deux fois, la nouvelle instance est absorbée par l'ancienne qui se termine : aucun `berth.exe` ensuite, barre native rendue. Le journal s'arrête à `guard: parent exited cleanly` | — (journal, `Win32_Process`) |
| D5 | `berth.exe --restore` pendant que Berth tourne | Rien | Code 0 ; `restore: a running Berth owns the marker; quit it first, nothing done` ; état inchangé | — (journal) |
| D6 | Démarrage automatique | Valeur Run `Berth` = l'exe installé | `"C:\Users\Desan\AppData\Local\Berth\berth.exe"` (lue seulement) | — (registre) |
| E1 | Réglages depuis le menu de la tuile météo | Réglages au premier plan | « Réglages… » du menu de la tuile : `fg` = « Réglages de Berth » | `int-e-tilemenu.png`, `int-e1-reglages-from-tile.png` |
| E2 | Échap sur le menu d'une tuile | Le menu se ferme | Menu caché après Échap | — (`bt wins`) |
| E3 | Glisser une tuile couverte en partie par l'Explorateur de test | La tuile suit, passe devant, s'accroche | Tuile musique glissée par sa partie visible : dessinée au-dessus de l'Explorateur pendant le glisser, posée en (5, 6) ; disposition remise ensuite (`drop … Ok(Cell …)`) | `int-e3-before.png`, `int-e3-mid.png`, `int-e3-after.png` |

## Défauts

| Défaut | Lot | Preuve |
|---|---|---|
| La plaque du dock ne s'ouvre pas en verre sous « Translucide » (déjà signalé par Bix ; non corrigé ici) | 3 | B10 : `int-b7-translucent-dock.png` (plaque uniforme) contre `int-b7-translucent-tiles.png` |
| Après un redémarrage d'Explorer, la zone de notification ne se remplit pas (3 + 1 icônes au lieu de 12 + 5, même après 2 min) | 2 | C3 : `int-c-tray.png`, `int-c-tray-2min.png` ; aucune ligne `tray:` au journal après `after an Explorer restart` |
| Après un redémarrage d'Explorer, les tuiles se placent 40 px plus bas (zone de travail sans le dock) et y restent | 3 | C5 : `bt wins` y = 1595 au lieu de 1555 jusqu'à la relance |
| Quitter puis relancer en moins d'une demi-seconde : la relance est perdue, Berth ne tourne plus (la barre native revient, donc Windows n'est pas sans barre) | 2 | D4 : deux essais, journal sans démarrage après `guard: parent exited cleanly` |

## Constats

- Recherche, ligne A12 : quand la première réponse n'a pas de fichiers, la sélection se pose sur la ligne Web ; les fichiers arrivent au-dessus et elle y reste. Entrée lance alors une recherche web au lieu d'ouvrir le fichier. C'est le comportement écrit dans `useSearch.ts` ; à revoir avec Lu.
- Recherche : trois `search: files: berth-files did not answer within 2000 ms` au journal pendant des frappes rapides.
- Recherche : « Ankama Launcher » listé deux fois.
- Échap après le menu Berth (A13) ou le centre de contrôle (B2, B3) : le premier plan reste à la barre, pas à l'application d'avant. Le clic sur la barre lui a donné le premier plan.
- Réglages › Apparence dit encore « S'applique aux widgets et à la barre du haut » ; le dock et le centre de contrôle suivent aussi.
- Explorer redémarré : rafale de 134 lignes en 6 s avant le calme (lot 2 notait « 2 s de `set_rect` »).

## Incidents du banc

- Un clic du scénario A7 (premier essai) est tombé sur la fenêtre « Ledge Desktop » du propriétaire, qui couvrait l'Explorateur de test : clic simple dans une zone de texte, sans effet visible. Le scénario a été rejoué après avoir mis l'Explorateur de test devant.
- Win+D : après un aller-retour réussi (B5), un second aller-retour (ligne E) a été désynchronisé par une bulle d'Edge apparue entre les deux. Les fenêtres du propriétaire réduites par le premier Win+D (Paramètres, Ledge Desktop, Chrome, Teams, Outlook et son rappel) **sont restées réduites** ; le banc n'a pas eu le droit de les rouvrir lui-même. Rien n'a été fermé ; la fenêtre Paramètres est toujours sur Notifications. Le propriétaire les rouvre par le dock ou Alt+Tab.
- Edge, même avec un profil temporaire, s'est connecté au compte Windows et a affiché une bulle de synchronisation. Profil effacé à la fin ; les captures F11 sont découpées sous la bulle.

## Non vérifié

- Entrée sur Chrome dans la recherche : le Chrome ouvert est celui du propriétaire.
- Entrée sur Wi-Fi dans la recherche : elle aurait changé la page de la fenêtre Paramètres du propriétaire.
- Sonde `--hotkey` avant Berth (« déjà utilisé ») : pas de build de debug, par consigne.
- « Choisir une ville » : ce n'est pas une entrée du menu de la tuile, mais un bouton de la tuile météo quand aucune ville n'est choisie ; le propriétaire a Courcelles. E1 a joué « Réglages… » du même menu.
- Panneau de recherche sur le dock à l'écran : vérifié par l'ordre des fenêtres seulement (B4).
- Alt+Tab : la capture montrait les fenêtres du propriétaire, elle n'est pas versée.
- Translucide de la barre : sa couleur est plate à l'endroit mesuré (fond sombre derrière) ; non comparé à un fond clair.
- Alt+Espace en plein écran exclusif, Windows Search arrêté, changement d'échelle à chaud, écran débranché, vrai démarrage de session.

## État laissé

- Berth installé en marche (pid 27860, garde 23004), lancé à la main après D4.
- `bt mon` : `DISPLAY2` travail `[0,40 3840x2035]`, `DISPLAY1` travail `[-2160,48 2160x3792]`. `bt taskbars` : masquage automatique `True`, barres natives masquées.
- Réglages : translucide, Alt+Espace actif, tuiles à leurs cases ; fichier en version 4.
- Presse-papiers du propriétaire remis. Explorateur et Edge du banc fermés, profil Edge effacé. Fenêtres du propriétaire réduites : voir « Incidents du banc ».
