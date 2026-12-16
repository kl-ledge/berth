# Berth — personnalisation : thème, accent, verre, animations, dock masqué, raccourcis

Date : 2026-12-16 · État : périmètre choisi par le propriétaire (idées 1, 2, 3, 5, 10, 17 de la liste du 2026-12-16), choix de conception faits par l'agent et marqués « choix de l'agent ».

## Intention

Berth est le bureau quotidien du propriétaire. Il veut l'ajuster à son goût sans toucher au code : choisir son thème et sa couleur, régler la transparence du verre et les animations, libérer le bas de l'écran du dock, et des raccourcis de placement qui ne gênent plus la frappe (ticket #67).

Deux lots, livrés dans cet ordre :

- **Lot A — Apparence** : cohérence des surfaces (§ 7, demandée par le propriétaire le 2026-12-16 : « reparcours chaque UI […] aujourd'hui la prévi des fenêtres ne le respecte pas, de même pour l'horloge au clic sur le temps et pareil pour les fenêtres »), puis thème (§ 1), accent (§ 2), intensité du verre (§ 3), animations (§ 4). § 7 passe en premier : l'intensité du verre (§ 3) doit s'appliquer à toutes les surfaces.
- **Lot B — Comportement** : dock masqué (§ 5), raccourcis (§ 6).

## État actuel (origin/main 2fac876, v0.11.1)

- Réglages : `Settings` (`crates/berth-core/src/settings/schema.rs`), version 10 (`lib.rs:27`, les AGENTS.md disent encore 1), une migration unique `1..=SETTINGS_VERSION` qui désérialise et `clamped()` (`migrate.rs`). Un champ suit le chemin de `dock_magnify` : schéma, migration, intention `Core`, `SettingsView` (`snapshot.rs`), miroir `packages/widgets/src/snapshot.ts` + garde `snapshotGuards.ts` + fixture `BERTH_BLESS`, commande Tauri (`commands/*.rs`, `main.rs`, `build.rs`, capability), `ipc.ts`, page de réglages.
- Thème : `lib/theme.ts` suit `prefers-color-scheme` dans toutes les fenêtres (appelé par `main.tsx:13`). Côté Rust, seul le banc force un thème (`surface.rs`, `set_dark_frame`) ; le dock se rhabille sur `ThemeChanged`. La puce du centre de contrôle (`setDarkMode`) change le thème **de Windows**, ce n'est pas un réglage Berth.
- Accent : `--at-coral` (+ `--at-coral-ink`) généré dans `tokens.css` depuis Ledge, ~56 usages (barre 12, réglages 14, widgets 19, menus 4, dock 3, aperçu 2, `berth.css` 2). Un littéral codé en dur : `packages/widgets/src/calendar/Calendar.tsx:42` (`#250e0a`).
- Verre : `Surface` Opaque / Translucent / Liquid. Côté Rust, aucune teinte par défaut (flou user32 ou acrylique DWM sans couleur). L'intensité est toute en CSS : `--translucent-tint` 70 % (clair 80 %), `--liquid-tint` 80 % (sombre 90 %), `--bar-liquid-tint` (clair 92 %), `--dock-tint` 30 %, `--search-*-tint` 92–94 %. Ces valeurs portent des mesures de contraste (ADR 0004, 4.5:1 pour l'encre secondaire).
- Animations : peu nombreuses — loupe du dock (0.1 s), bulle du dock, réordonnancement, puces du centre de contrôle, interrupteurs des réglages, glissement du dock piloté par Rust (`dock/slide.rs`, 200 ms, coupé quand `animations_enabled()` de Windows est faux). `prefers-reduced-motion` respecté dans `dock.css` et `control.css`, pas dans `controls.css`.
- Dock : pas d'app bar (ADR 0011). Berth garde une bande (`dock_reserve`, 85 px à 125 %) hors des grilles de tuiles et du placement (`free_zone`). Il se cache quand une fenêtre agrandie est au premier plan sur son écran ou en plein écran, et revient quand le pointeur touche les 2 px du bas (`dock/visibility.rs`, `dock/pointer.rs`).
- Raccourcis : placement par `RegisterHotKey` Ctrl+Alt + ← → ↑ ↓ U I J K D F G R Y (`placement/keys.rs`), annulé quand Alt droite est tenue (#65) mais la frappe AltGr est quand même avalée (#67). Win+flèches passent déjà par le crochet `WH_KEYBOARD_LL` (`win_hook.rs`), qui ne distingue pas encore Alt gauche d'Alt droite. Recherche : Alt+Espace, fixe.

## Buts

### 1. Thème

- Réglage `theme` : **Auto** (défaut, suit Windows comme aujourd'hui), **Clair**, **Sombre**. Page Apparence, contrôle segmenté.
- S'applique à toutes les fenêtres de Berth (tuiles, barre, dock, menus, recherche, aperçus, réglages) et au cadre DWM (`set_dark_frame`), au verre du dock (`retheme`). Ne change jamais le thème de Windows ; la puce du centre de contrôle garde son rôle.
- Les icônes de la zone de notification sont dessinées par les applications selon le thème de la barre des tâches de Windows : avec un thème forcé contraire, elles peuvent mal contraster. Accepté (choix de l'agent), dit sous le réglage.
- Le choix vit en Rust (snapshot). Avant le premier snapshot, une fenêtre suit le système comme aujourd'hui, puis bascule — pas de flash visible sur Auto.

### 2. Couleur d'accent

- Réglage `accent` : **Corail** (défaut, inchangé), une palette fixe, **Windows** (couleur d'accentuation du système, suivie en direct) ou **Personnalisée** (couleur libre, décision du propriétaire 2026-12-16 : « Laisse couleurs libre »).
- Couleur libre : réglage `accent_custom` (`#rrggbb`, défaut `#d6543d`), gardé quand on repasse sur une couleur de la palette. La même couleur sert aux deux thèmes ; si elle ne tient pas les seuils dans l'un d'eux, elle y est assombrie ou éclaircie (même règle que l'accent Windows) et la page dit « Ajustée pour rester lisible ».
- Palette (choix de l'agent, valeurs de départ, contraste à vérifier) :

  | Nom | Clair | Sombre |
  |---|---|---|
  | Corail | #d6543d | #f27a63 |
  | Ambre | #b7650b | #f0a43a |
  | Sauge | #4f7d4a | #8cc084 |
  | Lagon | #1f7a80 | #5cc3c9 |
  | Bleu | #2f63c8 | #7aa2f7 |
  | Lavande | #7350c4 | #b49cf2 |
  | Rose | #c2416f | #f08bb0 |
  | Graphite | #5b5650 | #c9c2b8 |

- Exigences : l'accent fait au moins 3:1 contre `--at-card` et `--at-pane` du thème ; l'encre posée sur l'accent (`--at-coral-ink`) fait au moins 4.5:1. L'encre est calculée (claire ou sombre, celle qui contraste le plus) par une fonction pure de `berth-core`, testée.
- Accent Windows : lu par `berth-shell` (registre `Explorer\Accent\AccentPalette`, nuance foncée pour le thème clair, claire pour le thème sombre — choix de l'agent, à vérifier au banc) et suivi sur `WM_SETTINGCHANGE`. Si la nuance ne tient pas 3:1, elle est assombrie ou éclaircie en OKLCH jusqu'au seuil.
- Mise en œuvre : les vues posent `--at-coral`, `--at-coral-ink`, `--primary`, `--primary-hover` depuis le snapshot sur la racine ; `tokens.css` (généré) n'est pas modifié. Le littéral de `Calendar.tsx:42` passe sur `var(--at-coral-ink)`. Les fonds coralisés des aperçus de surface dans `settings.css` restent tels quels (ils représentent un fond d'écran, pas l'accent).
- Page Apparence : une rangée de pastilles rondes (une par couleur + Windows + Personnalisée), la courante cerclée, nom en infobulle et pour les lecteurs d'écran ; la pastille Personnalisée ouvre le sélecteur de couleur.

### 3. Intensité du verre

- Réglage `glass_pct` dans `0..=100`, défaut **100 = rendu d'aujourd'hui**. Curseur « Transparence » sur la page Apparence, actif seulement quand la surface est Translucide ou Liquide.
- Décision du propriétaire (2026-12-16, « Jamais sous aujourd'hui ») : le curseur ne rend **jamais** une surface plus transparente qu'aujourd'hui. 0 = teinte à 100 % (opaque sur le flou), 100 = valeurs actuelles. Pour chaque teinte (`--translucent-tint`, `--liquid-tint`, `--bar-liquid-tint`, `--dock-tint`, `--search-*-tint`, par thème) : `teinte = actuelle + (100 % − actuelle) × (100 − glass_pct) / 100`. Aucun plancher à mesurer ; les écarts de contraste déjà acceptés par l'ADR 0004 restent ce qu'ils sont et se réduisent quand on descend le curseur.
- Les vues posent `--glass-k` (0..1) sur la racine ; chaque teinte se calcule en CSS (`calc()`) à partir de sa valeur actuelle, qui reste la source.
- `prefers-reduced-transparency: reduce` continue de l'emporter. Les tuiles gagnent la même règle (elles ne l'ont pas).

### 4. Animations

- Réglage `motion` : **Comme Windows** (défaut, comportement actuel), **Réduites**, **Aucune**.
  - Comme Windows : CSS suit `prefers-reduced-motion`, le glissement du dock suit `animations_enabled()`.
  - Réduites : plus aucun mouvement (glissement du dock, loupe animée, réordonnancement, bulle qui monte, bouton d'interrupteur qui glisse) ; les fondus et changements de couleur de 150 ms restent.
  - Aucune : tout est instantané.
- Les vues posent `data-motion="full|reduced|none"` sur la racine (résolu depuis le réglage et `prefers-reduced-motion`) ; les règles CSS existantes se rangent derrière cet attribut. `controls.css` gagne le respect qu'il n'avait pas.
- `dock/slide.rs` : `animate()` prend le réglage en compte (Comme Windows → `animations_enabled()`, sinon non).

### 5. Dock masqué

- Réglage `dock_hide` : **Fenêtre agrandie** (défaut, comportement actuel), **Fenêtre qui le touche**, **Toujours**. Page Dock.
  - Fenêtre agrandie : inchangé.
  - Fenêtre qui le touche : le dock se cache aussi quand le rectangle de la fenêtre au premier plan (hors fenêtres de Berth) croise la plaque visible du dock (le rectangle de coque qu'il publie, pas toute la bande du bas — choix de l'agent : seule une fenêtre posée sur le dock le chasse). Seule la fenêtre au premier plan compte (choix de l'agent : l'information est déjà observée, pas d'énumération de toutes les fenêtres).
  - Toujours : le dock est caché sauf quand il est révélé.
- Révélation : le mécanisme actuel (2 px du bas, retrait quand le pointeur remonte au-dessus de la zone, glissement) s'étend à ces deux cas, sans délai ajouté. Un menu du dock ou le panneau d'aperçus ouvert le garde visible.
- Avec **Toujours**, la bande du dock n'est plus retirée des grilles de tuiles ni des zones de placement (`free_zone`) : les fenêtres placées et les tuiles descendent jusqu'au bord. Avec Fenêtre qui le touche, la bande reste retirée (choix de l'agent : le dock revient dès qu'aucune fenêtre ne le touche).
- Le plein écran continue de cacher le dock sans révélation.

### 6. Raccourcis

- Toutes les combinaisons de placement passent par le crochet clavier `WH_KEYBOARD_LL` au lieu de `RegisterHotKey`. Le crochet ne prend une touche que si **Ctrl et Alt gauche** sont tenues, sans Alt droite : AltGr (Ctrl gauche + Alt droite) passe toujours à l'application. Ferme #67.
- Décision du propriétaire (2026-12-16) : **pas de choix de modificateur**, Ctrl Alt seul. Avec Win, nos touches recouvrent des raccourcis de Windows (bureaux virtuels, Game Bar, micro, calendrier, demi-écrans) ; on ne les prend pas.
- Les touches restent celles d'aujourd'hui (flèches, U I J K, D F G, R Y). La réaffectation touche par touche est hors périmètre.
- Le crochet tourne toujours (plus seulement quand le snap de Windows est coupé) ; il ne fait aucun travail sur son thread (règle de `keyboard_hook.rs`), apparie appui et relâchement comme `WinArrows`, et neutralise le relâchement d'Alt gauche quand il a pris une combinaison (pas de barre de menus activée dans l'application au premier plan).
- Un crochet n'est jamais refusé : la notion de raccourci « pris » (`windows.taken`) disparaît pour le placement ; la page cesse de l'afficher. La recherche Alt+Espace garde `RegisterHotKey` et son état.
- La page Fenêtres dit, sous le choix, que l'Alt de droite (AltGr) n'est jamais pris.

### 7. Cohérence des surfaces

Chaque surface flottante de Berth porte la matière choisie (Opaque, Translucide, Verre liquide), dans les deux thèmes.

Inventaire au 2026-12-16 (origin/main 2fac876) :

| Surface | Fenêtre | Aujourd'hui |
|---|---|---|
| Tuiles | `tile-*` | respecte |
| Barre (bande) | `bar-*` | respecte, sauf quand un panneau est ouvert |
| Menu Berth, menu de l'app, « Fenêtre », Aide | `bar-*` (panneau `.berth-popup`) | opaque en Translucide, liquide sur base pleine |
| Liste de la zone de notification | `bar-*` | idem |
| Centre de contrôle | `bar-*` (`.berth-cc`) | idem |
| Panneau de l'horloge | `bar-*` (`.berth-clock`) | idem |
| Dock (plaque, bulle) | `dock-*` | respecte |
| Aperçu des fenêtres du dock | `preview` (`.berth-panel`) | jamais de verre (Rust ne l'habille pas) |
| Menu clic droit d'une tuile, menu du dock | `menu` | toujours opaque (aucune règle de surface, pas d'habillage) |
| Recherche | `search` | respecte |
| Aperçu de placement (plaque) | Rust | à vérifier au banc |
| Réglages | `settings` | opaque (fenêtre d'application) |

Cause : les panneaux de la barre sont dessinés dans la fenêtre de la barre, qui s'agrandit pour eux ; DWM givrerait tout le rectangle agrandi, donc la barre retire son verre pendant qu'un panneau est ouvert (`bar/panel.rs`, ADR 0004). Les fenêtres `preview` et `menu` n'ont jamais reçu d'habillage.

Buts :

- **Panneaux de la barre dans une fenêtre à eux** (choix de l'agent, seule voie qui garde le verre : une région de flou ne découpe pas le fond DWM, ADR 0004). Une fenêtre `panel` de la taille de la carte, habillée comme les tuiles (`dress()`, coins arrondis DWM), posée sous le bouton ; la barre garde son verre pendant ce temps. Le clavier, le focus, la fermeture au clic dehors et l'ordre de premier plan restent ceux d'aujourd'hui (`panelDialog.ts`, `bar/panel.rs`).
- **Fenêtres `menu` et `preview` habillées** comme les autres surfaces, avec les règles CSS de surface (`data-surface` + `data-glass`) qu'ont les tuiles.
- Le contraste reste mesuré : une surface translucide dont l'encre secondaire passerait sous 4.5:1 sur fond défavorable prend la teinte nécessaire (même règle qu'aujourd'hui pour la barre).
- **Réglages** : restent opaques (choix de l'agent : fenêtre d'application, pas une surface flottante ; leurs aperçus montrent déjà les trois matières). À confirmer par le propriétaire.
- **Recette** : une matrice surface × thème × matière (12 surfaces × 2 thèmes × 3 matières), capturée au banc Windows sur la version construite, consignée dans `docs/recette/customization-surfaces.md`, avant et après. Chaque case : respecte / ne respecte pas / sans objet.

## Hors périmètre

- Réaffecter chaque raccourci de placement, changer la touche de la recherche.
- Accent par widget, accent tiré du fond d'écran.
- Thème programmé (coucher du soleil).
- Arrondi des coins, profils de bureau, position du dock à gauche ou à droite.
- Toucher au thème de Windows depuis le réglage Thème.

## À éviter absolument

- Un texte qui passe sous 4.5:1 (ou un accent sous 3:1) à cause d'un réglage : les bornes sont mesurées, pas devinées.
- Un flash de thème ou d'accent à l'ouverture d'une fenêtre (menu, recherche).
- Un raccourci qui avale encore un caractère AltGr, ou un relâchement de Win qui ouvre le menu Démarrer.
- Un dock masqué qu'on ne peut plus faire revenir (écran secondaire, écran vertical, DPI mixte).
- Un réglage stocké côté React ou `localStorage` : Rust possède l'état.

## Approches considérées

- **Thème et accent appliqués en CSS depuis le snapshot (retenue)** contre régénérer `tokens.css` par palette : la génération multiplierait les fichiers et casserait le lien avec Ledge ; les variables posées sur la racine suffisent et restent testables.
- **Raccourcis par le crochet (retenue, piste 1 de #67)** contre ne pas enregistrer les lettres quand la disposition a AltGr (piste 2, perd des raccourcis) ou changer de touches (piste 3) : le crochet distingue Alt gauche d'AltGr et laisse passer la frappe.
- **Masquage en étendant `dock_placement` et `dock_reveal` (retenue)** contre une app bar en masquage automatique Windows (`ABS_AUTOHIDE`) : ADR 0011 a déjà retiré l'app bar du dock ; on réutilise la révélation et le glissement existants.
- **Intensité entre opaque et le rendu actuel (retenue par le propriétaire)** contre un curseur qui irait au-delà (plus transparent qu'aujourd'hui) ou borné par des planchers de lisibilité mesurés.

## Migrations

Une version par réglage, dans l'ordre de livraison (11 → 15) : `theme`, `accent`, `glass_pct`, `motion`, `dock_hide`. Les raccourcis n'ajoutent pas de réglage. Chacun a sa valeur par défaut = comportement actuel ; un fichier v10 se charge sans changement visible.

## Laissé au constructeur

- Les nuances exactes de la palette tant qu'elles tiennent les seuils.
- Le nom des constantes, le découpage des fichiers (≤ 300 lignes), les tests.
- La forme du contrôle « pastilles » dans `views/settings/controls/`.

## Choix de l'agent à relire par le propriétaire

1. Palette de 8 couleurs + Windows + Personnalisée, Corail par défaut.
2. Animations « Réduites » garde les fondus.
3. « Fenêtre qui le touche » ne regarde que la fenêtre au premier plan, contre la plaque du dock.
4. Thème forcé : les icônes de la zone de notification peuvent mal contraster, accepté.
5. Panneaux de la barre déplacés dans une fenêtre à eux ; Réglages restent opaques.

## 8. Révision après la validation du propriétaire (2026-12-16, soir)

Le propriétaire a installé le build `479b621` et demandé :

> « Supprime complètement le verre et alors la transparence suffit pour faire le lien entre opaque et translucide. Les couleurs ne fonctionnent pas, de + j'avais demandé de pouvoir choisir sa couleur en libre service. On peut éventuellement donner 5 presets. Widgets peut être un menu déroulant pour éviter de voir les configurations en tout temps. Et améliore les composants toggle pour que l'on voie bien le toggle, ici c'est juste un rond blanc. Aujourd'hui toutes les « fenêtres » supplémentaires ne respectent pas le style « transparent ». Ex : fenêtre setup volume, bluetooth etc. Le calendrier et l'horloge, la prévisualisation des pages, les menus, etc. »

Réponses à ses questions : un seul curseur ; « rien ne change » quand on choisit une couleur ; menus et panneaux aussi transparents que les tuiles. Enquête : `.superpowers/sdd/…/revision-findings.md` (non versionnée), résumée ici.

Ce qui remplace §§ 2, 3 et 7 là où ils divergent :

- **Matière : un seul curseur « Transparence » 0–100.** 0 = opaque (aujourd'hui « Opaque »), 100 = le Translucide d'aujourd'hui. Plus de choix Opaque / Translucide / Verre liquide : le Verre liquide disparaît (variante, CSS, UI, tests, fixture, docs). La matière est dérivée : verre quand `glass_pct > 0`. L'acrylique DWM reste seulement en repli quand Windows refuse le flou. Défaut 0 (défaut d'aujourd'hui = Opaque). Migration v16 : `surface` opaque ou absente → `glassPct` 0 ; translucent ou liquid → `glassPct` gardé (100 s'il manque) ; le champ `surface` n'est plus écrit.
- **Toutes les surfaces au même verre que les tuiles** : menus de la barre, liste de la zone de notification, centre de contrôle, panneau de l'horloge et son calendrier, aperçus du dock, menus clic droit, recherche et **Réglages** (choix de l'agent : le propriétaire veut « toutes les fenêtres »). La teinte des fenêtres surgissantes à 92 % (règle I2 de la relecture finale) est retirée ; le propriétaire accepte une encre moins contrastée sur fond très clair, le curseur la corrige.
- **Les pages Réseau, Bluetooth, Son, Mélangeur, Notifications** ouvertes depuis le centre de contrôle sont l'app Paramètres de Windows (`ms-settings:`) : Berth ne peut pas les habiller. Hors périmètre ; à dire au propriétaire.
- **Accent visible.** L'accent passe déjà partout mais ne colore presque rien. Il colore désormais aussi (choix de l'agent) : survol et sélection clavier des lignes de menu et des boutons ouverts de la barre (voile d'accent 16 % sombre / 14 % clair), ligne choisie de la recherche, points des apps ouvertes du dock, anneau de focus (`--ring`), `::selection`. Les pastilles montrent la couleur du thème porté (paire sombre en sombre).
- **Couleur libre + 5 préréglages.** Corail (défaut), Ambre, Sauge, Bleu, Lavande, puis Windows et Personnalisée. Lagon, Rose et Graphite quittent l'interface ; migration v16 : ces trois choix deviennent `custom` avec leur teinte claire, la couleur reste. Le sélecteur libre est dans la page, visible : zone saturation/luminosité + bande de teinte (pointeur et flèches) + champ `#rrggbb`, validé au relâchement ou à Entrée, avec un petit aperçu (interrupteur, ligne choisie, curseur, jour du calendrier). Pas de dialogue natif.
- **Interrupteurs lisibles** : rail éteint visible (contraste ≥ 3:1 avec son fond, WCAG 1.4.11) dans les deux thèmes et sur verre, bouton avec ombre ou liseré ; rail allumé à l'accent.
- **Widgets dans les Réglages** : la rubrique « Configuration » (Météo, Avions, League of Legends) se replie, fermée par défaut, ouverte quand la page courante en fait partie (Rust ouvre directement `weather` et `aircraft`).
