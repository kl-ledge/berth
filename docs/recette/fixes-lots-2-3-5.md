# Recette des correctifs des lots 2, 3 et 5

Date : 2026-12-07, de 14:20 à 14:35, sur la machine du propriétaire, qui ne s'en servait pas.

Build testé : la release de `integration/fixes` à `d209713`, lancée depuis son dossier de build (`%TEMP%\berth-int-target\release\berth.exe`). Elle contient trois branches fusionnées sur `main` `d7be2f8` :
- `fix/lot-2-tray-restart` (`1624a10`) ;
- `fix/lot-5-explorer` (`9aa2c9a`) ;
- `fix/lot-3-dock-polish` (`68603cf`).

Elle a le même identifiant que le Berth installé, et donc les mêmes réglages. Le Berth installé n'a été ni remplacé ni réinstallé : il a seulement été arrêté pendant le banc.

Machine : la même que pour la recette finale (`final-lots-2-5.md`) :
- `DISPLAY2` à 125 % ;
- `DISPLAY1` en portrait à 150 % ;
- thème de Windows sombre.

Aucune échelle, aucun fond d'écran, aucun thème de Windows changé. Win+D n'a pas été utilisé.

## Sauvegardes, état de départ et remise en état

Sauvegardes, dans `%TEMP%\berth-fixes-bench\` :
- `settings.json` et `usage.json` ;
- le presse-papiers (texte, 70 caractères).

État de départ :
- `bt2 mon` : `DISPLAY2` travail `[0,40 3840x2035]`, `DISPLAY1` travail `[-2160,48 2160x3792]` ;
- `bt2 taskbars` : masquage automatique True, barres natives masquées ;
- premier plan sur une fenêtre du propriétaire (Ledge Desktop) ;
- aucun dossier de l'Explorateur ouvert par le propriétaire.

Bascules :
- Le Berth installé a été arrêté par `taskkill /F /T`, puis `--restore` (code 0), puis le build testé a été lancé.
- À 14:27, le build testé a été relancé de la même façon avec `BERTH_THEME_TRIAL=light`, pour P5.
- À la fin : arrêt, `--restore` (code 0), puis relance du Berth installé, sans variable de thème.

Remise en état vérifiée à la fin :
- `bt2 mon` et `bt2 taskbars` sont identiques au départ ;
- `settings.json` est identique à la sauvegarde (comparaison JSON) ; la matière est sur Translucide ;
- le presse-papiers est remis et vérifié à l'identique ;
- le premier plan est rendu à Ledge Desktop par `SetForegroundWindow`, sans clic ;
- les fenêtres de test sont fermées par `WM_CLOSE` : les deux Edge du banc et mspaint. Le dossier de test s'est fermé au second redémarrage d'Explorer.

## Règles de banc tenues

Fenêtres de test, toutes créées par le banc :
- un Edge à part (`--user-data-dir=%TEMP%\berth-fixes-bench\edge`, pid 18528), avec les pages `bench-click` (blanche) et `bench-black` (noire), posées sur `[0,40 3840x2120]` sous le dock ;
- un mspaint ;
- le dossier « Accueil » ouvert par S14.

Avant chaque clic, touche ou clic droit, `bt2 fg` est contrôlé : le premier plan doit être une de ces fenêtres ou une fenêtre de Berth, sinon l'action est annulée. Le premier plan est donné aux fenêtres de test par `SetForegroundWindow` sous `AttachThreadInput`.

Aucune fenêtre du propriétaire n'a reçu de clic ni de touche. Aucun incident.

Deux redémarrages d'Explorer ont été faits (R15), à 14:22 et à 14:30. Aucun dossier du propriétaire n'était ouvert, donc aucun n'a été perdu.

Une remarque hors de Berth : une bulle « Démarrer » sombre reste affichée près du bord gauche du dock pendant tout le banc. Elle était déjà là avant toute action, et elle n'appartient à aucune fenêtre de Berth ni d'Explorer listée.

## Résultats

| # | Scénario | Attendu | Observé | Verdict | Capture |
|---|---|---|---|---|---|
| T1 | Liste des icônes avant un redémarrage d'Explorer | 12 masquées + 5 épinglées, avec « Bureau à distance » | 12 + 5, avec « Bureau à distance », sans Sonar ni Sécurité Windows | — | `fx-tray-before` |
| T2 | Après le redémarrage d'Explorer (deux fois), comptes à 5 s, 15 s et 2 min | Sonar et Sécurité Windows jamais listés ; même liste qu'avant | Sonar et Sécurité Windows ne sont jamais listés : le défaut de la recette finale (13 au lieu de 12) est corrigé. 5 épinglées tout du long. Masquées : 12 à 5 s, puis **11 à 15 s et à 2 min**, les deux fois. Il manque « Bureau à distance » | **Corrigé en partie** | `fx-tray-after` |
| T3 | Ligne du journal après le redémarrage | Elle nomme les icônes disparues, dont « Bureau à distance » | Une ligne par redémarrage, 5 s après `icons asked for again`. « Bureau à distance » est nommé dans « removed or hidden by their application ». Sonar et Sécurité Windows sont dans « held out, re-added with a callback after a restart ». Deux icônes figurent dans deux listes à la fois : Wallpaper Engine (gone et removed) et Sonar (gone et held out) | Conforme, remarque | journal |
| T4 | « Bureau à distance » dans Windows | Il existe encore pour Windows | `msrdc.exe` (WSLg) tourne. Au démarrage suivant de Berth, il revient dans la liste (12). Il ne la quitte donc qu'après un redémarrage d'Explorer, en répondant à la diffusion de Berth. Cela rejoint l'hypothèse 1 du rapport du correctif (cause 3, non corrigée) | Non corrigé, connu | — |
| S14a | Entrée sur « Explorateur de fichiers », aucun dossier ouvert | Un nouveau dossier, au premier plan | « Accueil : Explorateur de fichiers » s'ouvre au premier plan. Ni le bureau ni la barre | Conforme | `fx-S14-card` |
| S14b | La même chose avec ce dossier ouvert | Un second dossier s'ouvre | **Rien de nouveau** : une seule fenêtre `CabinetWClass` à 3 s et à 6 s, un seul onglet « Accueil », et ce dossier garde le premier plan. Aucune ligne au journal. Le correctif retire bien l'identité de l'Explorateur, mais lancer `shell:AppsFolder\Microsoft.Windows.Explorer` ne fait que ramener le dossier déjà ouvert | **Défaut** | `fx-S14b-typed` |
| P5 | Thème clair forcé (`BERTH_THEME_TRIAL=light`) | Coque, teinte, bulle et menus clairs | Coque claire sur page blanche et sur page noire. Bulle « Microsoft Outlook » claire. Menu du clic droit sur Paint clair : en-tête « Paint », « Sans titre - Paint », « Nouvelle fenêtre », « Garder dans le dock », « Fermer » | Conforme | `fx-P5-light-white`, `-black`, `-pill`, `-menu` |
| L4 | Taille du dock de 100 à 140 % d'un clic sur la glissière | Plaque juste en moins de 1 s | La plaque vaut `[1646,2058 548x89]` dès le premier relevé, environ 0,5 s après le clic, et elle ne bouge plus. Ses bords tombent sur ceux de la coque. Au retour à 100 % : `[1702,2075 437x73]`, comme avant | Conforme | `fx-L4-140` |
| L14 | Loupe sur la première et sur la dernière icône (centre, bord intérieur, bord extérieur) | L'icône sous le pointeur est la plus grande | Explorateur (première) et Edge (dernière) sont les plus grandes au bord extérieur et au centre. Au bord intérieur de l'Explorateur, Ledge est presque aussi grand, ce qui est attendu à mi-chemin entre deux icônes. La bulle nomme toujours l'icône sous le pointeur | Conforme | `fx-L14-*` |
| L7 | Paint non épinglé | La bulle dit « Paint » | Bulle « Paint ». Le bouton s'appelle « Paint » pour l'accessibilité | Conforme | `fx-L7-paint` |
| G1 | Dock en Translucide, thème sombre | Le fond passe à travers | Pixel (110,140) de la plaque : `75,73,69` sur blanc, `47,45,41` sur noir. Mêmes valeurs qu'à la recette finale | Conforme | `fx-dock-transl-white`, `-black` |
| G2 | Dock en Verre liquide, thème sombre | Le fond passe à travers | Même pixel : `53,51,48` sur blanc, `44,42,39` sur noir (52/43 à la recette finale) | Conforme | `fx-dock-liquid-white`, `-black` |

## Défaut trouvé en chemin, déjà présent avant ces correctifs

| # | Scénario | Observé | Capture |
|---|---|---|---|
| R1 | Panneau de recherche en Translucide | La fenêtre a la taille de la carte seule (`[1520,488 800x…]`), mais la carte s'affiche avec la marge de 30 px du mode opaque. On voit donc un cadre givré gris à gauche et en haut, et la carte est coupée à droite et en bas. Le cas se produit à la première ouverture comme aux suivantes, en sombre comme en clair, avec le build testé, et aussi avec le Berth installé (`abc576a`) relancé à la fin du banc. Il ne vient donc pas de ces trois correctifs. À la recette finale (13:30), le même panneau était juste (`fin-S1-transl-white`). Depuis, il y a eu cinq redémarrages d'Explorer. Selon `SearchWindow.tsx`, la vue n'a pas reçu l'indication `data-glass` (verre actif), alors que Rust a dimensionné la fenêtre pour le verre. Cause non cherchée | `fx-search-fresh`, `fx-search-second`, `fx-search-installed-1` |

## Bilan

- 12 lignes. Conformes : T1, T3, S14a, P5, L4, L14, L7, G1, G2. Corrigée en partie : T2. Défaut : S14b. Connue et non corrigée : T4.
- Défaut repéré en plus, sans lien avec ces correctifs : R1, le panneau de recherche avec un cadre givré et une carte coupée.

Non mesuré :
- le contraste de la bulle en clair ;
- la glissière par pas au clavier, et de 85 à 150 % ;
- le rechargement de la vue du dock ;
- le glisser pour réordonner ;
- un troisième redémarrage d'Explorer ;
- le menu natif de la zone de notification de « Bureau à distance » dans la barre native après `--restore`.
