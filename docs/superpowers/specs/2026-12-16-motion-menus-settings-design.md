# Berth — mouvement, menus des widgets, widgets de la barre et nouvelle vue des réglages

Date : 2026-12-16 · État : maquettes validées par le propriétaire le 2026-12-16 (« Je valide le tout »).

Maquettes : canevas <https://claude.ai/artifact/KHPYRc2X2SywyDHQSE3Jt6>, copie dans [`docs/mockups/motion-menus/`](../../mockups/motion-menus/) :

- `Main.dc.html` : le bureau animé, avec ses scènes et le sélecteur Complet / Réduit / Aucun ;
- `Spec.dc.html` : les durées et les courbes ;
- `Barre.dc.html` : le menu d'un widget de la barre et le mode « Modifier la barre » ;
- `Reglages.dc.html` : la nouvelle vue des réglages ;
- `Widgets.dc.html` : le menu et les réglages de chaque widget.

**Base.** Cette spec s'écrit contre `feat/customization` à a70f5c2 (R1 à R6 commités), plan de révision compris (`docs/superpowers/plans/2026-12-16-customization-revision.md`, R1 à R7, Pim). Elle suppose l'état **après R6** : un seul curseur « Transparence » 0–100, sans Verre liquide (R1) ; menus, panneaux, aperçus, recherche et Réglages portent le même verre que les tuiles (R2) ; l'accent se voit au survol, à la sélection et au focus (R3) ; il y a 5 préréglages et un sélecteur libre (R4) ; les interrupteurs sont lisibles (R5) ; la liste « Configuration » des widgets se replie (R6). L'exécution part de la tête de `feat/customization` une fois R6 commité, ou de `main` après sa fusion.

## Intention

Le propriétaire veut que Berth bouge comme la maquette : chaque élément part de là où on a cliqué et y retourne, en un seul mouvement. Il veut aussi un menu propre à chaque widget, des widgets de la barre qui se rangent dans la barre même, et une page de réglages organisée autour d'un aperçu de son écran.

Ses mots, dans l'ordre de la séance :

- « le même style d'aperçu de déplacement de page sur berth que sur la maquette (encadrer avec fond transparent au couleur principal défini dans berth) » ;
- « J'aime pas le double animation à la sortie/ouverture du dock » : corrigé dans la maquette, l'ouverture et la réduction font **un seul mouvement**, sans rebond ;
- « pour les widgets, je veux le même menu que tu proposes dans la maquette » : la barre de tailles au survol ;
- « Tu peux enlever le gauche/droite des options de widgets barre (modifier la barre est suffisant) » ;
- « pour les widgets (supprime le quitter berth) et remet en forme le menu de gestion d'un widget » ;
- « il faut donc prévoir aussi les menus spécifiques aux widgets ».

## Ce que Berth peut et ne peut pas animer

Berth dessine ses propres fenêtres : tuiles, barre, dock, menus, panneaux, aperçus, recherche, Réglages, ainsi que la plaque d'aperçu de placement, qui n'a pas de vue. Les fenêtres des autres applications ne lui appartiennent pas.

- **Ses propres vues** : tout est possible en CSS, à l'intérieur de la fenêtre.
- **Ses propres fenêtres natives** (taille, position) : Rust peut les déplacer image par image (`SetWindowPos`). C'est ce qu'il fait déjà pour la glissade du dock (`dock/slide.rs`).
- **Le verre** : le flou de DWM couvre toute la fenêtre, quel que soit ce que dessine la vue. Une carte qui grandit en CSS dans une fenêtre en verre laisse voir le flou autour d'elle pendant l'animation. **À mesurer en premier (lot A, tâche 1).** Si ça se voit, en verre on garde seulement le fondu, et le mouvement ne reste qu'à Transparence 0.
- **Les fenêtres des autres applications** : impossible de les agrandir, de leur donner une ombre ou de les « soulever » pendant un glisser. La maquette le fait, le vrai Berth ne le fera pas : on garde l'aperçu de placement. Leur réduction et leur restauration sont animées par Windows lui-même, en direction du rectangle que le shell lui indique (`HSHELL_GETMINRECT`, voir lot B).

