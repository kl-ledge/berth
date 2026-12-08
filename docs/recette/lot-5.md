# Recette du lot 5 : recherche

Date : 2026-12-07, de 09:37 à 09:58, sur la machine du propriétaire. Scénarios joués par la session Nova, dans son banc d'intégration, pour la session du lot 5 (Lu). Les permissions de la session Lu ne lui laissaient pas arrêter le Berth installé.

Machine :
- Windows 26H2, build 26300, thème sombre.
- Écran principal `DISPLAY2` : 3840 × 2160 à 125 %, à l'origine.
- Écran portrait `DISPLAY1` : 2160 × 3840 à 150 %, à x = −2160.
- Aucune mise à l'échelle n'a été changée.

## Build recetté

- **La release installée de la branche d'intégration `integration/lots-2-5`** : `C:\Users\Desan\AppData\Local\Berth\berth.exe`.
  - Elle réunit les lots 2 à 5. Dans cette intégration, le schéma de réglages du lot 5 est en v4 (le lot 3 garde la v3).
  - Ce n'est pas un build de debug de `feat/lot-5` seule.
- Le Berth installé n'a pas été arrêté pour ces scénarios ; seul le scénario 10 l'a été, au banc d'intégration.
- Le correctif de sélection trouvé à cette recette (scénario 7) est venu après. Il n'a pas été rejoué sur Windows ; ses tests de vue le couvrent.

Méthode :
- Saisie par `SendInput` en Unicode : le clavier est en AZERTY, et les chiffres passent ainsi sans Maj.
- Premier plan lu par `bt fg` avant chaque touche. Aucune touche ni aucun clic n'a été envoyé à une fenêtre du propriétaire.
- Presse-papiers : celui du propriétaire (texte, 43 caractères) sauvé avant le scénario 6, lu seulement par `Get-Clipboard`, remis après et vérifié octet par octet.
- Tremblement de la carte : 1 800 captures d'une bande de 400 × 120 px au coin haut gauche de la carte, sur 8,1 s, pendant la frappe de « chr », effacement, « alc », « wifi », « programmes » (de 0 à 10 lignes).
  - Sur chaque capture, le premier pixel de l'intérieur de la carte (luminance 40 ± 4 sur 3 px de suite) est cherché le long d'une colonne et d'une ligne.

Captures : `captures/lot-5/`.

## Résultats

16 lignes :
- 12 réussies, dont 2 avec remarque : lignes 7 (défaut corrigé depuis) et 8 (Échap) ;
- 2 jouées en partie, sans la touche Entrée : lignes 3 et 5 ;
- 1 non mesurée : ligne 9b ;
- 1 jouée au banc d'intégration : ligne 10 ;
- 0 échec.

