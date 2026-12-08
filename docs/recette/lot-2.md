# Recette du lot 2 : barre du haut et zone de notification

Date : 2026-12-07, entre 00:15 et 01:06, sur la machine du propriétaire.

Machine :
- Windows 26H2, build 26300, thème sombre.
- Écran principal (`DISPLAY2`) : 3840 × 2160 à 125 %, à l'origine.
- Écran portrait (`DISPLAY1`) : 2160 × 3840 à 150 %, à x = −2160.
- Explorer et Wallpaper Engine tournent. Barre native : masquage automatique désactivé hors Berth.

Commandes au banc : `tools/win-test/bt` et des scripts PowerShell (rectangles des barres, styles de fenêtre, échelle d'un écran).
- Un clic ne vise qu'une fenêtre de Berth, une fenêtre de test ouverte par le banc (Explorateur sur `berth-lot2-bench\fenetre-test`, Edge sur une page de test) ou le bureau.
- Une touche n'est envoyée qu'après `bt fg`, quand le premier plan est à Berth ou à une fenêtre de test.
- Après chaque passage du build de debug : `berth-win stop`, puis `berth.exe --restore`, puis contrôle de l'état de référence (zones de travail `[0,0 3840x2100]` et `[-2160,0 2160x3768]`, masquage automatique désactivé, deux barres natives visibles).

## Builds recettés

- **Build de debug du banc** (identité `dev.berth.app.dev`) : lignes 1 à 24. Il a été reconstruit après chaque correction trouvée pendant la recette.
- **Release installée** : lignes 25 à 32 au premier passage, lignes 34 à 37 au tour de corrections, sur `C:\Users\Desan\AppData\Local\Berth\berth.exe`.
  - Construite depuis `9b1f7e2`, la tête du code après le tour de corrections ; les commits de documentation qui suivent ne touchent pas au code.
  - Installeur : `C:\Users\Desan\Downloads\Berth_0.1.0_x64-setup-lot2.exe`, 3 889 318 octets, sha256 `1b092da6…68cd8e`.
  - Le premier passage (lignes 25 à 32) a tourné sur la release de `a8fd4c8` (installeur de 3 882 159 octets), remplacée au tour de corrections.
  - La seule alerte de Tauri porte sur l'identifiant `dev.berth.app` (conflit sous macOS, sans effet sous Windows).
  - Avec l'accord du propriétaire, le banc a lancé l'installeur (`/S`, code 0). Il a remplacé le Berth 0.1.0 du lot 1.
- Un premier installeur, construit depuis `3b752a8` avant les cinq corrections, a été installé puis remplacé. Il n'est plus en service.

Réglages : ceux du propriétaire, en version 1 (translucide, widgets à 125 %, Courcelles). Ils ont été sauvegardés avant l'installation. Ceux du build de debug ont aussi été sauvegardés : pendant la recette, le propriétaire a retiré ses tuiles et épinglages de debug, et cinq tuiles ont été remises.

## Résultats

38 lignes (33 au premier passage, 5 ajoutées au tour de corrections du 2026-12-07, 01:25 à 01:35, sur la release reconstruite) :
- 32 réussies : 27 du premier passage, dont 1 avec remarque (ligne 20, corrigée mais vérifiée par un test seulement) et 1 vérifiée par la structure seulement (ligne 9), et les 5 lignes du tour de corrections (34 à 38) ;
- 5 échecs trouvés puis corrigés, réussis après correction : lignes 4, 16, 17, 24 (rejouée ligne 36) et 6, échec partiel (rejouée lignes 34 et 35) ;
- 0 partielle ;
- 1 non mesurée (ligne 33, écran débranché).

Captures : `captures/lot-2/`. Les lignes sans capture nomment la preuve relevée (journal, `bt wins`, `bt mon`, registre). Les captures sont des découpes de la barre, des menus ou de la liste, sans données du propriétaire.

| # | Scénario | Attendu | Observé | Capture |
|---|---|---|---|---|
| 1 | Barres au démarrage, taille 100 % | Une barre par écran à y = 0, 32 px logiques ; zones de travail réduites d'autant | Principal `[0,0 3840x40]`, portrait `[-2160,0 2160x48]` ; travail `[0,40 3840x2120]` et `[-2160,48 2160x3792]`. Même mesure sur la release | `l2-02-bar-primary.png`, `l2-02-bar-portrait.png`, `l2-21-release-bar.png` |
| 2 | Tuiles sous la barre | Les tuiles commencent sous la zone réservée | Première ligne de tuiles à y = 56 sur le principal (translucide) | sans capture ; preuve : `bt wins berth` |
| 3 | Pas de boucle de placement | Quelques `set_rect` à l'ouverture ou la fermeture d'un menu, puis le calme | Rafales de 4 lignes, puis plus rien pendant plus de 30 s | sans capture ; preuve : journal |
| 4 | Noms de la zone de notification | Première ligne de l'infobulle, nettoyée ; sinon la description de l'exécutable, puis son nom | Échec au départ : noms bruts. Corrigé par `d3e5a9b`. Après : « RazerAppEngine », « NZXT CAM », « Sécurité Windows - … » | `l2-03-tray-list.png` |
| 5 | Liste des icônes masquées, longue | Hauteur fixe de dix lignes, barre de défilement fine, Fin descend en bas | Demande du propriétaire, livrée par `360145f`. 16 icônes : dix lignes visibles, défilement ; la touche Fin amène la dernière | `l2-03-tray-list-end.png`, `tray-list-long-dark.png`, `tray-list-long-150-dark.png` (rendus) |
| 6 | Clic droit sur une icône de la liste | Le menu de l'application s'ouvre, la liste reste ouverte ; clavier et Échap utilisables ensuite | **Échec partiel puis correction.** Premier passage : menu de Claude ouvert, liste toujours là ; mais à la fermeture du menu, Windows a donné le clavier à une autre fenêtre (celle du propriétaire) et jamais à Berth : liste ouverte sans clavier, Échap sans effet. Corrigé par `486e136` : la tenue ne couvre qu'une perte du clavier, et quand le menu finit, la barre reprend le clavier ou replie la liste. Rejoué sur la release : lignes 34 et 35 | sans capture (le menu montrait des données du propriétaire) ; preuve : `bt wins` |
| 7 | Menu Berth, Échap | Le menu se ferme et le premier plan revient à la fenêtre d'avant | Conforme | sans capture ; preuve : `bt fg` avant et après |
| 8 | Groupe d'état (décision 5) | Son ouvre `ms-settings:sound`, réseau `ms-settings:network-status` | Livré par `a039730`. Son : page « Système > Son ». Réseau : « Réseau et Internet ». La fenêtre Paramètres déjà ouverte du propriétaire a été réutilisée et laissée ouverte | `l2-06-status-sound.png`, `l2-06-status-network.png` |
| 9 | Alt+Tab | La barre n'apparaît pas dans Alt+Tab | **Vérifié par la structure seulement** : les fenêtres de barre ont un propriétaire et pas `WS_EX_APPWINDOW`, menu ouvert ou non. Alt+Tab n'a pas été regardé à l'écran | sans capture ; preuve : script de styles |
| 10 | Win+D, aller et retour | Tuiles devant, barres en place, barre native remasquée ; au second Win+D les fenêtres reviennent | Tuiles devant, barres en place, barre native remasquée en 11 à 18 ms ; second Win+D : fenêtres revenues, tuiles derrière | sans capture ; preuve : `bt wins`, journal |
| 11 | Glisser une tuile vers le portrait | Accroche à la case, taille de l'écran d'arrivée, sous la barre | Case (2, 3) sur `UID260`, 224 × 236 | sans capture ; preuve : journal `drop … Ok(Cell { col: 2, row: 3 })` |
| 12 | Edge en F11 sur le portrait | La barre de cet écran se masque, l'autre reste ; tout revient à la sortie | bar-2 masquée, bar-1 en place ; retour à la sortie de F11 | sans capture (la page montrait une boîte d'Edge) ; preuve : `bt wins` |
| 13 | Vidéo en plein écran sur le principal | La barre du principal se masque, celle du portrait reste ; retour à la fermeture | bar-1 masquée, bar-2 en place ; fenêtre fermée : bar-1 revient | sans capture ; preuve : `bt wins` |
| 14 | Processus tué (debug) | La garde rend la barre native | `guard: parent exited, restored 3 action(s)` ; état de référence revenu | sans capture ; preuve : journal, `bt mon`, `bt taskbars` |
| 15 | Redémarrage d'Explorer (décision 1, A) | Reprise silencieuse : barre native remasquée, réserves refaites, icônes recueillies | Barre native restée masquée, réserves refaites, 16 icônes masquées et 2 épinglées revenues ; 2 s de `set_rect`, puis le calme | sans capture ; preuve : journal, `bt wins` |
| 16 | Quitter puis relancer en moins d'une seconde | Barres à y = 0, réserve correcte | **Échec puis correction.** Avant : barre décalée de 40 px vers le bas. Corrigé par `05259ee` (la barre est replacée quand elle s'affiche). Après : y = 0 en moins de 50 ms, deux fois en debug, une fois sur la release (ligne 30) | `l2-12-bar-shifted.png` (avant) |
| 17 | Taille de barre à chaud (75 → 150 → 100 %) | 60 px sur le principal, 72 sur le portrait à 150 %, sans décalage | **Échec puis correction.** Avant : barre décalée après le changement. Corrigé par `a8fd4c8` (chaque déplacement de la barre garde l'origine accordée par Windows). Après : 60 et 72 px à y = 0, au démarrage et à chaud | `l2-14-bar150.png`, `l2-14-bar150-portrait.png` |
| 18 | Échelle de Windows du portrait à chaud, 150 → 125 → 150 % | La barre passe de 48 à 40 px, puis revient ; la réserve suit | 48 → 40 px, travail y = 40 ; retour à 48, tuile redimensionnée ; `DISPLAY1` relu à 150 % | `l2-16-portrait-125.png` |
| 19 | Épingler par glisser | Une ligne de la liste glissée sur la barre y reste | OneNote ajouté à `trayPinned` et montré dans la barre | `l2-17-pinned.png` |
| 20 | Désépingler par glisser vers le chevron | L'icône retourne dans la liste | Conforme. **Remarque** : ensuite, Échap ne fermait pas la liste (le focus était parti avec l'icône). Corrigé par `e5bd724` (le menu reprend le focus) ; vérifié par un test, pas rejoué au banc (aucune icône épinglée dans les réglages de la release) | `l2-17-unpinned.png` |
| 21 | Épinglées après relance | L'ordre et le choix restent | Discord et Ledge toujours épinglés après plusieurs relances | sans capture ; preuve : réglages, `bt wins` |
| 22 | Clic droit sur une icône épinglée | Menu de l'application | Menu de Discord | `l2-19-discord-menu.png` |
| 23 | Menu de l'application, « Réduire » | La fenêtre active se réduit | Fenêtre Explorateur de test réduite, puis fermée | sans capture ; preuve : `bt wins explorer` |
| 24 | « Réglages de Berth… » depuis le menu Berth | Réglages s'ouvrent au premier plan | **Échec puis correction.** Premier passage : Réglages derrière la fenêtre active (le menu rendait le premier plan avant l'ouverture). Corrigé par `387626f` : Réglages s'ouvre d'abord, le menu se ferme après. Rejoué sur la release : ligne 36 | sans capture (la fenêtre de devant était au propriétaire) ; preuve : `bt fg`, `bt wins` |
| 25 | « Redémarrer… » (release) | Une confirmation au premier plan ; Annuler ne fait rien | Boîte « Berth », « Redémarrer maintenant ? », au premier plan ; Échap l'a fermée, rien n'a redémarré | `l2-22-restart-confirm.png` |
| 26 | Installation (release) | `/S` remplace le Berth installé | Code 0 ; `berth.exe` 14 867 968 octets, daté de la construction | sans capture ; preuve : taille et date du fichier |
| 27 | Pas de console (release) | `windows_subsystem` : aucune console | Enfants du processus : la garde et WebView2, aucun `conhost` | sans capture ; preuve : `Win32_Process` |
| 28 | Démarrage par la valeur Run (release) | `Berth` = chemin installé ; lancé par cette commande, Berth démarre | Run `Berth` = `"C:\Users\Desan\AppData\Local\Berth\berth.exe"` ; lancé par cette commande : barres, réserves, garde, tuiles | sans capture ; preuve : registre, `bt wins`, journal |
| 29 | Réglages du propriétaire (release) | Version 1 lue et migrée vers la version 2 ; fichier non réécrit tant que rien ne change | Tuiles, surface et ville du propriétaire en place ; `settings.json` toujours en version 1 sur le disque (écrit au premier changement) ; copie de sauvegarde gardée hors du dépôt | sans capture ; preuve : fichier de réglages |
| 30 | Quitter puis relancer (release) | Comme la ligne 16 | « Quitter Berth » : `guard: parent exited cleanly` ; relancé 0,6 s après : barres à y = 0, réserves correctes | sans capture ; preuve : journal, `bt wins`, `bt mon` |
| 31 | Processus tué (release) | La garde rend la barre native | `taskkill /F` : `guard: parent exited, restored 3 action(s)` en moins de 3 s ; état de référence revenu | sans capture ; preuve : journal, `bt mon` |
| 32 | `--restore` (release) | Barre native rendue, même sans marqueur | `restore: native taskbar given back on request, auto-hide off (no marker)`, code 0 | sans capture ; preuve : journal |
| 33 | Écran débranché puis rebranché | Sa barre disparaît puis revient ; la réserve suit | **Non mesuré** : le propriétaire n'a pas débranché d'écran pendant la recette | — |
| 34 | Clic droit dans la liste, menu dessiné par l'application (Claude), puis Échap (release, après les corrections) | La liste ne reste jamais ouverte sans clavier | Menu de Claude (fenêtre `Chrome_WidgetWin_1`, pas un menu Win32) au-dessus de la liste. Échap : le premier plan passe à la fenêtre du propriétaire, pas à Berth ; journal `bar: bar-1 folded its panel after a tray menu`, barre revenue à 40 px, liste fermée | sans capture (le menu montrait des données du propriétaire) ; preuve : journal, `bt wins` |
| 35 | Clic droit dans la liste, menu Win32 (Bureau à distance), puis Échap (release) | La fin du menu est vue ; la liste se replie ou reprend le clavier | Menu Win32 au-dessus de la liste. Échap : le premier plan reste à la fenêtre cachée de l'application ; Windows refuse de le rendre à la barre ; `folded its panel after a tray menu`, liste fermée. Le clavier n'est revenu à Berth dans aucun des deux cas : c'est le repli qui a joué | `l2-23-list-held-rdp-menu.png` |
| 36 | « Réglages de Berth… », puis « À propos de Berth » (release, après les corrections) | Réglages au premier plan, que la fenêtre soit à créer ou déjà là | `bt fg` = « Réglages de Berth » les deux fois, devant toute autre fenêtre ; menu fermé, barre à 40 px | `l2-24-reglages-front.png` |
| 37 | Icônes qu'aucun clic n'atteint (release) | Écartées de la liste | Corrigé par `d213b56`. Volume (« SteelSeries Sonar … ») et micro, sans message de rappel, ne sont plus listés ; « Sécurité Windows » non plus (sans rappel lui aussi). Bluetooth et « Retirer le périphérique » restent : ils donnent un rappel | `l2-25-list-end-clickable.png` |
| 38 | Barre enregistrée déplacée puis agrandie (test de banc `a_registered_bar_keeps_its_granted_origin_through_moves_and_resizes`, Berth arrêté) | L'origine accordée tient, la hauteur suit | `cargo test -p berth-shell … -- --ignored` : 1 passed ; zones de travail revenues ensuite | sans capture ; preuve : sortie du test, `bt mon` |

