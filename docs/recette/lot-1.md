# Recette du lot 1 : socle et widgets

Date : 2026-12-06, entre 20:21 et 20:41, sur la machine du propriétaire.

Machine :
- Windows 26H2, build 26300, thème sombre.
- Écran principal : 3840 × 2160 à 125 %, à l'origine.
- Écran portrait : 2160 × 3840 à 150 %, à x = −2160.
- Explorer et Wallpaper Engine tournent.

Commandes au banc : `tools/win-test/bt` et des scripts PowerShell qui ne cliquent ou ne tapent qu'après avoir vérifié la cible.
- Un clic n'est envoyé que si la fenêtre sous le curseur est à Berth ou est le bureau.
- Une touche n'est envoyée que si la fenêtre au premier plan est à Berth ou est le bureau.

## Build recetté

- La recette porte sur **Berth 0.1.0 installé par le propriétaire** : `C:\Users\Desan\AppData\Local\Berth\berth.exe`.
  - Il vient de l'installeur construit à 20:14 depuis `dfa3ec0`.
  - Il ne diffère de l'arbre commité avec cette recette que par un commentaire de documentation (`media.rs` : lien `[art()]`), ce qui ne change pas le binaire.
- L'installeur reconstruit depuis l'arbre final est dans `C:\Users\Desan\Downloads\Berth_0.1.0_x64-setup.exe`.
  - 3 749 018 octets, sha256 `91040bd9…dc9`.
  - La seule alerte de Tauri porte sur l'identifiant `dev.berth.app` (conflit sous macOS, sans effet sous Windows).
- La garde a aussi été vérifiée une fois sur le build de release temporaire (`berth-target\release`), avant l'installation.
- Pendant cette recette, un Berth de banc (build de debug) et le Berth installé partageaient l'identifiant `dev.berth.app` et les dossiers `%APPDATA%\Berth` et `%LOCALAPPDATA%\Berth\run` ; d'où les réglages du propriétaire sauvegardés puis remis. Depuis la revue finale, une build de debug a sa propre identité (`dev.berth.app.dev`, dossiers et valeur Run `Berth-dev`) et `berth-win stop` n'arrête que l'exécutable du banc.

## Disposition des fenêtres pendant la recette

La fenêtre du propriétaire (Ledge Desktop) n'était plus maximisée : elle couvrait x 782 à 2597 sur l'écran principal. Les scénarios ont donc utilisé :
- la bande libre à gauche de l'écran principal : tuiles, glisser, musique ;
- le haut de l'écran portrait (y < 1884), le bas étant occupé par une fenêtre du propriétaire.

Aucun scénario n'a dû être sauté faute de place sur l'écran principal.

Réglages de la recette :
- quatre tuiles sur le principal : horloge petite, calendrier petit, météo large, musique large ;
- deux tuiles sur le portrait : calendrier large, horloge petite ;
- les réglages du propriétaire sauvegardés avant, puis remis à l'identique (même SHA-1).

## Résultats

32 lignes : 29 réussies (dont 3 avec remarque : lignes 2, 20 et 26), 1 partielle (ligne 11, Win+D), 1 en partie rejouée (ligne 31, persistance), 1 non rejouée dans cette recette (ligne 32, écran absent, couverte par la tâche 7), 0 échec.

Les lignes sans capture le disent dans leur dernière colonne et nomment la preuve relevée (log, `bt wins`, registre, fichier de réglages).

Captures : `captures/lot-1/`.

