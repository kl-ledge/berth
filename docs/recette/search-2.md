# Recette des correctifs de recherche (fix/lot-5-search-2)

Date : 2026-12-07, de 14:50 à 14:53, sur la machine du propriétaire, avec son accord (« Tu as mon go vasy »). Il était présent : le banc a été court, et seules ses propres fenêtres de test ont été touchées.

Build : la release de `integration/search-2` à `9d0efa5` (`C:\Users\Desan\AppData\Local\Temp\berth-int-target\release\berth.exe`), lancée depuis son dossier de build. Barrière verte avant le banc. Le Berth installé (`main` à `5c30ee2`) a seulement été arrêté pendant le banc : il n'a été ni remplacé ni réinstallé.

Machine : la même que dans `fixes-lots-2-3-5.md`. Aucune échelle, aucun fond d'écran, aucun thème de Windows changé. Win+D n'a pas été utilisé, et Explorer n'a pas été redémarré.

## Sauvegardes, état de départ et remise en état

Sauvegardes, dans `%TEMP%\berth-search2-bench\` :
- `settings.json` (surface translucide, `searchHotkey` activé) ;
- `clipboard.txt`, le presse-papiers du propriétaire (texte, 70 caractères).

État de départ :
- `bt2 mon` : DISPLAY2 travail `[0,40 3840x2035]`, DISPLAY1 travail `[-2160,48 2160x3792]` ;
- `bt2 taskbars` : masquage automatique True, barres natives masquées ;
- aucune fenêtre de dossier visible. Une seule fenêtre `CabinetWClass` existait, cachée : la fenêtre « Accueil » que l'Explorateur prépare d'avance.

Lancements :
1. arrêt du Berth installé (et de sa garde), `--restore` (code 0), puis lancement du build testé (14:50) ;
2. second démarrage : arrêt du build testé, `--restore` (code 0), relance (14:52) ;
3. fin : arrêt du build testé, `--restore` (code 0), relance du Berth installé (14:53).

À la fin :
- les écrans, le masquage automatique, les barres natives masquées et les tuiles (y = 1595) sont comme au départ ;
- `settings.json` est identique à la sauvegarde, octet pour octet. La surface est restée sur Translucide pendant tout le banc ;
- le presse-papiers est remis, et vérifié identique ;
- le premier plan est revenu de lui-même à Ledge Desktop.

## Règles de banc tenues

Fenêtres de test, toutes créées par le banc :
- un Edge à part (`--user-data-dir=%TEMP%\berth-search2-bench\edge`, pid 31400), sur la page `bench-white`, posée sur `[0,40 3840x2120]` ;
- le dossier de test `f1`, ouvert par `explorer.exe /separate` ;
- les dossiers « Accueil » ouverts par S14b et S14a.

Avant chaque touche, `bt2 fg` est contrôlé : le premier plan doit être une de ces fenêtres ou le panneau de recherche de Berth, sinon l'action est annulée. Le premier plan est donné aux fenêtres de test par `SetForegroundWindow` sous `AttachThreadInput`. Les fenêtres de test sont fermées par `WM_CLOSE`. Aucun clic n'a été fait.

Aucune fenêtre du propriétaire n'a reçu de touche ni de clic. Aucun incident.

Le panneau de recherche s'ouvre sur l'écran portrait (`[-1560,882 960x507]`, à 150 %), devant Ledge Desktop : c'est là qu'il a été capturé.

## Résultats

| # | Scénario | Attendu | Observé | Verdict | Capture |
|---|---|---|---|---|---|
| R1a | Premier démarrage, surface Translucide déjà choisie, Alt+Espace | La carte remplit la fenêtre : pas de cadre givré à gauche ni en haut, pas de coupe à droite ni en bas | La bordure arrondie de la carte suit exactement les bords de la fenêtre `[-1560,882 960x507]`. Pas de cadre givré, pas de coupe. Même rendu que la recette finale (`fin-S1-transl-white`) | Conforme | `s2-R1-start1` |
| R1b | Même démarrage, panneau fermé par Échap puis rouvert | Idem | Identique | Conforme | `s2-R1-reopen` |
| R1c | Second démarrage (arrêt, `--restore`, relance), Alt+Espace | Idem | Identique | Conforme | `s2-R1-start2` |
| S14b | Dossier de test `f1` ouvert et au premier plan ; « explo » tapé, Entrée | Une nouvelle fenêtre de dossier s'ouvre | « Explorateur de fichiers » est le meilleur résultat. Après Entrée, les fenêtres de dossier visibles passent de 1 (`f1`) à 2 : un nouveau dossier « Accueil » s'ouvre au premier plan. L'Explorateur montre la fenêtre qu'il avait préparée, puis en prépare une autre, cachée | Conforme (corrigé) | `s2-S14b-typed`, `s2-S14b-after` |
| S14a | Aucun dossier ouvert ; « explo », Entrée | Un dossier s'ouvre au premier plan | Un dossier « Accueil » visible, au premier plan | Conforme | — |

## Bilan

- 5 lignes, toutes conformes. Le défaut R1 de `fixes-lots-2-3-5.md` (cadre givré, carte coupée) n'apparaît plus sur deux démarrages. Le défaut S14b est corrigé.

Non mesuré :
- le panneau en Verre liquide : changer de surface demandait de passer par les réglages, et le banc devait rester court ;
- le panneau sur l'écran principal, sur fond blanc ;
- un troisième démarrage. La cause de R1 est une course au démarrage : deux démarrages sans défaut la rendent peu probable, sans la prouver absente ;
- le panneau après un redémarrage d'Explorer.

## Banc du 2026-12-08 : points restants (issue #11)

Date : 2026-12-08, de 16:44 à 16:51, sur la machine du propriétaire, juste après le banc de l'issue #10 (`dock-accent.md`). Même build et même mise en place : `main` à `4746c5d` en release (`berth-target-c2`), le Berth installé arrêté par son pid, `--restore` à chaque arrêt. Thème sombre.

Fenêtre de test : `berth-bench-11`, un formulaire WinForms blanc créé par le banc, maximisé sur l'écran principal (`[0,40 3840x2120]`, hwnd `0x9509e0`). Le panneau s'ouvre sur l'écran qui est sous le pointeur : le pointeur était posé sur la fenêtre blanche, ou au bas du portrait pour l'écran portrait.

Avant chaque Alt+Espace, `bt fg` devait rendre `berth-bench-11` ; avant chaque Échap, le panneau de Berth. Sinon le script s'arrêtait. Une fois, Échap a été envoyé quelques secondes après un `bt fg` qui montrait le panneau, sans nouvelle vérification juste avant. Échap a toujours rendu le premier plan à `berth-bench-11`. Aucun résultat n'a été ouvert, et `usage.json` n'a pas changé.

Mesure : les pixels à 3 px à l'intérieur de chaque bord de la fenêtre du panneau (gauche, haut, droite, bas), puis à 3 px à l'extérieur. Un cadre givré ou une carte coupée change les pixels intérieurs d'un bord.

| # | Scénario | Observé | Verdict | Capture |
|---|---|---|---|---|
| R1d | 6 démarrages en Translucide (3e à 8e, en comptant les deux du 2026-12-07), panneau sur l'écran principal, sur fond blanc ; à chaque démarrage, Alt+Espace, puis Échap et réouverture | Fenêtre `[1520,506 800x424]` à chaque fois. Les 12 ouvertures donnent les mêmes pixels : carte 51,49,44 sur les quatre bords intérieurs, ombre au-dehors. Pas de cadre givré, pas de coupe | Conforme | `s2-R1-start6-primary` |
| R1e | 3 démarrages de plus (9e à 11e), panneau sur l'écran portrait, à 150 % | Fenêtre `[-1560,882 960x507]`, comme le 2026-12-07. Les 6 ouvertures donnent la carte (44 à 46) sur les quatre bords intérieurs | Conforme | — (le fond du portrait est celui du propriétaire) |
| L1 | Verre liquide (surface changée dans `settings.json`, Berth arrêté), écran principal, fond blanc, ouverture puis réouverture | La carte remplit la fenêtre `[1520,506 800x424]` : 44 à gauche, 31 à 34 sur les autres bords, ombre au-dehors | Conforme | `s2-liquid-primary` |
| L2 | Verre liquide, écran portrait | La carte remplit la fenêtre `[-1560,882 960x507]` | Conforme | — |
| P1 | Translucide, écran principal, fond blanc | Le panneau est bien placé et rempli (R1d). **La ligne sélectionnée ne se voit pas** : 53,49,45 contre 51,49,44 pour la carte. En Verre liquide, sur le même fond : 53 contre 33 | Défaut : #34 | `s2-R1-start6-primary` |

Bilan : 11 démarrages sans le défaut R1, sur les deux écrans, dont 9 sur ce banc. Comme c'est une course, ce n'est pas une preuve qu'elle a disparu, mais ce n'est plus un cas sur deux.

Non mesuré :
- le panneau après un redémarrage d'Explorer : exclu de ce banc par la consigne du propriétaire ;
- le thème clair.

Remise en état : surface remise sur Translucide (en recopiant la sauvegarde de `settings.json`), build arrêté, `--restore` (code 0), Berth installé relancé. `settings.json` et `usage.json` sont identiques à la sauvegarde du début (sha256). Fenêtre de test fermée par `WM_CLOSE`. Le premier plan est rendu à la fenêtre qui l'avait.

À faire par le propriétaire :
- le panneau après un redémarrage d'Explorer, sans dossier ouvert ;
- trancher #34 (le fond de la ligne sélectionnée en Translucide).