## Décisions du propriétaire, telles qu'appliquées

1. **Redémarrage de l'Explorateur : A, reprise silencieuse.** Berth remasque la nouvelle barre native, réenregistre ses barres, reprend la fenêtre espionne et recueille les icônes ; les tuiles restent (ligne 15).
2. **Bouton « Fenêtre » : B.** Le nom de l'application ouvre le menu maison (Réduire … Quitter) ; « Fenêtre » liste les fenêtres de l'application (ligne 23 pour le menu maison).
3. **Bouton « Aide » : A.** Un menu d'une ligne, « Aide de <application> », qui envoie F1. Couvert par les tests et les rendus ; pas rejoué au banc.
4. **Menu des tuiles : A.** Il garde « Réglages… » et « Quitter Berth » ; « Quitter Berth » y rend aussi la barre native.
5. **Groupe d'état : il ouvre des pages de Paramètres (décidé le 2026-12-07).** Jusqu'au centre de contrôle du lot 4 :
   - volume → `ms-settings:sound` ;
   - réseau → `ms-settings:network-status` ;
   - batterie → `ms-settings:batterysaver`.

   Le propriétaire avait vu les Paramètres rapides (Win+A) s'ouvrir en bas de l'écran, loin de la barre. Le chemin Win+A est retiré. Voir l'ADR 0005 (ligne 8).

