# Recette intégrée des lots 2 à 5, deuxième passage

Date : 2026-12-07, de 12:19 à 12:52, sur la machine du propriétaire.

**Passage interrompu.** Pendant le scénario C7, mon clic, qui visait la barre de titre d'une fenêtre de test (q2), est tombé sur la fenêtre Chrome du propriétaire, placée au-dessus. « Quitter l'application » a donc fermé Chrome (fenêtre 0x6912be, pid 29768, plus aucun processus `chrome` ensuite). Le script affichait la fenêtre au premier plan mais ne s'arrêtait pas quand ce n'était pas la fenêtre de test. C'est une faute du banc, pas un défaut de Berth : Berth a fait ce qu'on lui demandait. J'ai arrêté le banc ici pour prévenir tout de suite. Pour rouvrir la session : lancer Chrome, puis Ctrl+Maj+T (ou Historique › Récemment fermés). Je n'ai pas relancé Chrome moi-même : il a plusieurs profils.

Build : la release installée de `integration/lots-2-5` à f88676d (`C:\Users\Desan\AppData\Local\Berth\berth.exe`). L'installeur est `Berth_0.1.0_x64-setup-integration.exe`, 4 202 169 octets, sha256 `e4bb684f24458467497088c4e8ea30144e63e49ba1b2116dd51269e9f80dbb37`.

Installation : la version précédente (27860 et sa garde 23004) a été arrêtée, puis `--restore` (code 0), puis l'installeur `/S` (code 0). Berth est relancé (38216, garde 29608). Réglages sauvés dans `%TEMP%\berth-int2-backup\settings.json` (version 4, surface translucide). Presse-papiers sauvé dans `clipboard.txt` à côté ; il n'a pas été modifié.

Banc : `bt2` (`mon`, `taskbars`, `wins`, `fg`, `shot`, `click`, `key`, `close`), plus des scripts d'appoint dans `%TEMP%\berth-int2` : compte de la zone de notification par UI Automation, menus ouverts par clics réels aux positions lues par UI Automation, scénarios A et B.

Machine : écran principal `DISPLAY2` en 3840 × 2160 ; écran portrait `DISPLAY1` en 2160 × 3840, à x = −2160. Aucune échelle, aucun fond d'écran, aucun thème changé. Win+D n'a pas été utilisé.

## Résultats

| # | Scénario | Attendu | Observé | Capture | Verdict |
|---|---|---|---|---|---|
| A1 | Redémarrage d'Explorer, 3 fois ; comptes de la zone de notification avant, puis à 5 s, 15 s, 30 s et 2 min | Les comptes d'avant reviennent vers 4 s et tiennent | Avant : 12 masquées, 5 épinglées. À chaque redémarrage : 14 masquées à 5 s, puis 11 à 15 s, 30 s et 2 min ; 5 épinglées tout du long. Les redémarrages 2 et 3 partent de 11 et reviennent à 11. Une icône masquée n'est jamais revenue après le premier redémarrage (non identifiée). | `int2-A0-tray`, `int2-A{1,2,3}-{5s,15s,30s,120s}` | Échoué (1 icône perdue) |
| A2 | Journal de A | Une ligne `tray: icons asked for again, spy is the first Shell_TrayWnd` au moins 2 s après le redémarrage | Une ligne à chaque fois, 4 s après `hid 2 bar(s) after an Explorer restart` (382→386, 513→517, 644→648), espion premier ; pas de boucle. Au redémarrage, une rafale d'environ 75 lignes `dock: reserve` et `bar set_rect`, qui s'arrête dans la même seconde. | journal | Réussi |
| A3 | Barres et zones de travail après A | `[0,40 3840x2035]` et `[-2160,48 2160x3792]`, barres natives masquées | Conforme | — | Réussi |
| A4 | Tuiles après un redémarrage d'Explorer (lot 3, 08a1ceb) | Les tuiles restent à y = 1555 | Les tuiles passent de y = 1555 à y = 1595, comme si la bande du dock n'existait pas | `int2-tiles-after-A` | Échoué |
| A5 | Plaque de verre du dock après un redémarrage d'Explorer | La plaque reste sous la coque (y = 2075) | La plaque passe à `[1674,2002 492x73]`, 73 px au-dessus de la coque, alors que la fenêtre du dock n'a pas bougé : un rectangle d'acrylique vide flotte au-dessus du dock | `int2-dock-after-A` | Échoué |
| B1 | « Quitter Berth » (clic sur le menu Berth), puis relance après 0,2, 0,4, 0,6 et 1,0 s, cinq fois chacun ; contrôle à 3 s | Exactement un Berth et sa garde, barres à y = 0, zones de travail justes, barre native masquée | 19 essais joués, tous conformes (app = 1, garde = 1, 2 barres, zones justes, 0 barre native visible). Pour l'essai 1,0 s n° 3, « Quitter Berth » n'était pas trouvé 400 ms après le clic : rien n'a été quitté, l'essai est perdu. | journal | Réussi (19/19) |
| B2 | Journal de B | `quit: clean exit`, `guard: parent exited cleanly`, puis `start: waited…` pour les délais courts ; jamais `still quits` | 19 `clean exit`, 19 `parent exited cleanly`, 15 `waited for the previous Berth to quit`, 0 `still quits`, 19 gardes démarrées | journal | Réussi |
| B3 | Relance sans quitter | Réglages s'ouvre, toujours un seul Berth | Réglages › Apparence s'ouvre ; un seul Berth (34752 et sa garde 20504) | `int2-B-second-launch` | Réussi |
| C1 | Réduire (écran principal, dossier de test c1) | Réduite à 1 s et à 3 s, une autre fenêtre au premier plan | Réduite à 1 s et à 3 s ; premier plan sur une autre fenêtre | `int2-C-main-reduire` | Réussi |
| C2 | Agrandir, puis Restaurer | Agrandie et devant ; le libellé devient « Restaurer » ; Restaurer la remet en normal | Agrandie et au premier plan ; menu : « Réduire, Restaurer, Plein écran… » ; Restaurer la remet en normal | `int2-C-main-agrandir` | Réussi |
| C3 | Plein écran, puis F11 au clavier | F11 atteint l'Explorateur ; la barre de cet écran se masque, puis revient | Fenêtre en `[0,0 3840x2160]`, barre et plaque du dock masquées. Le premier plan est vérifié avant la touche 7A ; après elle, la fenêtre et la barre reviennent | `int2-C-main-pleinecran` | Réussi |
| C4 | Ancrer à gauche, Ancrer à droite | Moitié gauche, moitié droite | Gauche : `[0,40 1920x2035]`. Droite depuis l'état ancré à gauche : la fenêtre revient en normal (c'est le comportement de Win+→). Droite depuis l'état normal : `[1920,40 1920x2035]`. Pas d'assistant d'ancrage au premier plan. | `int2-C-main-ancrer-gauche`, `-droite` | Réussi |
| C5 | Aide › Aide de l'Explorateur | L'aide s'ouvre | Non mesuré : le navigateur par défaut est le Firefox du propriétaire (fermé), et la touche F1 l'aurait lancé sur son profil | — | Non mesuré |
| C6 | Fermer la fenêtre (c2) | La fenêtre de test se ferme | Fermée. Après la fermeture, la barre de Berth garde le premier plan (fg = barre à 1 s) | `int2-C-main-fermer` | Réussi (remarque) |
| C7 | Quitter l'application sur deux dossiers de test (q1, q2) | Seuls les dossiers de test se ferment ; le bureau et la barre survivent | **Faute du banc** : le clic d'activation est tombé sur la fenêtre Chrome du propriétaire, et « Quitter » l'a fermée (voir en tête). Le bureau (Progman) et les barres de l'Explorateur ont survécu. Le comportement voulu sur q2 n'a pas été mesuré. | `int2-C7-main-quitter` | Non mesuré (incident) |
| C8 | Fenêtre : choisir la fenêtre de derrière | Elle passe devant | Non mesuré. « Fenêtre » ne listait que c1 : chaque dossier ouvert tourne ici dans son propre `explorer.exe` (c1 37796, c2 39308, q1 33208, q2 36032 ; shell 41248), et le menu ne liste que les fenêtres du processus actif. « Program Manager » n'apparaît pas. | — | Non mesuré (remarque) |
| C9 | Tout C sur l'écran portrait | Pareil | Non joué (banc arrêté) | — | Non mesuré |

