# Recette finale des lots 2 à 5

Date : 2026-12-07, de 13:19 à 13:51, sur la machine du propriétaire, qui ne s'en servait pas.

Build : la release installée de `main` à `abc576a` (`C:\Users\Desan\AppData\Local\Berth\berth.exe`), réglages en version 4. Aucun build de debug, aucune installation.

Machine :
- Écran principal `DISPLAY2` : 3840 × 2160 à 125 %.
- Écran portrait `DISPLAY1` : 2160 × 3840 à 150 %, à x = −2160.
- Thème de Windows sombre.
- Aucune échelle, aucun fond d'écran, aucun thème de Windows changé. Win+D n'a pas été utilisé.

## Sauvegardes et état de départ

Sauvegardes, dans `%TEMP%\berth-final-bench\` :
- `settings.json` (version 4, surface translucide) ;
- `clipboard.txt`, le presse-papiers du propriétaire (texte, 70 caractères).

À la fin, le presse-papiers est remis, et la remise est vérifiée à l'identique. Le fichier de réglages est identique à la sauvegarde (comparaison JSON).

État de départ :
- `bt2 mon` : DISPLAY2 travail `[0,40 3840x2035]`, DISPLAY1 travail `[-2160,48 2160x3792]`.
- `bt2 taskbars` : masquage automatique True, barres natives masquées.
- Tuiles à y = 1595.

## Règles de banc tenues

Fenêtres de test, toutes créées par le banc :
- un Edge à part (`--user-data-dir=%TEMP%\berth-final-bench\edge`, pid 31560), avec trois pages locales : `bench-white` (blanc), `bench-black` (noir) et `bench-click` (blanc, son titre compte les clics reçus). Chaque page est posée sur `[0,40 3840x2120]`, donc sous le dock, sans être en plein écran ;
- mspaint (jusqu'à deux instances) ;
- deux dossiers ouverts par `explorer.exe /separate` sur `%TEMP%\berth-final-bench\f1` et `f2`.

Avant chaque clic, touche ou glissé, `bt2 fg` est contrôlé : le premier plan doit être une de ces fenêtres ou une fenêtre de Berth, sinon l'action est annulée. Le premier plan est donné aux fenêtres de test par `SetForegroundWindow` sous `AttachThreadInput`, sans clic ni touche. Les réductions passent par un message `WM_SYSCOMMAND` envoyé à la fenêtre, jamais par une touche.

Aucune fenêtre du propriétaire n'a reçu de clic ni de touche.

Une seule erreur de banc : un clic visait « Fenêtre » sur la barre, mais il est tombé sur le nom de l'application (« Explorateur de fichiers » est plus large que prévu). Le menu de l'application s'est ouvert sur un dossier de test, puis il a été fermé par Échap, sans choix.

Berth a été relancé deux fois, `taskkill /F` puis `--restore` (code 0) à chaque fois :
- 13:23 : avec `BERTH_THEME_TRIAL=light`, pour la ligne P5 ;
- 13:25 : normalement (pid 40736, garde 13088).

Captures : `docs/recette/captures/final/` (préfixe `fin-`). Elles ne montrent que les pages de test, le fond d'écran et Berth. Ne sont pas versées, parce qu'elles montrent des fenêtres du propriétaire :
- le sélecteur Alt+Tab (B4) ;
- l'Explorateur ouvert sur « Accueil » (S14b) ;
- les captures du portrait avant leur recadrage.

Méthode pour le verre du dock :
- Alignement : je relève le rectangle de la fenêtre `BerthPlate` (`bt2 wins berth`), puis je lis les pixels juste dedans et juste dehors de ses bords, sur la capture. La plaque est sur la coque quand le bord dessiné de la coque tombe sur le premier et sur le dernier pixel de la plaque.
- Contraste : rapport WCAG entre le 98ᵉ centile de luminance (le texte) et la médiane (le fond), dans la zone du texte.

## 1. Priorité : le verre du dock

**Verdict : le verre du dock marche, en Translucide et en Verre liquide, dans le thème sombre.**
- La plaque est sur la coque au pixel près, au repos et pendant la loupe, sur page blanche et sur page noire, et après trois redémarrages d'Explorer.
- Le fond passe à travers : en Translucide, le même pixel de la plaque vaut `75,73,69` sur blanc et `47,45,41` sur noir ; en Verre liquide, `52,50,47` et `43,41,38`.
- **Le thème clair n'est pas vérifiable.** Réglages › Apparence n'a pas de choix de thème : seule la matière est réglable. Berth suit le thème de Windows, qu'il est interdit de changer.
- Le forçage `BERTH_THEME_TRIAL=light` rend la barre claire, mais le dock reste sombre (ligne P5). Son URL ne porte pas le thème : `dock/window.rs`, `index.html?view=dock`.

| # | Scénario | Attendu | Observé | Capture |
|---|---|---|---|---|
| P1 | Translucide, sombre, page blanche : repos puis loupe sur la dernière icône | Plaque sur la coque, contraste de la bulle ≥ 4,5 | Plaque `[1702,2075 437x73]` au repos et `[1671,2075 500x73]` pendant la loupe. Bords de la coque sur le premier et le dernier pixel de la plaque dans les deux cas. Bulle « Microsoft Edge » : 12,5:1 | `fin-P-transl-dark-white-rest`, `-hover` |
| P2 | Translucide, sombre, page noire | Pareil | Même alignement. Intérieur de la plaque `47,45,41` (contre `75,73,69` sur blanc). Bulle : 12,5:1 (la bulle est opaque, identique sur les deux fonds) | `fin-P-transl-dark-black-rest`, `-hover` |
| P3 | Verre liquide, sombre, page noire | Pareil | Même alignement, liseré clair du verre en haut de la coque. Intérieur `43,41,38`. Bulle : 15,0:1 | `fin-P-liquid-dark-black-rest`, `-hover`, `fin-reglages-liquid` |
| P4 | Verre liquide, sombre, page blanche | Pareil | Même alignement. Intérieur `52,50,47`. Bulle : 15,0:1 | `fin-P-liquid-dark-white-rest`, `-hover` |
| P5 | Thème clair (Berth relancé avec `BERTH_THEME_TRIAL=light`), Verre liquide puis Translucide, pages blanche et noire | Dock clair | **Le dock reste sombre** : coque, teinte et bulle sombres, alors que la barre passe en clair. Alignement juste dans les quatre cas. Intérieur : liquide `59,57,54` sur blanc et `51,49,46` sur noir ; translucide `100,98,94` et `72,70,66`. Bulles : 15,0 et 12,4:1 | `fin-P-light-bar`, `fin-P-liquid-light-*`, `fin-P-transl-light-*` |
| P6 | Plaque après redémarrage d'Explorer | Sur la coque, pas d'acrylique vide au-dessus | Voir L2 : plaque inchangée et aucun rectangle vide, aux trois redémarrages | `fin-A3-120s` |

## 2. Lot 3 : le dock

| # | Scénario | Attendu | Observé | Capture |
|---|---|---|---|---|
| L1 | Au démarrage (relances de 13:23 et 13:25) | Tuiles à y = 1595 (x 1258, 1746, 2234) | Conforme aux deux relances | `bt2 wins` |
| L2 | Trois redémarrages d'Explorer (13:26, 13:29, 13:31 ; processus du shell tué, puis `explorer.exe`) : à 5 s, 15 s et 2 min | Tuiles à 1595. Plaque `[1674,2075 492x73]` et fenêtre `[1630,1995 579x165]`. Pas d'acrylique vide | À chaque relevé : tuiles à 1595, plaque et fenêtre inchangées, aucun acrylique vide. Les rectangles valent `[1702,2075 437x73]` et `[1658,1995 524x165]` avec 7 icônes. Avec mspaint en plus (8 icônes, comme le banc 2), ils valent exactement `[1674,2075 492x73]` et `[1630,1995 579x165]` | `fin-A{1,2,3}-{5s,15s,120s}` |
| L3 | La plaque suit la loupe | Sur la coque pendant la loupe | Conforme (P1 à P5, et après le retour en Translucide : `[1639,2075 562x73]`, bords justes) | `fin-L3-back-transl-hover` |
| L4 | La plaque suit un changement de taille (Réglages › Dock › Taille) | Sur la coque à la nouvelle taille | **Partiel.** Par 8 pas au clavier (100 → 140 %) : plaque `[1611,2058 619x89]`, juste à 3 s. **Par un clic sur la glissière (100 → 140 en un saut) : la plaque reste à `[1622,2058 597x89]` pendant au moins 3 s**, alors que la coque est dessinée de x 1611 à 2229, soit 11 px trop courte de chaque côté. Elle se recale quand le pointeur passe sur le dock. Retour à 100 % : plaque juste. Taille remise à 100 | `fin-L3-size-rest` (décalée), `-rest2`, `fin-L3-size140`, `fin-L3-size100` |
| L5 | La plaque suit le plein écran | Cachée en plein écran, revient ensuite | F11 sur la page de test : dock, plaque et barre du principal `vis=False`. Elles reviennent après F11 | `fin-L3-fullscreen` |
| L6 | Translucide ↔ Opaque | Pas de plaque en opaque, plaque juste au retour | En Opaque, plus de fenêtre `BerthPlate`. Au retour en Translucide : `[1674,2075 492x73]`, bords justes | `fin-L3-opaque-rest`, `fin-L3-back-transl-rest` |
| L7 | Opaque : clic, menu, loupe, bulle | Tous marchent | Clic sur mspaint réduit : restauré et devant. Clic droit : menu « Nouvelle fenêtre, Garder dans le dock, Fermer », fermé par Échap (le premier plan revient à mspaint). Loupe et bulle présentes ; la bulle donne 12,3:1. **Remarque** : la bulle affiche « mspaint.exe », pas « Paint » | `fin-L3-opaque-hover`, `fin-L3-opaque-menu` |
| L8 | Marge de la fenêtre au-dessus de la coque, au repos | Ni noire ni opaque | Page blanche visible au-dessus de la coque, en translucide et en opaque (pixels `255,255,255`) | `fin-L3-opaque-rest`, `fin-P-transl-dark-white-rest` |
| L9 | Clic à quelques pixels au-dessus et à côté de la coque | Il atteint la page de test | En translucide, 4 clics sur 4 reçus : 7 px au-dessus, 7 px à gauche, 5 px à droite, 7 px sous la coque. En opaque, 2 sur 2 (au-dessus, à gauche) | titre `bench-click N` |
| L10 | Haut d'une icône grossie et bulle du nom | Laissent passer les clics | Clic à y = 2070 (haut de l'icône grossie, au-dessus de la coque) et à y = 2042 (bulle) : tous deux reçus par la page | `fin-L3-hover-passthru` |
| L11 | Glissé qui sort de la coque vers le haut (icône Edge, de 2112 à 1700) | Se termine proprement | Dock au repos, plaque inchangée, aucun clic transmis à la page, premier plan inchangé, réglages inchangés (md5) | `fin-L3-drag-after` |
| L12 | Clic sur mspaint réduit, puis second clic | Restauré et devant, puis réduit | 1er clic : restauré, au premier plan. 2e clic : réduit, le premier plan revient à la page | `fin-L3-paint-hover` |
| L13 | CPU dock caché sous un plein écran | Au repos | Arbre de Berth (15 processus) : 47 ms de CPU sur 10 s au repos, et 47 ms sur 10 s en plein écran. Processus principal seul : 47 au repos, 94 en plein écran | — |
| L14 | Loupe sur une icône d'extrémité | L'icône sous le pointeur grossit le plus | **Remarque.** Ce relevé a été fait après les redémarrages d'Explorer, quand Edge, d'abord en dernier, est passé avant Teams et Outlook. Pointeur sur Outlook (dernière icône) : Edge et Teams grossissent, Outlook reste petit, alors que la bulle dit bien « Microsoft Outlook ». Pointeur sur l'Explorateur (première icône) : Ledge paraît aussi gros. Sur Discord (au milieu) : correct. Avant ces redémarrages, avec Edge en dernier, la dernière icône grossissait normalement | `fin-L3-hover-outlook`, `-explorer`, `-discord` |

## 3. Lot 5 : la recherche (les 14 points de Lu)

Alt+Espace, saisie et Entrée passent par `bt2 key`, avec le panneau au premier plan (contrôlé avant chaque touche). Le panneau suit la matière choisie dans Réglages :
- sous verre, la fenêtre est la carte seule, `[1520,488 800x424]` ;
- en opaque, elle a une marge de 30 px (24 × 1,25), `[1490,458 860x484]` ;
- la carte reste à (1520, 488) dans tous les cas.

| # | Scénario | Attendu | Observé | Capture |
|---|---|---|---|---|
| S1 | Opaque → Translucide → Verre liquide → Opaque, Alt+Espace à chaque fois | Sous verre, la carte seule. En opaque, marge de 24 px. La carte ne saute pas. Pas de cadre givré | Conforme : voir les rectangles ci-dessus, et au portrait (S6). Aucun cadre givré | `fin-S1-{transl,liquid,opaque}-white`, `fin-S1-*-black` |
| S2 | Coins DWM et rayon de la carte, ombre | Coins alignés, ombre DWM | Coins arrondis sans acrylique nu visible, ombre DWM présente sous verre. En opaque, l'ombre CSS est coupée, à peine visible, au bord de la fenêtre. Pas mesuré au pixel | `fin-S1-transl-white`, `fin-S5-opaque-first` |
| S3 | Encre 2 : en-tête « Applications » et texte indicatif, sur blanc et sur noir | ≥ 4,5 | Thème sombre seulement. Translucide : 4,61 et 4,66 sur blanc ; 5,08 et 5,15 sur noir. Verre liquide : 4,94 et 5,35 ; 5,29 et 5,70. Opaque : 5,14 et 5,20. **Thème clair non mesuré** | mêmes que S1 |
| S4 | Le verre reste vivant après la saisie, et le panneau se cache quand il perd le focus | Oui | Après la saisie de « paint », le fond de la carte varie toujours avec la page sous lui. Un clic sur la page de test cache le panneau, et la page reçoit le clic et le premier plan | `fin-S7-paint-typed` |
| S5 | Matière changée panneau caché, puis ouverture | Pas de cadre avec une carte transparente sur rien | Première image prise juste après Alt+Espace : en Verre liquide comme en Opaque, carte entière, pas de cadre vide | `fin-S5-liquid-first`, `fin-S5-opaque-first` |
| S6 | Portrait à 150 %, principal à 125 % | Géométrie juste | Pointeur sur le portrait (−1080, 2000) : en opaque `[-1596,846 1032x579]` ; en translucide `[-1560,882 960x507]` (marge 36 = 24 × 1,5), centre à x = −1080, la carte ne saute pas. Principal : voir S1. **Le serrage dans une zone de travail courte n'est pas mesuré** | `fin-S6-portrait-opaque-crop`, `-transl-crop` |
| S7 | mspaint réduit (par message), « paint », Entrée | Restauré, devant, pas de deuxième instance | Meilleur résultat « Paint ». Après Entrée : restauré, au premier plan, un seul `mspaint.exe` | `fin-S7-paint-typed` |
| S8 | mspaint derrière la page de test | Il passe devant | Au premier plan, un seul processus | — |
| S9 | Application non lancée | Elle démarre | Les deux mspaint fermés (`WM_CLOSE`), puis « paint » et Entrée : un nouveau mspaint démarre, au premier plan | — |
| S10 | Deux fenêtres (deux mspaint) | La plus récemment utilisée vient devant | Dans les deux ordres d'activation, c'est la dernière activée qui vient devant | — |
| S11 | Raccourcis de profils Chrome | — | **Non mesuré** : demande le Chrome du propriétaire | — |
| S12 | Application du Store suspendue | — | **Non mesuré** : demande une application du Store du propriétaire | — |
| S13 | Journal | Pas de `restored but not given the foreground` | 0 ligne sur toute la séance | journal |
| S14 | Entrée sur « Explorateur de fichiers », sans dossier ouvert, puis avec un dossier ouvert | Un nouveau dossier s'ouvre les deux fois, jamais le bureau ni la barre | Sans dossier : la fenêtre préchargée (cachée) d'Explorer s'affiche sur « Accueil », au premier plan. **Avec ce dossier ouvert : rien de nouveau**, ni fenêtre ni onglet ; le dossier garde le premier plan. Jamais le bureau ni la barre | `fin-S14-typed` |

## 4. Lot 2 : la barre et la zone de notification

| # | Scénario | Attendu | Observé | Capture |
|---|---|---|---|---|
| A′ | Trois redémarrages d'Explorer. Liste masquée relevée avant, puis comptes à 5 s, 15 s et 2 min | 12 masquées + 5 épinglées | Avant : 12 + 5. À chaque redémarrage : 14 à 5 s, puis **13** à 15 s et à 2 min ; 5 épinglées tout du long. Après le premier redémarrage, la liste n'a plus « Bureau à distance », mais elle a deux icônes d'Explorer absentes avant : « SteelSeries Sonar » et « Sécurité Windows ». À 13:49, « Bureau à distance » est revenu seul : 14 | `fin-A0-tray`, `fin-A1-tray`, `fin-A3-tray` |
| A′ journal | Une ligne `tray: after the restart …` qui nomme les icônes | Une par redémarrage | Elle vient 3 à 4 s après `hid 2 bar(s) after an Explorer restart` pour `icons asked for again, spy is the first Shell_TrayWnd`, puis 5 s plus tard :<br>1 : `3 icon(s) gone ["Explorateur Windows (SteelSeries Sonar - Gaming : 100%)", "Explorateur Windows (Retirer le périphérique en toute sécurité et éjecter le média)", "Explorateur Windows (Périphériques Bluetooth)"], 0 kept without answering Berth []`<br>2 : `4 icon(s) gone [… les trois mêmes …, "wallpaper64 (Wallpaper Engine)"], 0 kept`<br>3 : `3 icon(s) gone [les trois d'Explorer], 0 kept`<br>« Bureau à distance » n'y figure jamais | journal |
| A′ autres | Barres et zones de travail | Inchangées | Barres à y = 0, zones de travail justes, barres natives masquées, aux 9 relevés | `bt2 mon`, `bt2 taskbars` |
| C2′ | « Fenêtre » avec deux dossiers de test en processus séparés (f2 pid 31360, f1 pid 31424 ; shell 25628) | Les deux listés, pas « Program Manager ». Celui de derrière passe devant | Liste « f2 », « f1 », rien d'autre. f1 choisi : au premier plan à 1 s et à 3 s | `fin-C2-fenetre` |
| C6′ | « Fermer la fenêtre » sur f1, f2 ouvert ; puis sur f2, seul | À 1 s, f2 ; puis la fenêtre de dessous, pas la barre | f1 fermé : premier plan à f2 à 1 s. f2 fermé (la page de test juste dessous) : premier plan à la page de test à 1 s, pas à la barre | — |
| BS | Matière de la barre changée en direct (Verre liquide, Opaque, Translucide) | La barre change sans relance | Les deux barres changent aussitôt. Pixel (600, 20) de la barre principale : 38 en liquide, 44 en opaque, 47 en translucide | `fin-bar-{2271,1829,2050}-{main,portrait}` |

## 5. Bases

| # | Scénario | Attendu | Observé | Capture |
|---|---|---|---|---|
| B1 | Les deux barres | Barres à y = 0 sur les deux écrans | `[0,0 3840x40]` et `[-2160,0 2160x48]`, visibles, à chaque relevé | `bt2 wins` |
| B2 | Centre de contrôle, depuis chaque barre | Il s'ouvre sur l'écran de la barre | Principal : la fenêtre de la barre passe à 740 px de haut, panneau Réseau, Bluetooth, Son… Portrait : à 888 px, même panneau. Échap le ferme | `fin-B-cc-main`, `fin-B-cc-portrait-crop` |
| B3 | F11 sur chaque écran | La barre de cet écran se cache, puis revient | Principal : voir L5. Portrait (page noire posée sur le portrait) : barre du portrait `vis=False` ; barre principale et dock restent ; tout revient après F11 | `fin-L3-fullscreen`, `fin-B-F11-portrait` |
| B4 | Alt+Tab | Aucune entrée de Berth | 9 entrées : les pages de test, Paint et les applications du propriétaire. Aucune de Berth | non versée (fenêtres du propriétaire) |

## Décompte

44 lignes : 6 dans le tableau 1, 14 dans le tableau 2, 14 dans le tableau 3, 6 dans le tableau 4 et 4 dans le tableau 5. Quelques lignes regroupent plusieurs mesures (P5, L2, L9, A′ et C6′).

- Réussis : 35 lignes.
- Avec défaut ou remarque : 7 lignes (P5, L4, L7, L14, S14, A′ et A′ journal).
- Non mesurés : 2 lignes (S11, S12), et des parties de 3 autres (S2, S3, S6).

## Défauts et remarques par lot

Lot 3, le dock :
1. **Le dock ne suit pas le thème forcé.** Avec `BERTH_THEME_TRIAL=light`, la barre passe en clair, mais la coque et la bulle du dock restent sombres. Réglages n'a pas de choix de thème. Le dock en thème clair ne se vérifie donc qu'en changeant le thème de Windows. (P5)
2. **Après un saut de taille par clic sur la glissière** (100 → 140 %), la plaque garde l'ancienne largeur pendant au moins 3 s : `[1622,2058 597x89]` pour une coque de x 1611 à 2229, soit 11 px de chaque côté sans verre. Elle se recale quand le pointeur passe sur le dock. Par pas au clavier, elle est juste. (L4)
3. Remarque : sur l'icône d'extrémité, la loupe grossit les voisines plutôt que l'icône sous le pointeur. Vu après un changement d'ordre des icônes. (L14)
4. Remarque : la bulle de mspaint dit « mspaint.exe ». (L7)

Lot 2, la barre et la zone de notification :

5. Après un redémarrage d'Explorer, la liste des icônes masquées n'est pas celle d'avant. On a 13 icônes au lieu de 12 :
   - « Bureau à distance » manque à 15 s et à 2 min, à chacun des trois redémarrages. Il revient seul plus tard (vu à 13:49). La ligne de journal ne le nomme pas.
   - Deux icônes d'Explorer, absentes avant, apparaissent : « SteelSeries Sonar » et « Sécurité Windows ».

   (A′)

Lot 5, la recherche :

6. **Entrée sur « Explorateur de fichiers » quand un dossier est déjà ouvert : aucune nouvelle fenêtre** (ni onglet), alors qu'une nouvelle fenêtre est attendue. Sans dossier ouvert, c'est la fenêtre préchargée d'Explorer qui s'affiche. (S14)

## Non vérifié

- Le dock et la recherche en thème clair : pas de choix de thème dans Berth, et le thème de Windows ne devait pas changer. Seul le forçage `BERTH_THEME_TRIAL` a été essayé (P5).
- S11 (profils Chrome) et S12 (application du Store suspendue) : ils demandent des applications du propriétaire.
- Recherche :
  - le serrage du panneau dans une zone de travail courte ;
  - l'alignement des coins DWM au pixel ;
  - Alt+Espace en plein écran exclusif ;
  - le service Windows Search arrêté ;
  - un changement d'échelle à chaud.
- Win+D : non utilisé.
- C5 du lot 2 (Aide) et C7 (« Quitter l'application » sur l'Explorateur) : hors du périmètre de cette recette.

## État final

Berth installé en marche (pid 40736, garde 13088), surface **Translucide**, taille du dock 100 %. Réglages identiques à la sauvegarde.

- `bt2 mon` : DISPLAY2 travail `[0,40 3840x2035]`, DISPLAY1 travail `[-2160,48 2160x3792]`.
- `bt2 taskbars` : masquage automatique True, barres natives masquées.
- Tuiles à 1595, dock `[1685,1995 469x165]`, plaque `[1729,2075 382x73]` (6 icônes).
- Fenêtres de test fermées : Edge du banc, mspaint, dossiers f1 et f2, Explorateur ouvert par S14.
- Presse-papiers remis, et la remise est vérifiée à l'identique.
- Zone de notification : 14 masquées et 5 épinglées.