| # | Scénario | Attendu | Observé | Capture |
|---|---|---|---|---|
| 1 | Premier lancement (pas de `settings.json`) : sur le Berth installé, après effacement de ses réglages (sauvegardés) | Cinq tuiles de départ sur l'écran principal, en bas de pile ; réglages écrits ; valeur Run écrite (release) | `[17,7 204x224]`, `[212,7 204x224]`, `[17,212 399x224]`, `[17,417 399x224]`, `[17,622 399x224]`, z 295-299 (bas de pile) ; `settings.json` 1334 o ; Run `Berth` = chemin installé | `01-first-run.jpg` |
| 2 | Aucune tuile au démarrage | Réglages ouverts sur Widgets | Ouverts sur Widgets, sans tuile. **Remarque** : lancé depuis un processus d'arrière-plan, Windows refuse le premier plan, et la fenêtre s'ouvre derrière la fenêtre active | `04-no-tiles-opens-widgets.jpg` |
| 3 | Réglages illisibles (JSON tronqué) | Copie `.bad-<horodatage>`, départ sur les valeurs par défaut | Log `settings: unreadable, moved to …settings.json.bad-1796585409`, cinq tuiles de départ | sans capture ; preuve : ligne de log et fichier `settings.json.bad-1796585409` (27 o) listé dans `%APPDATA%\Berth` |
| 4 | Réglages d'une version future (`version: 99`) | Message, sortie, fichier intact | « Ces réglages viennent d'une version plus récente de Berth. », sortie, SHA-1 inchangé | `02-newer-version.png` |
| 5 | Réglages verrouillés par un autre processus | Message, sortie, fichier intact | Message d'erreur d'accès, log `os error 32, exiting`, SHA-1 inchangé | `03-locked-file.png` |
| 6 | Tuiles sur les deux écrans | Taille selon l'échelle de chaque écran | Principal 125 % : petite 204 × 224. Portrait 150 % : large `[-2139,9 477x267]`, petite `[-2139,255 243x267]` | `05-primary.jpg`, `05-portrait.jpg` |
| 7 | Glisser : accroche | Dépôt aligné sur la grille | Calendrier lâché à (523, 762) → case (2, 3), fenêtre `[510,778]` = 22 + 2 × 244 | sans capture ; preuve : log `drop 2 at (523, 762): Ok(Cell { col: 2, row: 3 })` et rect `bt wins` `[510,778]` |
| 8 | Glisser : évitement | Lâché sur une tuile occupée → case libre la plus proche, sans chevauchement | Lâché sur la musique (0, 2) → case (0, 3) `[22,778]` | `06-drag-avoid.jpg` |
| 9 | Glisser vers l'écran portrait | Change d'écran et prend la taille de l'écran d'arrivée | Lâché à (−1327, 1062) → portrait, case (3, 3), `[-1255,936]`, réglage `UID260` | `07-drag-to-portrait.jpg` |
| 10 | Verrou | Glisser refusé, « Retirer » grisé, « Déverrouiller » proposé | `"locked": true`, glisser sans effet (rect et log inchangés), menu conforme ; déverrouillé ensuite | `08-menu-locked.png` |
| 11 | Win+D | Tuiles visibles tant que le bureau est au premier plan, puis retour en bas de pile | **Partiel.** Premier plan = bureau (vérifié), Win+D : les six tuiles passent en z 21-26 (devant). Deux secondes plus tard, le client League of Legends s'est activé de lui-même ; les tuiles sont revenues en bas de pile (z 299+), comme prévu. Le deuxième Win+D n'a pas été envoyé : le premier plan n'était plus à Berth. Pas de capture de l'état « au-dessus » | sans capture ; preuve : `bt wins berth` (z 21-26, puis z 299+) et `bt fg` (Progman, puis League) |
| 12 | Menu : Taille Large puis Grande | La tuile change de taille sur place | Horloge `243x267` → `477x267` → `477x513` (2 × 2), voisins inchangés | `09-menu.png`, `10-size-grande.jpg` |
| 13 | Menu : Ajouter un widget… | Réglages ouverts sur Widgets, au premier plan | `[1432,737 975x625]` au premier plan | `14-page-widgets.png` (prise juste après ce clic, échelle encore à 100 %) ; `bt fg` = Réglages |
| 14 | Menu : Retirer ce widget | La tuile disparaît | 7 → 6 tuiles | sans capture ; preuve : `bt wins berth`, 7 → 6 fenêtres de tuile visibles, la fenêtre `0x902f2` n'existe plus |
| 15 | Menu : Verrouiller / Déverrouiller | Bascule du verrou | `locked` true puis false | `08-menu-locked.png` |
| 16 | Menu : Réglages… | Réglages ouverts au premier plan | Ouverts et au premier plan | sans capture ; preuve : `bt fg` = Réglages `0xb097a [1432,737 975x625]` |
| 17 | Menu : Quitter Berth | Sortie propre, plus de processus | Log `quit: clean exit`, `guard: parent exited cleanly`, `guard.json` retiré, aucun processus | sans capture ; preuve : log `quit: clean exit` / `guard: parent exited cleanly`, `run\` ne contient plus que `berth.log`, `bt wins berth` : aucun processus |
| 18 | Réglages : toutes les pages | Apparence, Widgets, Général, À propos | Les quatre pages s'affichent, « Version 0.1.0 » | `14-page-*.png` |
| 19 | Réglages : échelle 125 % | Les tuiles grandissent, sans chevauchement | `widgetPct: 125`. Principal : petite 254 × 277 à `[22,10]`. Portrait : grande 597 × 641 | `11-scale-125.png` |
| 20 | Réglages : recherche de ville | Résultats Open-Meteo, choix enregistré | « courcelles » → 5 résultats, le premier « Courcelles, Wallonie, Belgique » enregistré. **Remarque** : trois résultats portent le même libellé « Courcelles, Bourgogne-Franche-Comté, France », indiscernables | `12-city-search.png` |
| 21 | Réglages : ajouter un widget (galerie) | Une tuile posée à la première place libre | Horloge petite posée en (2, 0) sur le principal, 7 → 8 fenêtres | `06-drag-avoid.jpg` (l'horloge ajoutée est la tuile en haut à droite, case (2, 0)) ; preuve : `settings.json` (instance 7, case (2, 0)), 7 → 8 fenêtres |
| 22 | Réglages : surfaces à chaud | Opaque → translucide → verre liquide → opaque, sans relancer | Réglage écrit à chaque clic. Les fenêtres se réduisent à la carte en verre (`[-2115,23]`) et reprennent leur marge en opaque (`[-2134,12]`) | `16-surface-*.jpg` |
| 23 | Horloge : passage de la minute | L'aiguille avance | 20:32 → 20:33 sur deux captures à 62 s d'écart | `17-clock-2032.png`, `17-clock-2033.png` |
| 24 | Calendrier | Jour et semaine justes | Dimanche 6 décembre, 6 en corail, semaine 49 (ISO) | `05-portrait.jpg` |
| 25 | Météo, données réelles | La tuile montre l'actuel et les jours suivants | Courcelles 2°, Couvert, lun. 4°, mar. 4°, mer. 9°. Open-Meteo au même moment : 2,2 °C, code 3, max 4,4 / 3,5 / 9,1 | `13-weather-courcelles.png` |
| 26 | Musique : données réelles et commandes | Titre, artiste, pochette, avancement ; lecture/pause, suivant, précédent | Données du lecteur du propriétaire. Lecture → l'icône passe à pause. Suivant → nouveau titre et nouvelle pochette. Précédent → le lecteur repart du début du titre (sa propre règle), et un deuxième appui rapproché ne revient pas au titre d'avant | `18-music-*.png` |
| 27 | Garde : processus tué | La garde restaure, retire le marqueur et s'arrête | Installé : `taskkill /F` de l'app seule → `guard: parent exited, restored 0 action(s)`, `guard.json` retiré, aucun processus. Même résultat sur le build de release temporaire | sans capture ; preuve : log, `run\` sans `guard.json`, aucun processus `berth.exe` ; build temporaire : `bt wins berth` : aucun processus, donc aucune fenêtre de tuile |
| 28 | Démarrage avec Windows | L'interrupteur écrit et retire la valeur Run | Off : valeur absente, `autostart: false`. On : `"C:\Users\Desan\AppData\Local\Berth\berth.exe"`. StartupApproved jamais écrit | `15-autostart-off.png` |
| 29 | Redémarrage d'Explorer | Les tuiles restent, en bas de pile ; la barre native revient | `taskkill /F /IM explorer.exe` puis `start explorer` : barre (`Shell_TrayWnd` visible) revenue en moins de 10 s. Les six tuiles gardent leurs fenêtres et rects, z 285-290 juste au-dessus de `Progman`. Berth n'a pas redémarré | `19-after-explorer-restart.jpg`, `19-taskbar-back.png` |
| 30 | Instance unique | Un deuxième lancement ouvre Réglages dans le processus en cours | Le deuxième `berth.exe` s'arrête, Réglages s'affiche au premier plan, toujours deux processus (app et garde) | sans capture ; preuve : liste des processus (toujours deux, app et garde) et `bt wins` / `bt fg` = Réglages `vis=True` |
| 31 | Disposition gardée après relance | Une disposition enregistrée revient à l'identique au lancement suivant | Observé dans cette recette : chaque dépôt est écrit aussitôt dans `settings.json` (ligne 9 : instance 2, `UID260`, case (3, 3)) ; chaque lancement à partir d'un fichier écrit place les tuiles sur les cases du fichier (ligne 6) ; au rétablissement final, le Berth du propriétaire, relancé sur ses propres réglages restaurés, remet ses trois tuiles sur leurs cases (5, 6), (7, 6), (9, 6) (`bt wins` : `[1258,1555]`, `[1746,1555]`, `[2234,1555]`), et le fichier, avec sa ville (Courcelles) et sa surface, n'est pas réécrit (même SHA-1 avant et après le lancement). **Non rejoué** : glisser, quitter, relancer dans la même suite ; fait à la tâche 7 (`task-7-report.md`, étape 3 : après `berth-win stop` puis `berth-win run`, la tuile déposée sur le portrait revient à `[-1671,747 243x267]`, les quatre autres inchangées). L'affichage de la ville du propriétaire après relance n'a pas été regardé | sans capture ; preuve : `settings.json` et `bt wins` |
| 32 | Écran absent au démarrage | Les tuiles d'un écran inconnu vont sur l'écran principal, sans chevauchement ; le fichier garde l'écran d'origine | **Non rejoué dans cette recette.** Fait à la tâche 7 (`task-7-report.md`, étape 4, build de debug) : instance 2 sur `"missing"`, case (0, 1) déjà prise → affichée en (1, 0) sur le principal, sans chevauchement ; le fichier garde `"monitor": "missing"`, case (0, 1) | aucune dans cette recette (tâche 7 : `t7e.png`, hors dépôt) |

## Non vérifié

- **Jeu en plein écran exclusif.** Aucun jeu lancé ; le passage des tuiles en bas de pile sous un plein écran exclusif n'est pas mesuré.
- **Changement d'échelle Windows à chaud** (125 % → 150 % sans relancer). Seule l'échelle des widgets (réglage Berth) a été changée à chaud.
- **Mise en veille et reprise.**
- **Fin de session** (`WM_ENDSESSION`, déconnexion, redémarrage). Le chemin `clean_exit` à la fin de session n'est pas observé.
- **Chevauchement quitter-relancer de la garde.** Une relance immédiate après « Quitter » n'a jamais placé l'ancienne garde après le nouveau marqueur ; couvert par des tests unitaires seulement.
- **Autres builds de Windows** : seul le build 26300 a été vu.
- **Effets de transparence désactivés** dans Windows : surfaces translucide et verre liquide non vues dans ce cas.
- **Win+D, retour** : le deuxième Win+D (fenêtres qui reviennent, tuiles qui repassent derrière) n'a pas été rejoué dans cette recette ; il l'avait été à la tâche 7. La capture de l'état « tuiles au-dessus » manque.
- **Écran absent au démarrage, sur ce build** : pas rejoué sur 0.1.0 ; seul le banc de la tâche 7 (build de debug) l'a vu (ligne 32).
- **Écran débranché en cours de route** : jamais fait, ni ici ni à la tâche 7.
- **Persistance d'un glisser après « Quitter » et relance, sur ce build** : pas rejoué en une suite ; vue à la tâche 7 seulement (ligne 31).
- **Ville du propriétaire affichée après relance** : son fichier garde la ville, mais la tuile météo n'a pas été regardée après la relance finale.
- **Refus faute de place** (« Pas de place sur cet écran ») : la grille n'a jamais été pleine ; tests unitaires et rendus.
- **Météo hors ligne, ville introuvable** : réseau non coupé ; tests du cœur.
- **Musique sans lecteur, ou lecteur sans pochette** : un lecteur avec pochette tournait ; tests et rendus.
- **Thème clair** : les tuiles ont été vues claires une fois (capture 01, quand Windows était passé en clair), mais le thème clair n'a pas été parcouru scénario par scénario.
- **L'installeur lui-même** : installé par le propriétaire, pas par le banc. La désinstallation n'est pas vérifiée. Point à vérifier : le dossier d'installation `%LOCALAPPDATA%\Berth` est aussi celui des journaux et du marqueur (`run\`).