## Niveaux de mouvement

Le réglage existe déjà (`motion`, « Animations » : Comme Windows / Réduites / Aucune), ainsi que `data-motion="full|reduced|none"` sur chaque racine (`useRootMotion`). « Comme Windows » se résout en `full` ou `reduced`. Tout ce qui suit le respecte :

| | `full` | `reduced` | `none` |
|---|---|---|---|
| Entrées et sorties des menus et panneaux | mouvement + fondu | fondu de 150 ms | instantané |
| Fenêtres Berth déplacées ou redimensionnées par Rust (tuiles, plaque) | interpolation | saut direct | saut direct |
| Décalages en cascade (aperçus, jours du calendrier) | oui | non | non |
| Réduction et restauration d'une fenêtre vers le dock | animation de Windows, vers l'icône du dock | rectangle donné, l'animation reste celle de Windows | rien de donné |

## Durées et courbes

Ce sont les jetons de la maquette (`Spec.dc.html`). Ils sont posés une fois dans `styles/tokens.css`, et Rust en a le miroir pour ses interpolations :

| Jeton | Valeur | Usage |
|---|---|---|
| `--ease-out-soft` | `cubic-bezier(.2,.8,.2,1)` | ouverture depuis le dock, entrée d'une page de réglages |
| `--ease-in-soft` | `cubic-bezier(.5,0,.9,.5)` | réduction vers le dock |
| `--ease-pop` | `cubic-bezier(.34,1.3,.64,1)` (existe) | menus, panneaux, taille d'une tuile, voisines, pose aimantée |
| `--ease-born` | `cubic-bezier(.2,.9,.25,1.2)` | arrivée d'un widget |
| `--dur-pop` | 200 ms | menu, panneau, calendrier, volume, menu d'un widget |
| `--dur-out` | 120 ms, ease-in | toute fermeture de menu ou de panneau |
| `--dur-ghost` | 160 ms, ease-out | aperçu de placement, fantôme de la barre |
| `--dur-rise` | 260 ms | aperçus du dock (+50 ms par carte), galerie de widgets |
| `--dur-resize` | 260 ms | taille d'une tuile et des voisines |
| `--dur-born` | 420 ms + halo de 700 ms | arrivée d'un widget |
| `--dur-place` | 240 ms | pose d'une fenêtre placée par Berth (si le banc la garde) |
| `--dur-fade` | 150 ms | toutes les variantes `reduced` |

## Buts

### Lot A — Les surfaces de Berth s'ouvrent depuis leur origine, et le nouvel aperçu de placement

1. **Menus et panneaux.** Le menu Berth, les menus de l'application, « Fenêtre », « Aide », la liste de la zone de notification, le centre de contrôle, le panneau de l'horloge, le menu du dock, le menu d'une tuile et les aperçus du dock **entrent** depuis leur point d'attache : `transform-origin` sur l'ancre, `translateY(-8px) scale(.95)` → rien, sur 200 ms ease-pop. Ce qui pend sous la barre descend. Ce qui monte du dock (menu du dock, aperçus) part de `translateY(12px) scale(.96)`.
2. **Sortie** : 120 ms ease-in (`translateY(-4px) scale(.97)` et fondu), **puis** Rust masque la fenêtre. La vue signale la fin de l'animation, et Rust masque de toute façon au bout de 160 ms au plus, pour ne jamais rester bloqué. Sous `none`, la fenêtre se masque tout de suite.
3. **Cascades** : dans le panneau de l'horloge, les jours du mois apparaissent ligne par ligne (12 ms d'écart, 220 ms chacune). Dans les aperçus du dock, les cartes arrivent 50 ms l'une après l'autre. Les deux seulement sous `full`.
4. **Volume** : la jauge du centre de contrôle suit la valeur en 200 ms ease-out (sauf pendant un glisser, où elle suit le pointeur sans délai).
5. **Aperçu de placement** (glisser vers un bord, raccourcis Ctrl Alt) : un **cadre de 2 px dans la couleur principale** et un **fond de la même couleur à 12 %**, coins de 14 px (mis à l'échelle de l'écran), **sans verre, quelle que soit la Transparence**. Il apparaît en 160 ms (fondu, et `scale(.94)` → 1 sous `full`). D'une zone à l'autre, il réapparaît à la nouvelle place. Il remplace l'habillage actuel (`plate_dress` / `Plate::set_fill`). Il est peint par berth-shell sur une fenêtre à couches avec alpha par pixel (`UpdateLayeredWindow`, bitmap ARGB prémultipliée), et suit le thème et l'accent portés. Sous Ctrl, il reste juste sous la couche des zones, comme aujourd'hui.
6. **Mesure du verre d'abord** (tâche 1 du lot) : sur le banc, à Transparence 0, 50 et 100, on ouvre le menu Berth, le centre de contrôle et les aperçus avec l'entrée CSS, et on regarde si le flou dépasse de la carte pendant les 200 ms. Si oui, au-dessus de 0, l'entrée et la sortie ne gardent que le fondu. Le résultat est noté dans l'ADR 0004.

