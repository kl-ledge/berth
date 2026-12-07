# Recette du lot 4 : le centre de contrôle

Date : 2026-12-07, entre 09:26 et 09:36, sur la machine du propriétaire, banc donné par Nova.

Machine :
- Windows 26H2, thème sombre.
- Écran principal (`DISPLAY2`) : 3840 × 2160 à 125 %, à l'origine.
- Écran portrait (`DISPLAY1`) : 2160 × 3840 à 150 %, à x = −2160.
- Deux écrans « Generic PnP Monitor » qui acceptent DDC/CI ; dix sorties audio actives ; Bluetooth allumé ; réseau par câble.

Commandes au banc :
- `tools/win-test/bt` ;
- la sonde `cargo run -p berth-shell --example probe -- --status | --control`, en lecture seule ;
- une fenêtre sans bordure à nous, posée sur tout l'écran principal pendant 8 s, pour jouer le plein écran.

Précautions prises :
- Un clic ne vise qu'une fenêtre de Berth, la barre vide ou une fenêtre de test à nous : l'Explorateur sur `%TEMP%\berth-lot4-bench\fenetre-test` et la fenêtre plein écran.
- Une touche n'est envoyée qu'après `bt fg`, quand le premier plan est à Berth.
- Exception : un clic « dehors », placé au milieu de l'écran principal, est tombé sur une fenêtre de Ledge Desktop au lieu de la fenêtre de test. Il n'a eu aucun effet visible. Les clics « dehors » suivants ont été faits sur la barre vide.