## Constats

Les trois constats du premier passage sont corrigés (lignes 6, 24 et 37, rejouées sur la release) ; celui de la ligne 20 l'est par un test. Il reste :
- Après le menu d'une application ouvert depuis la liste, Windows ne rend jamais le clavier à Berth (deux menus essayés, lignes 34 et 35). La liste se replie donc au lieu de rester ouverte : on la rouvre d'un clic.
- Une application dont le menu n'est pas un menu Win32 et qui garde le premier plan dans son propre processus après l'avoir fermé ne signale pas la fin de son menu : la liste resterait ouverte jusqu'au clic suivant ailleurs. Cas non rencontré (le menu de Claude a rendu le premier plan à une autre application).
- « Sécurité Windows » ne donne pas de message de rappel : il n'est plus listé (ligne 37).
- À la fin de chaque passage, le premier plan est resté à la barre de Berth : Windows a refusé de le rendre à la fenêtre du propriétaire après les entrées simulées du banc.

## Non vérifié

- **Jeu en plein écran exclusif.** Aucun jeu lancé.
- **Mise en veille réelle, verrouillage, redémarrage et extinction réels.** Seule la confirmation de « Redémarrer… » a été ouverte puis annulée (ligne 25).
- **Session à distance.**
- **Processus élevés** : aucune icône d'un processus administrateur n'a été vue. `ChangeWindowMessageFilterEx` n'est pas mesuré.
- **Batterie** : la machine n'en a pas ; le pictogramme est omis et `ms-settings:batterysaver` n'a pas été ouvert.
- **Écran débranché puis rebranché** (ligne 33).
- **Un vrai démarrage avec Windows** : la valeur Run a été lue et sa commande lancée, sans ouvrir de session.
- **Alt+Tab à l'écran** : vérifié par la structure seulement (ligne 9).
- **Clic gauche sur une icône qui ouvre la fenêtre de son application** : pas observé en tant que tel.
- **Maj+F10 dans la zone de notification** : couvert par les tests seulement, pas au banc dans WebView2.
- **Plein écran passé dans la liste** : le cas d'une application en plein écran dont l'icône est masquée n'est pas mesuré à part.
- **Application UWP mise en plein écran depuis l'état maximisé.**
- **Refus d'`app_action` par une tuile** : la capacité n'est validée qu'à la construction.
- **Menu « Aide » au banc** (décision 3) : tests et rendus seulement.
- **Désinstallation** : non faite.
- **La plupart des scénarios ont tourné sur le build de debug.** La release a rejoué ce qui lui est propre (lignes 25 à 32) et les barres au démarrage. Le reste n'a pas été rejoué sur la release : Win+D, plein écran, redémarrage d'Explorer, taille à chaud.

## État laissé

- Berth 0.1.0 du lot 2 (release de `9b1f7e2`) installé dans `%LOCALAPPDATA%\Berth` et en marche. Barres de 40 et 48 px, masquage automatique activé : la barre native est masquée, comme prévu.
- Aucun Berth de debug ne tourne. Le profil Edge temporaire du banc est effacé.
