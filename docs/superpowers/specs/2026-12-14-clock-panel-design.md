# Berth — panneau de l'horloge

Date : 2026-12-14 · État : maquette et approche validées par le propriétaire le 2026-12-14.

Maquette : [`docs/mockups/berth-clock-panel.html`](../../mockups/berth-clock-panel.html) (sombre et clair, interactive).

## Intention

Un clic sur la date ou l'heure de la barre du haut ouvre un panneau avec l'heure à la seconde et un calendrier du mois que l'on peut parcourir, comme le volet horloge de Windows. La barre, elle, garde son affichage à la minute.

## État actuel (main 0f48561, v0.9.0)

- `apps/berth/src/views/bar/Clock.tsx` est un `<time>` inerte (date en encre secondaire, heure en chiffres tabulaires), rafraîchi à la minute par `lib/useNow.ts`.
- La barre ouvre déjà des panneaux : `useOpenMenu` (un menu à la fois, `BarMenu`) demande à Rust d'agrandir la fenêtre vers le bas (`bar_panel`, `open_rect`), ferme sur perte du clavier et sur `bar-panel-folded`. Le centre de contrôle (`Status.tsx` → `control/ControlCenter.tsx`) est un `role="dialog"` non modal, en portail, avec Échap, Tab cyclique et fermeture sur un appui ailleurs, sauf sur un bouton `aria-haspopup`.
- `packages/widgets/src/calendar/month.ts` a `isoWeek` (semaine ISO 8601) et `monthGrid` (blancs avant le 1er, sans jours voisins). Ils ne sont pas exportés par `@berth/widgets`.

## Objectifs

- La date et l'heure de la barre deviennent un seul bouton (`aria-haspopup="dialog"`, `aria-expanded`) qui ouvre le panneau, le referme au second clic, et l'ouvre au clavier (Entrée, Espace, ↓), comme le bouton d'état.
- Le panneau, sous la barre à droite, porte la matière `.berth-panel` et les modules du centre de contrôle :
  - module haut : `HH:MM:SS` en grand (40 px, chiffres tabulaires), les secondes en encre secondaire ; la date en toutes lettres (« Lundi 14 décembre 2026 ») ; « Semaine N » en encre secondaire ;
  - module calendrier : titre « Décembre 2026 », bouton « Aujourd'hui » (visible seulement hors du mois courant), flèches ‹ › (« Mois précédent », « Mois suivant ») ; initiales L M M J V S D ; colonne du numéro de semaine ISO à gauche ; toujours 6 lignes, jours des mois voisins grisés, jour courant en pastille corail (`aria-current="date"`).
- PageUp et PageDown changent de mois quand le panneau a le focus.
- À chaque ouverture, le calendrier repart du mois courant.
- Fermeture : Échap (le focus revient au bouton), appui ailleurs, second clic sur l'horloge, ouverture d'un autre menu de la barre, perte du clavier.
- L'heure du panneau avance à la seconde seulement tant qu'il est ouvert. La barre reste à la minute.

## Non-objectifs

- Rendez-vous, agenda, événements (la spec du bureau dit : grille du mois seulement).
- Choisir un jour (les cases ne sont pas des boutons).
- Secondes dans la barre elle-même, réglage 12 h / 24 h.
- Tout changement Rust : la fenêtre grandit déjà jusqu'à `open_rect` pour le centre de contrôle.

## Approches

- **Retenue : un menu de plus de la barre** (`BarMenu` gagne `"clock"`). On réutilise l'agrandissement de la fenêtre, la fermeture et le clavier de `useOpenMenu`, et l'ouverture d'un menu ferme l'autre.
- Écartée : une fenêtre Tauri à part. Elle referait la tenue du premier plan, le placement par écran et la fermeture, et demanderait une commande et une permission de plus, pour un panneau qui tient dans la fenêtre de la barre.
- Écartée : étendre le centre de contrôle avec un module horloge. Ce n'est pas ce que le clic sur l'heure doit ouvrir, et ce panneau est déjà haut.

## Conception

- `lib/useNow.ts` prend une cadence facultative : `"minute"` (par défaut, inchangé) ou `"second"`, toujours calée sur la frontière exacte.
- `@berth/widgets` exporte `isoWeek`. La grille de 6 semaines (date de chaque case, hors mois ou non) est une fonction pure côté app, `views/bar/clock/weeks.ts`, testée à part : début de mois un lundi, mois de février, année à 53 semaines, passage à l'heure d'été.
- `views/bar/clock/ClockPanel.tsx` : le panneau (dialog non modal, Tab cyclique, Échap, appui ailleurs, mêmes règles que `ControlCenter`), et `clock.css`. Largeur 308 px, rayon 22, padding 10, 10 px entre modules, à 8 px du bord droit, comme dans la maquette.
- `Clock.tsx` reçoit `menus` et `pct` comme `Status`, rend le bouton et le panneau en portail sous la barre (`BAR_HEIGHT * pct / 100 + 6`).
- Les textes visibles et les `aria-label` sont en français.

## Laissé au constructeur

- Le partage éventuel de la logique de dialog (Tab cyclique, appui ailleurs) entre `ControlCenter` et `ClockPanel`, si l'extraire reste simple.
- Les tests de vue (Vitest + Testing Library) : ouverture et fermeture, navigation par flèches et PageUp/PageDown, retour au mois courant, avancée à la seconde avec les faux minuteurs.
