# Berth — batterie en pied du panneau et bulle d'état au survol

Date : 2026-12-17 · État : maquette validée par le propriétaire le 2026-12-17.

Maquette : [`docs/mockups/berth-status-hover.html`](../../mockups/berth-status-hover.html) (clair et sombre, interactive).

Remplace la variante A de [`2026-12-17-battery-panel-design.md`](2026-12-17-battery-panel-design.md), livrée le matin même (#110) : les données et le texte de l'état décrits là restent valables, seule la forme change.

## Intention

1. Le module « Batterie » prend trop de place dans le centre de contrôle. Le propriétaire préfère la variante B : une ligne discrète en pied du panneau.
2. Le bouton d'état de la barre montre trois pictogrammes (son, réseau, batterie) sans leur valeur. Le propriétaire veut la lire sans ouvrir le centre de contrôle : le pointeur posé sur un pictogramme ouvre une bulle qui la donne. Pour le réseau, ce qu'il veut voir, c'est le débit, comme le widget Réseau.

## Objectifs

- La batterie en une ligne de 32 px en bas du centre de contrôle.
- Une bulle au style de Berth sous le pictogramme survolé, à jour chaque seconde tant qu'elle est ouverte.
- Ne rien changer à ce que fait un clic sur le bouton d'état.

## Non-objectifs

- Une bulle pour les autres éléments de la barre (horloge, widgets, zone de notification).
- Une bulle au clavier ou au focus : le nom accessible du bouton dit déjà le volume, le réseau et la batterie.
- Cliquer dans la bulle, ou y voir une courbe de débit.

## Anti-objectifs

- La bulle s'active ou prend le focus : échec, même si elle s'affiche bien.
- Mesurer le débit en permanence quand ni la bulle ni un widget Réseau ne le demandent.
- Afficher un débit resté d'une mesure arrêtée (une valeur figée d'avant une pause de la source).

## Comportement

### Pied « Batterie »