Le reste n'a pas été joué, banc arrêté : les correctifs du dock du lot 3, les vérifications du coordinateur sur le dock, les 14 points du lot 5 et les bases intégrées. Tout cela est **non mesuré**. Seul l'état du dock au repos a été vu : rendu en translucide, coque et plaque alignées avant le scénario A (`int2-base-dock`). La fenêtre du dock fait `[1630,1995 579x165]`, la plaque `[1674,2075 492x73]`.

Défaut connu, signalé par le coordinateur et non confirmé ici : en surface opaque, le dock laisse passer tous les clics, car la vue n'envoie `dock_shell` que sous verre (lot 3, correctif en cours sur feat/lot-3).

## Décompte

- Réussis : 10 (A2, A3, B1, B2, B3, C1, C2, C3, C4, C6)
- Échoués : 3 (A1, A4, A5)
- Non mesurés : 5 lignes de ce tableau (C5, C7, C8, C9 et les vérifications du lot 3), plus les 14 points du lot 5 et les bases intégrées.

## Défauts

1. Lot 2 : après le premier redémarrage d'Explorer, une icône masquée de la zone de notification ne revient pas (12 → 11, stable à 2 min et aux redémarrages suivants). À 5 s, le compte passe brièvement à 14.
2. Lot 3 : après un redémarrage d'Explorer, les tuiles sont replacées comme si la bande du dock n'existait pas (y 1555 → 1595). Le correctif 08a1ceb est fusionné dans `app/events.rs`, mais ne tient pas sur ce banc.
3. Lot 3 : après un redémarrage d'Explorer, la plaque de verre du dock se trouve 73 px au-dessus de la coque (`[1674,2002]` au lieu de `[1674,2075]`).
4. Lot 2 (remarque) : « Fenêtre » ne liste que les fenêtres du processus actif. Or les dossiers de l'Explorateur tournent ici chacun dans leur processus, donc les autres dossiers n'y figurent pas.
5. Lot 2 (remarque) : après « Fermer la fenêtre », le premier plan reste sur la barre de Berth.

## État final

Berth installé en marche (34752 et sa garde 20504). `bt2 mon` : DISPLAY2 en `[0,40 3840x2035]`, DISPLAY1 en `[-2160,48 2160x3792]`. `bt2 taskbars` : masquage automatique True, barres natives masquées. Surface toujours translucide (jamais changée). Presse-papiers intact. Fenêtres de test fermées (c1, c2, q1, q2). **Chrome du propriétaire fermé par le banc, à rouvrir par lui.**