Avant le banc :
- Berth installé (l'intégration des lots 2 à 5) arrêté, puis `--restore`.
- Réglages du build de debug sauvegardés (`settings.json`, sha256 `de0b8840…`).
- Valeurs relevées :

  | Réglage | Valeur |
  |---|---|
  | Volume | 100, son actif |
  | Sortie par défaut | SteelSeries Sonar - Gaming |
  | Thème | sombre |
  | Ne pas déranger | profil 0 |
  | Luminosité | 100 (principal) et 60 (portrait) |

Après le banc :
- Build de debug arrêté (`berth-win stop`, puis `--restore`).
- Réglages de debug remis à l'identique (même sha256).
- Berth installé relancé ; son `settings.json` n'a pas été touché.
- État de référence retrouvé : `bt mon` donne les zones de travail `[0,40 3840x2035]` et `[-2160,48 2160x3792]`, et le masquage automatique est actif.
- Les valeurs du tableau sont revenues, relues par la sonde.
- Fenêtre de test fermée.

## Build recetté

Build de debug du banc (identité `dev.berth.app.dev`) construit depuis `3e21374` : branche feat/lot-4 rebasée sur feat/lot-2 `8f3a655`, surfaces comprises.

## Résultats

12 lignes :
- 11 réussies, dont 2 avec remarque (lignes 2 et 4) ;
- 1 non mesurée (ligne 12, retour en arrière du curseur après un glissé rapide).

Captures : `captures/lot-4/`. Ce sont des découpes du panneau et de la barre. Les en-têtes de page des Paramètres sont réduits au fil d'Ariane : une première capture qui montrait le compte du propriétaire a été supprimée. Les rendus réels, comparés à la maquette à la tâche 8, sont dans le même dossier (`render-*.png`).

| # | Scénario | Attendu | Observé | Capture |
|---|---|---|---|---|
| 1 | Clic sur le groupe d'état, sur chaque écran | Panneau à droite sous la barre ; la fenêtre de la barre grandit de 560 px logiques | Principal : fenêtre `[0,0 3840x740]`. Portrait : `[-2160,0 2160x888]`. Panneau sous le groupe d'état sur les deux écrans | `l4-01-cc-primary.png`, `l4-10-cc-portrait.png` |
| 2 | Échap, clic dehors, second clic | Le panneau se replie et le premier plan revient à la fenêtre d'avant | Les trois gestes replient la fenêtre à `3840x40`. Le premier plan revient à la fenêtre d'avant (Ledge Desktop : Windows a refusé de donner le premier plan à la fenêtre de test). **Remarque** : une fois, un clic qui rouvrait le panneau juste après sa fermeture n'a rien ouvert ; les essais suivants ont tous ouvert | preuve : `bt wins`, `bt fg` |
| 3 | Curseur de volume | La valeur écrite est celle du système | Flèche gauche : 99 relu par la sonde. Flèche droite : 100 relu | `l4-03-volume-99.png`, `l4-03-volume-100.png` |
| 4 | Sortie audio : une autre, puis retour | Windows change de sortie par défaut, la liste suit | Gaming → Chat : la sonde lit Chat par défaut, la pastille suit. Chat → Gaming : relu. **Remarque** : la barre de défilement de la liste (10 sorties) est dessinée par WebView2 avec ses flèches ; le style fin n'y prend pas | `l4-04-outputs.png`, `l4-04-output-chat.png`, `l4-04-outputs-after.png`, `l4-04-output-back.png` |
| 5 | Mélangeur de volume, Paramètres du son | La page s'ouvre au premier plan, le panneau se replie | `bt fg` donne la fenêtre des Paramètres dans les deux cas, sur « Système › Son › Mélangeur de volume » puis sur « Système › Son ». Le défaut de la revue finale (page ouverte derrière) ne se reproduit pas. La fenêtre des Paramètres était déjà ouverte avant le banc : laissée ouverte | `l4-05-mixer.png`, `l4-05-sound.png` |
| 6 | Mode sombre | Barre et panneau changent de thème, retour | Clair : registre `AppsUseLightTheme=1`, `SystemUsesLightTheme=1`, barre et panneau en clair. Retour : 0 et 0, sombre | `l4-06-light.png`, `l4-06-dark-back.png` |
| 7 | Ne pas déranger | La pastille ouvre la page Notifications ; état lu | Page « Système › Notifications » au premier plan. La pastille affiche « Désactivé », ce qui correspond au profil 0 lu par WNF | `l4-07-notifications.png` |
| 8 | Bluetooth | État lu ; aucune bascule (appareils du propriétaire) | La pastille affiche « Activé », ce qui correspond à la radio `On` lue par la sonde. Bascule non faite, comme prévu | `l4-01-cc-primary.png` |
| 9 | Luminosité de chaque écran | Valeur lue par écran ; écriture puis retour | Le curseur montre 100 sur le principal et 60 sur le portrait. Principal : 100 → 99 → 100, relu en DDC/CI. Portrait : 60 → 59 → 60, relu. « Indisponible » n'a pas pu être observé (les deux écrans acceptent DDC/CI) : vu sur le rendu seulement | `l4-09-brightness-99.png`, `l4-09-brightness-100.png`, `render-cc-unsupported-dark.png` |
| 10 | Barre à 150 % | Panneau en place, contenu dans la fenêtre agrandie | Portrait à 150 % : fenêtre 2160 × 888, panneau entier, marge en bas | `l4-10-cc-portrait.png` |
| 11 | Plein écran pendant que le panneau est ouvert | Le panneau se replie, la barre de cet écran se masque | Fenêtre plein écran sur le principal : fenêtre de la barre à `3840x40`, cachée ; barre du portrait en place ; tout revient après 8 s | preuve : `bt wins` |
| 12 | Glissé rapide du curseur de luminosité | Le pouce ne revient pas en arrière au relâchement | Non mesuré : un glissé rapide aurait fait varier fortement la luminosité de l'écran du propriétaire. Couvert par les tests de vue et du fil de luminosité | — |

## Constats

- Le panneau tient sa promesse de la maquette sur les deux écrans, aux échelles 125 % et 150 %.
- Écrire la sortie par défaut avec `IPolicyConfig` depuis le fil d'état (MTA) marche sur cette machine (Windows 26H2).
- Une lecture ou une écriture DDC/CI prend environ 60 ms.
- La pastille Bluetooth lit l'état sans rien demander : l'accès aux radios est accordé (`Allowed`) sans invite.
- Une page des Paramètres ouverte depuis le panneau arrive au premier plan quand le panneau se replie sans rendre la main à la fenêtre d'avant (correction de la revue finale).

## Non vérifié

- La pastille « Indisponible » sur un vrai écran sans DDC/CI.
- La bascule Bluetooth et le refus d'écriture.
- Ne pas déranger réellement activé : il faudrait changer le réglage du propriétaire.
- Le retour en arrière du curseur après un glissé rapide (ligne 12).
- Les surfaces translucide et verre liquide sur Windows : le banc a tourné avec les réglages de debug. Ce sont les rendus qui les couvrent.
- Le Réseau ouvrant `ms-settings:network` : même mécanisme que la ligne 7, non rejoué.
- Plein écran exclusif, veille, verrouillage, écran débranché.