### Lot B — Fenêtres et dock

1. **Réduire et restaurer vers l'icône du dock.** Berth répond à `HSHELL_GETMINRECT` sur sa fenêtre de crochet du shell (`berth-shell/src/events.rs`) : il donne le rectangle de l'icône de l'application de cette fenêtre, dans le dock de son écran. L'animation native de Windows part alors de l'icône et y retourne, en un seul mouvement.
   - Si le dock est caché, on donne le bord bas de l'écran, au centre du dock.
   - Si l'application n'a pas d'icône dans le dock (fenêtre non listée), on ne donne rien.
   - Sous `none`, rien n'est donné.
2. **Mesure d'abord** (tâche 1 du lot) : Explorer tourne encore et répond peut-être avant Berth. On vérifie au banc que Windows utilise bien le rectangle de Berth, avec la barre des tâches native masquée, et l'animation des fenêtres de Windows active. **Repli si non** : on s'arrête là et on demande au propriétaire avant de construire un fantôme (miniature DWM animée par Berth et transitions natives coupées). Ce repli n'est pas dans ce plan.
3. **Pose d'une fenêtre placée par Berth** (raccourci, ou dépôt sur une zone) : interpolation de 240 ms ease-pop, environ 15 images en `SWP_ASYNCWINDOWPOS`, seulement sous `full`. **Gardée seulement si le banc la trouve fluide** sur Chrome, l'Explorateur et VS Code. Sinon, la pose reste directe, comme aujourd'hui. On note le résultat dans l'ADR 0011.
4. **Hors de portée** : la fenêtre « soulevée » pendant le glisser et la fenêtre qui « sort » de l'icône au lancement d'une application (Windows montre la sienne).

### Lot C — Les widgets du bureau