| # | Scénario | Attendu | Observé | Capture |
|---|---|---|---|---|
| 1 | Alt+Espace, pointeur sur le principal | Panneau centré, carte au tiers haut | Fenêtre `[1490,458 860x484]`, centre x = 1920 ; carte à y = 488 | `a1-main-empty-card.png` |
| 1b | Tremblement sur le principal (125 %) | Carte immobile quand le nombre de lignes change | Bords haut et gauche au même pixel sur les 1 800 images (`top=12 left=12`) ; la fenêtre ne grandit que vers le bas (484 → 839 → 889 → 404…) | — (mesure) |
| 2 | Alt+Espace, pointeur sur le portrait | Panneau sur le portrait, à 150 % | Fenêtre `[-1596,846 1032x579]` (860 × 1,2), centre x = −1080 | `a2-portrait-empty-card.png` |
| 2b | Tremblement sur le portrait (150 %) | Comme 1b | `top=13 left=13` sur les 1 800 images, aucun écart d'un pixel | `a2-portrait-programmes-card.png` |
| 3 | « chr » | Chrome en meilleur résultat ; Entrée le met devant | « Google Chrome » en meilleur résultat. **Entrée non jouée** : le Chrome ouvert est celui du propriétaire | `a1-main-chr-card.png` |
| 3/5 | « programmes » | « Applications installées » avant « Applications au démarrage » | Meilleur résultat « Applications installées », puis Réglages › « Applications au démarrage », puis Web ; de même sur le portrait | `a35-programmes-card.png` |
| 4 | Clic sur l'Explorateur de test (`%TEMP%`), panneau ouvert ; puis Échap | Panneau fermé, l'Explorateur garde le premier plan ; Échap rend le premier plan | Panneau caché, `fg` = Explorateur de test ; rouvert puis Échap : `fg` = Explorateur de test | — (`bt fg`) |
| 5 | « wifi » | Page Wi-Fi en tête ; Entrée l'ouvre | « Wi-Fi » (Réglages) en meilleur résultat. **Entrée non jouée** : elle aurait fait changer de page la fenêtre Paramètres du propriétaire | `a8-from-menu-card.png` |
| 6 | « 12*7 », Entrée | Presse-papiers = « 84 », premier plan rendu | Ligne « = 84 » en meilleur résultat ; `Get-Clipboard` = `84` ; `fg` = la fenêtre d'avant. C'est le seul écrasement du presse-papiers, et il a été remis | `a6-calc-card.png` |
| 6b | « 1234567891*11 » ; « 2024-12-07 » | « = 13580246801 » ; pas de ligne de calcul pour la date | « = 13580246801 » ; la date ne donne que « Rechercher « 2024-12-07 » sur le web » | `a6b-bigmul-card.png`, `a6b-date-card.png` |
| 7 | Fichier de l'index (« full-chromium-versions ») | Groupe Fichiers en moins de 2 s ; Ctrl+Entrée ouvre le dossier, fichier sélectionné | Groupe Fichiers présent sur la capture faite 1,5 s après la frappe. Après ↑, Ctrl+Entrée ouvre le dossier dans l'Explorateur, `full-chromium-versions.json` sélectionné ; fenêtre fermée. **Défaut** : la sélection restait sur la ligne Web quand les fichiers arrivaient, et Entrée y aurait lancé une recherche web. Corrigé depuis (voir plus bas) | `a7-files-card.png` |
| 8 | « Rechercher » du menu Berth | Panneau devant, avec le clavier | `fg` = panneau, « wifi » tapé s'y inscrit. **Remarque** : Échap rend le premier plan à la barre du principal, pas à la fenêtre d'avant le menu | `a8-menu-crop.png`, `a8-from-menu-card.png` |
| 9 | Réglages › Général, interrupteur | Coupé : Alt+Espace ne fait rien ; remis : il marche | Coupé : `searchHotkey: false` dans le fichier ; Alt+Espace sur l'Explorateur de test ouvre le menu système de Windows, le panneau reste caché. Remis : `searchHotkey: true`, Alt+Espace ouvre le panneau ; Échap rend le premier plan à Réglages. Laissé allumé | `a9-off.png`, `a9-on.png`, `a9-on-altspace-card.png` |
| 9b | Sonde `--hotkey` lancée avant Berth | Légende « Alt+Espace est déjà utilisé par une autre application. » | **Non mesuré** : pas de build de debug ni de sonde dans ce banc. La légende est vérifiée par un test de vue et un rendu (`tools/render/settings.cjs`, variante « taken ») | — |
| 10 | Arrêt, `--restore`, état de référence | `bt mon` et `bt taskbars` à l'état de référence | Joué au banc d'intégration : `taskkill /F`, la garde rend la barre native ; la relance retrouve l'état de référence | voir `integration-lots-2-5.md` (branche d'intégration) |

## Défaut corrigé après la recette

Ligne 7 : la première réponse, sans fichiers, ne contient que la ligne Web, et la sélection s'y pose. Quand les fichiers arrivent au-dessus, la sélection restait sur Web.
- Correctif : quand les fichiers arrivent, la sélection revient sur la première ligne si l'utilisateur ne l'a pas déplacée depuis sa dernière frappe.
- Avec un meilleur résultat, cela ne change rien à l'écran (un fichier n'est jamais meilleur résultat). Une sélection déplacée par ↑, ↓ ou le pointeur reste où elle est.
- Spec amendée dans ce sens.
- Non rejoué sur Windows.

## Autres constats

- Journal : trois `search: files: berth-files did not answer within 2000 ms` pendant des frappes rapides. Les requêtes suivantes ont eu leurs fichiers, et la panne n'a laissé qu'une ligne de journal, comme prévu.
- « Ankama Launcher » paraît deux fois dans Applications pour « chr » : deux raccourcis du dossier Applications, sans dédoublonnage. Laissé au lot suivant.
- Échap après une ouverture depuis le menu Berth (ligne 8) rend le premier plan à la barre : le clic sur le menu l'a donné à la barre, et le panneau ne retient pas les fenêtres de Berth. Limite connue, laissée au lot suivant.

## Non mesuré

- Entrée sur Chrome (3) et sur Wi-Fi (5) : ces fenêtres sont au propriétaire.
- Ouverture d'une application par `shell:AppsFolder` pour un identifiant d'application du Store et pour un raccourci classique.
- Sonde `--hotkey` (9b).
- Alt+Espace en plein écran exclusif.
- Service Windows Search arrêté.
- Changement d'échelle à chaud.
- Le build de debug de `feat/lot-5` seul : la recette porte sur la release de l'intégration.