- Sous Luminosité, à la place du module : l'icône de batterie (22 × 12, remplie à la charge, éclair quand le chargeur est branché, remplissage corail quand l'état est « faible »), le pourcentage (500), l'état (12 px, encre secondaire, corail quand faible), puis à droite une roue dentée de 32 × 32.
- La roue dentée est un bouton nommé « Options d'alimentation » : il ouvre `ms-settings:powersleep` et ferme le panneau avec `"page"`, comme le lien d'aujourd'hui.
- Le texte de l'état reste celui de `batteryNote` (spec du matin). Sans batterie : pas de pied.
- La jauge `role="meter"` disparaît avec le module ; le pourcentage et l'état restent lisibles par un lecteur d'écran (le pied n'est pas `aria-hidden`).

### Bulle d'état

- **Déclenchement** : le pointeur reste 400 ms sur le pictogramme du son, du réseau ou de la batterie. Glisser d'un pictogramme à son voisin change la bulle tout de suite, sans nouveau délai. La bulle se ferme 250 ms après que le pointeur a quitté les trois pictogrammes. Un appui sur le bouton d'état la ferme tout de suite (le clic ouvre le centre de contrôle comme aujourd'hui) et met fin au survol : elle ne revient qu'après que le pointeur a quitté les pictogrammes et y est revenu, même si le panneau s'est refermé entre-temps. Elle ne s'ouvre pas tant que la fenêtre des panneaux de la barre montre quelque chose (menu, centre de contrôle, horloge, zone de notification, édition de la barre), quelle que soit la barre. *(Choix de l'auteur de la spec.)*
- **Place** : centrée sur le pictogramme survolé, 6 px sous le bas de la barre, gardée à 8 px des bords de l'écran de cette barre.
- **Fenêtre** : elle ne s'active jamais et ne prend jamais le focus : la fenêtre active le reste. Elle est au premier plan de l'ordre d'affichage, comme les aperçus du dock, et couvre donc une fenêtre agrandie sous la barre. Pas de bouton dans la barre des tâches ni d'entrée Alt+Tab. Même matière que les panneaux (`.berth-panel`, verre compris).
- **Contenu**, deux lignes, chiffres tabulaires :

| Pictogramme | Ligne 1 | Ligne 2 |
|---|---|---|
| Son | « Volume 30 % », ou « Son coupé » | le nom de la sortie en cours ; pas de ligne sans sortie |
| Réseau, Wi-Fi | « Wi-Fi · {nom} », « Wi-Fi » sans nom | « ↓ 12,4 Mo/s  ↑ 310,0 Ko/s » (format du widget Réseau) ; « … » jusqu'à la première mesure faite après l'ouverture |
| Réseau, câble | le nom de la connexion que `berth_shell::connection_name()` donne (le nom du profil, comme « Réseau 2 »), « Par câble » sans nom | les débits, comme pour le Wi-Fi |
| Réseau, inconnu | « Réseau inconnu » | les débits |
| Réseau, hors ligne | « Hors ligne » | « Aucune connexion » |
| Batterie | « Batterie 72 % » | le texte de `batteryNote`, en corail quand il est faible |

- La bulle suit l'instantané : le volume, la batterie ou le réseau qui changent pendant qu'elle est ouverte changent la bulle, et sa largeur avec.

## Données

- Son, batterie et type de réseau : déjà dans `StatusView`.
- Débits et nom de la connexion : la source `network` (`apps/berth/src-tauri/src/sources/network.rs`) les mesure chaque seconde, mais seulement quand `Core::wants("network")` est vrai (un widget Réseau posé). Il devient vrai aussi pendant que la bulle montre le réseau.
- Fraîcheur *(choix de l'auteur de la spec)* : quand la source cesse de mesurer, elle retire sa donnée de l'instantané ; quand elle reprend, la première valeur publiée est une vraie mesure de la seconde écoulée. La bulle montre donc « … » tant qu'il n'y a pas de donnée réseau, et la valeur en cours dès qu'il y en a une, même si un widget Réseau la mesurait déjà avant l'ouverture : pas d'horodatage à comparer.
- Le nom de la connexion arrive avec la première mesure (jusqu'à environ 2 s sans widget Réseau) : d'ici là, la ligne 1 dit « Wi-Fi » ou « Par câble », puis la bulle s'élargit une fois. Accepté pour ne pas toucher `StatusView` ; le constructeur peut faire démarrer la source plus vite à la demande de la bulle s'il le juge utile.

## Approches

- **A. Infobulle native de Windows** (`title`) : presque rien à faire, mais le texte est figé à l'ouverture (le débit ne bouge pas) et l'infobulle a le style de Windows.
- **B. Bulle Berth dans une fenêtre sans activation (retenue par le propriétaire)** : style de Berth, mise à jour chaque seconde, même délai que les aperçus du dock. Contrepartie : une fenêtre à placer et à montrer depuis Rust, et une source réseau qui doit aussi mesurer pour la bulle.

Le propriétaire a choisi B le 2026-12-17.

## Construction (choix de l'auteur de la spec, à corriger au besoin)

- **Une fenêtre dédiée `status-tip`**, construite comme celle des aperçus (`preview/window.rs` : possédée par le propriétaire caché des barres, `WS_EX_NOACTIVATE`, cachée puis réutilisée), plutôt que la fenêtre des aperçus elle-même. Raison : `preview.rs` est bâti autour des applications du dock et des miniatures DWM (`AppKey`, sessions, images) ; y faire entrer un second contenu mêlerait deux suivis de survol dans un même état. Une WebView de plus est le prix.
- **La décision « quand ouvrir, changer, fermer »** est pure et vit dans `berth-core::bar`, testée sur Linux, comme `berth_core::dock::PreviewTracker` (dont elle reprend les délais `PREVIEW_OPEN_MS` et `PREVIEW_LEAVE_MS`) : survol d'un pictogramme, sortie, appui, panneau ouvert, temps qui passe.
- **La barre rapporte le survol** comme le dock rapporte le sien (`dock_hover`) : une commande avec le pictogramme (`volume`, `network`, `battery`) ou rien, et le centre du pictogramme en pixels logiques, horodatée par la vue. Une commande de plus veut dire : `commands.rs`, `build.rs`, une capability (celle des barres), `intents` dans `ipc.ts`.
- **La vue de la bulle** rend l'instantané (`useSnapshot`) : Rust lui dit seulement quel pictogramme montrer ; les textes sont calculés côté TypeScript, à côté de `labels.ts` et `battery.ts`, et réutilisent `formatRate` du widget Réseau. Elle mesure sa carte et Rust place la fenêtre, comme pour les aperçus.
- **Le pied batterie** remplace `BatteryModule` dans `ControlCenter.tsx` ; le CSS du module et de la jauge part de `control.css`.

## Vérification

- `berth-core` : tests du suivi de la bulle (délais, voisin, sortie, appui, panneau ouvert) et de `wants`.
- Vitest : textes de la bulle pour chaque ligne du tableau, pied batterie (états, faible, sans batterie, roue dentée qui envoie `open_system_page` et ferme avec `"page"`), rapport de survol de la barre.
- `tools/render/bar.cjs` : rendu du pied et des trois bulles, clair et sombre.
- Windows (CI Windows puis le propriétaire sur la release) : la bulle ne prend pas le focus, se place sous le bon pictogramme sur chaque écran, le débit bouge et s'arrête de mesurer à la fermeture.

## Hors périmètre

Une bulle au clavier, sur les autres éléments de la barre, ou cliquable ; une courbe de débit dans la bulle ; le temps avant la charge complète.

## Laissé au constructeur

Le nom exact de la commande et des types, le découpage des fichiers, l'animation d'entrée (celle des aperçus, sous `MotionLevel`), la façon dont la source réseau garantit une première valeur fraîche.