1. **Barre des tailles au survol** (le « menu » choisi par le propriétaire). 300 ms après l'arrivée du pointeur sur une tuile, une petite pastille apparaît, centrée sur le bord bas de la tuile et à cheval dessus (moitié dehors, `bottom: -14px` à 100 %). Elle est dans un `--at-raise`, avec un liseré de 1 px et un rayon de 10. Elle propose les tailles que le widget sait dessiner : 1×1, 2×1, 2×2 (`manifest.sizes`). La taille portée est remplie de l'accent. Une taille sans place (`canGrow`) est grisée, avec le titre « Pas de place sur cet écran ». Elle entre en 150 ms (fondu, et monte de 4 px). Elle disparaît 250 ms après que le pointeur a quitté la tuile et la pastille. Elle n'apparaît pas quand la disposition est verrouillée, ni pendant un glisser. Comme elle dépasse de la tuile, c'est une petite fenêtre à part, qui **ne prend jamais le focus** (`WS_EX_NOACTIVATE`, montrée sans activation). Le clavier garde le menu du clic droit.
2. **Taille qui change** : Rust interpole en même temps, sur 260 ms ease-pop, le rectangle de la tuile et celui des voisines que la grille déplace. La vue dessine la nouvelle taille dès le début. Sous `reduced` ou `none`, tout saute à sa place.
3. **Menu du clic droit**, refait d'après `Widgets.dc.html` (il remplace `ContextMenu.tsx` et `menu.css`). Il est large de 268 à 280 px, en verre comme les autres menus (`data-glass`, marge nulle sous le verre), et entre comme au lot A. De haut en bas :
   - un **en-tête** : pastille d'icône, nom du widget, et une ligne de source (« Bruxelles · Open-Meteo », « Lecteur en cours », « Client du jeu sur ce PC »…), donnée par le manifeste ;
   - un **segment des tailles** 1×1 / 2×1 / 2×2 (ces libellés remplacent « Petite / Large / Grande »), seulement celles qu'il propose, grisées sans place, avec les flèches gauche/droite comme aujourd'hui ;
   - la **partie propre au widget**, sur un voile d'accent (fond 8 %, liseré 20 %), seulement si le widget en a une ;
   - « Réglages de {nom}… », seulement si le widget a une page de réglages ;
   - « Dupliquer » : une tuile du même genre et de la même taille, sur la première case libre de l'écran de la tuile ;
   - « Ajouter un widget… » : ouvre la galerie (point 5) ;
   - un séparateur, puis « Verrouiller la disposition », avec un interrupteur dans la ligne (`menuitemcheckbox`) ;
   - un séparateur, puis « Retirer ce widget », dans la couleur de danger, grisé quand la disposition est verrouillée.
   - **Plus de « Quitter Berth »** et **plus de « Réglages… »** général : le menu Berth de la barre les garde.
4. **Parties propres à chaque widget**. Elles reposent uniquement sur des fonctions qui existent :

   | Widget | Partie propre | Réglages de… |
   |---|---|---|
   | Météo | « Changer de ville… » (avec la ville en indice) : ouvre Réglages › Météo, champ de la ville mis en évidence | oui (`weather`) |
   | Avions | « Régler le lieu et le rayon… » (avec le rayon en indice), « Afficher dans la barre » | oui (`aircraft`) |
   | League of Legends | « File » : segment Solo / Flex dans la ligne (`setLolQueue`) | oui (`lol`) |
   | Musique | « Pause » ou « Lecture » selon l'état, « Piste suivante », « Piste précédente » (`mediaCommand`), « Afficher dans la barre » | non |
   | Système, Réseau | « Afficher dans la barre » | non |
   | Horloge, Calendrier | rien | non |

   « Afficher dans la barre » est ajouté par l'app pour tout widget qui a une vue de barre (`manifest.Bar`). Il bascule le genre dans `barWidgets` (ajouté en dernier).
5. **Galerie « Ajouter un widget »**. C'est un panneau qui monte depuis le dock de l'écran où on l'a demandé (260 ms ease-pop, `translateY(12px) scale(.96)`). Il a un titre, une ligne d'aide (« Il se place sur la première case libre ») et une carte par genre (nom, description du manifeste, bouton « Ajouter » à l'accent). On l'ouvre depuis le menu d'une tuile, le menu Berth de la barre (« Ajouter un widget… », nouvelle entrée après les Réglages) et Réglages › Widgets. « Ajouter » ferme la galerie (160 ms) et pose la tuile sur la première case libre de cet écran, en taille 1×1. Rust la fait **voler** de la carte vers sa case : position et taille interpolées depuis le centre de la carte, à 30 % de la taille, sur 420 ms `--ease-born`, puis un halo d'accent de 700 ms en CSS. Sous `reduced`, elle apparaît en fondu à sa place. Sous `none`, elle apparaît d'un coup. La page `AddWidget` des réglages disparaît au profit de la galerie.
6. **Retrait** : la tuile s'efface en 140 ms (fondu, `scale(.96)`), puis la fenêtre est détruite.

### Lot D — Les widgets de la barre

1. **Clic sur un widget de la barre** : un menu pend sous lui (nouvelle cible de panneau `BarWidget { widget }` — `kind` est déjà la clé de type de `PanelTarget` —, entrée du lot A). Il contient :
   - un en-tête avec l'icône, le nom et la description courte ;
   - « Réglages du widget… », seulement si le widget a une page ;
   - « Modifier la barre… » ;
   - un séparateur, puis « Retirer de la barre », en danger.
   **Pas de Gauche / Droite.** Le bouton du widget prend l'état pressé de la barre, comme les autres boutons ouverts.
2. **« Modifier la barre… »** ouvre le tiroir (cible `BarEdit`). C'est un panneau de 640 px, centré sous la barre, qui descend (260 ms). Il contient « Modifier la barre », l'aide « Glissez un widget dans la barre pour le déplacer, × pour le retirer. », le bouton « Terminé » à l'accent, et une carte par widget de barre absent (icône, nom, description, « + »). S'ils y sont tous : « Tous les widgets sont déjà dans la barre. ».
3. **Pendant le tiroir, dans la barre** :
   - Les widgets deviennent des puces de 24 px (la barre fait 32 px) : fond carte, liseré, et une pastille × de 16 px dans le coin haut droit.
   - Le groupe est entouré d'une zone en pointillés à l'accent.
   - **Glisser une puce** la soulève (`scale(1.04)`, ombre) et elle suit le pointeur. La place visée montre le **même fantôme que l'aperçu de placement** : cadre de 2 px à l'accent et fond à 12 %. Les autres puces glissent à leur nouvelle place en 220 ms ease-pop.
   - Au relâchement, un seul `setBarWidgets`.
   - **×** retire (la puce rétrécit en 160 ms) ; **+** ajoute à la fin (la puce arrive en 380 ms `--ease-born`).
   - « Terminé », Échap ou un clic ailleurs ferme le tiroir et rend l'aspect normal.
4. **Réglages › Barre du haut** : les flèches ← → de `BarWidgetsGroup` disparaissent. On garde un interrupteur par widget, plus une ligne qui renvoie à la barre (« L'ordre se change dans la barre : clic sur un widget, puis Modifier la barre… »).

### Lot E — La nouvelle vue des Réglages

1. **Disposition** (d'après `Reglages.dc.html`) :
   - **Barre de titre** : le logo, « Réglages », un champ de recherche centré de 380 px (« Chercher un réglage (dock, couleur, démarrage…) ») et les boutons de la fenêtre.
   - **Colonne de gauche de 480 px** : l'aperçu de l'écran (440 × 266), une phrase d'aide (« Cliquez une partie de l'écran pour la régler. L'aperçu suit chaque changement. »), puis la liste des parties.
   - **À droite** : la page choisie.
2. **Aperçu de l'écran**, dessiné en HTML depuis le snapshot, sans capture :
   - **Ce qu'il montre** : le fond, la barre (hauteur suivant `barPct`, avec les puces des widgets de la barre), quatre tuiles (taille suivant `widgetPct`), une fenêtre, et le dock (taille d'icône suivant `dockPct`, écart suivant `dockGap`, à moitié sorti s'il se cache). Il prend la couleur principale, le thème et la Transparence portés : fond des surfaces au même alpha que les tuiles, liseré blanc à 25 % au-dessus de 0.
   - **Zones cliquables** : la barre (Barre du haut), le dock (Dock), les tuiles (Widgets), la fenêtre (Fenêtres) et le fond (Apparence). Au survol et pour la partie choisie, ces zones portent le **même cadre et le même fond d'accent** que l'aperçu de placement. Chaque changement s'y voit en 260 ms ease-pop.
3. **Liste des parties** : Apparence, Barre du haut, Dock, Widgets, Fenêtres, Général, À propos. Chaque ligne fait 52 px et porte une pastille d'icône (à l'accent quand elle est choisie), un libellé et un **résumé** de l'état à droite : « Sombre · Transparence 40 % », « 100 % · 2 widgets », « 100 % · masqué », « 4 sur le bureau · verrouillés », « marge 10 px », « au démarrage », la version. *Révisé* : la liste n'a pas de sous-lignes ni de défilement horizontal ; les réglages de chaque widget (Météo, Avions, League of Legends) sont des sections de la page Widgets, sous ses cartes, et la recherche les trouve (la ligne Widgets s'affiche).
4. **Recherche** : elle filtre les lignes sur leurs libellés et des mots-clés. Le premier résultat s'ouvre à mesure qu'on tape. « Aucun réglage ne correspond. » si rien ne sort. Échap vide le champ.
5. **Pages** : ce sont celles de `feat/customization` après R6, mises en cartes de lignes comme la maquette (`--at-card`, liseré, lignes de 14 × 16 px). Leur contenu et leurs textes ne changent pas, sauf : Barre du haut (lot D), Widgets (bouton « Ajouter un widget… » qui ouvre la galerie, liste des tuiles posées avec leur taille), Fenêtres (petit aperçu d'aimantation au nouveau style, qui suit la marge). Une page entre en 220 ms (`translateX(10px)` → 0 et fondu sous `full`).
6. **Réglages des widgets** (Météo, Avions, League of Legends) : *révisé*, une section titrée par widget en bas de la page Widgets (plus de page ni de fil). Les anciens identifiants `weather`, `aircraft`, `lol` restent acceptés et ouvrent Widgets à la section. Ouvertes depuis « Réglages de X… » ou « Changer de ville… », la carte visée s'éclaire d'un anneau d'accent qui s'efface en 1,2 s (`full`), ou d'un fond qui s'efface (`reduced`).

## Hors périmètre

- Le fantôme animé quand Windows ne prend pas le rectangle du dock (lot B, repli) : il demanderait l'accord du propriétaire.
- Soulever, agrandir ou ombrer les fenêtres des autres applications.
- Les pages Son, Bluetooth, Réseau et Mélangeur de Windows (`ms-settings:`).
- De nouveaux réglages pour l'Horloge, le Calendrier, Système et Réseau.
- Un réglage pour couper un seul type d'animation.

## À éviter absolument

- Une fenêtre surgissante qui prend le focus au survol (barre des tailles, aperçus).
- Une animation qui retarde une action : le clic agit tout de suite, l'animation habille.
- Écrire les réglages à chaque mouvement du pointeur (glisser dans la barre, curseurs) : un seul envoi au relâchement.
- Une fermeture qui attend la vue sans limite : Rust masque au plus tard à 160 ms.
- `SetWindowRgn` sur une fenêtre de Berth pour suivre une animation.
- Un mouvement sous `reduced` ou `none`.

## Laissé au constructeur

- Le nombre d'images et la minuterie des interpolations Rust (une seule boucle, comme `dock/slide.rs`).
- La façon dont la vue signale la fin d'une sortie (événement Tauri ou commande).
- La forme exacte de l'entrée de menu des manifestes, dans les limites du lot C.

## Choix de l'agent à relire par le propriétaire

- La barre des tailles est une petite fenêtre à part, sans focus, pour pouvoir dépasser de la tuile comme dans la maquette.
- « Ajouter un widget… » rejoint le menu Berth de la barre, et la page Réglages › Ajouter un widget disparaît au profit de la galerie.
- « À propos » reste une ligne de la liste. La maquette mettait la version dans Général.
- La pose interpolée des fenêtres (lot B, point 3) et le mouvement en verre (lot A, point 6) dépendent de mesures sur le banc. Sans résultat, on reste sur la version la plus simple.
- Une tuile ajoutée par « Dupliquer » ou par la galerie arrive en 1×1 pour la galerie, à la taille de l'original pour « Dupliquer ».

## Lots et plans

| Lot | Plan | Dépend de |
|---|---|---|
| A — Mouvement des surfaces, aperçu de placement | `plans/2026-12-16-motion-lot-a-surfaces.md` | R2, R3 |
| B — Fenêtres et dock | `plans/2026-12-16-motion-lot-b-windows.md` | A (jetons) |
| C — Widgets du bureau | `plans/2026-12-16-motion-lot-c-widgets.md` | A |
| D — Widgets de la barre | `plans/2026-12-16-motion-lot-d-bar.md` | A, C (en-tête de menu partagé) |
| E — Nouvelle vue des Réglages | `plans/2026-12-16-motion-lot-e-settings.md` | R4, R6, C (galerie), D |
