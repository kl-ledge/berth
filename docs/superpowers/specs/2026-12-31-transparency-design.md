# Berth — transparence par partie, ouverture de Réglages, galerie de widgets

Date : 2026-12-31 · État : validé par le propriétaire le 2026-12-31, maquette comprise.

« Propriétaire » marque ce qu'il a demandé ou validé. « Proposé » marque les choix du rédacteur. Maquette de référence : [`docs/mockups/berth-transparence.html`](../../mockups/berth-transparence.html) ; pour la galerie, seule la « Galerie B » compte. Elle fait foi pour l'aspect et les textes.

## Intention (propriétaire)

La transparence actuelle est lourde et peu pratique : un curseur qui ne va pas au bout, trois interrupteurs à côté, et Réglages qui montre son fond avant son contenu, lentement au premier lancement. Le propriétaire veut régler chaque partie séparément, ou tout ensemble, et que toutes les fenêtres de Berth suivent. La galerie doit tenir à l'écran dès la première ouverture, sans rien collé au bas.

## Buts

- Quatre parties réglables : barre du haut, widgets, dock, menus et fenêtres ; ou un seul curseur pour tout.
- Le curseur va d'opaque à sans fond.
- Réglages s'affiche d'un coup, contenu compris.
- La galerie montre le widget avant de l'ajouter, dans la taille choisie.

## Hors périmètre

- Opacité par widget ; couleur du texte au choix ; mesure de la clarté du fond d'écran.
- Choisir ou régler le flou.
- Aperçu réel des widgets installés dans la galerie (voir 3).

## À éviter absolument

- Une fenêtre visible avec son flou et sans contenu, même un instant.
- Un aspect qui change nettement à la mise à jour, hors disparition du flou.
- Un menu illisible au-dessus d'une application blanche.

## Approches

**Le rendu de la barre, des widgets et du dock**
- **A. Fond semi-transparent en CSS, sans flou. Retenue** : le propriétaire a demandé « le plus recommandé, le plus esthétique et optimal », puis validé la maquette. Vrai 0–100 %, coins et ombres constants, moins de code. Contrepartie : moins lisible sur un fond chargé.
- B. Garder le flou de Windows : effet verre, mais fenêtre réduite à la carte, coins à 8 px, plaque sous chaque dock.
- C. Flou par `Windows.UI.Composition` : API documentée, mais plus de code et non essayé avec WebView2.

**La galerie**
- A. Les cartes actuelles, corrigées. Écartée par le propriétaire.
- **B. Liste, aperçu en taille réelle, choix de la taille. Retenue par le propriétaire.**

**L'ouverture de Réglages (proposé)**
- **A. Fenêtre créée cachée peu après le démarrage, montrée quand elle est prête.** Écartée par le propriétaire le 2026-12-31 : elle coûte environ 39 Mo de RAM en permanence (mesuré).
- **B. La créer au clic, mais cachée jusqu'à ce qu'elle soit prête. Retenue** : pas de mémoire en plus, mais le premier clic attend sans rien montrer.

## 1. Transparence

### Réglage

Dans Apparence, un groupe « Transparence » remplace le curseur et le groupe « Sans fond ».

- Un choix **Ensemble / Séparément** (libellés proposés, validés avec la maquette).
- Ensemble : un curseur « Tout Berth ». Séparément : « Barre du haut », « Widgets », « Dock », « Menus et fenêtres ».
- 0 à 100 %, par pas de 5. La valeur s'écrit « Opaque » à 0, « Sans fond » à 100, sinon en pour cent. Pour « Menus et fenêtres », 100 s'écrit « 100 % », puisqu'un fond reste (proposé).
- Chaque mode garde ses valeurs : passer de l'un à l'autre et revenir ne perd rien.
- L'aperçu de l'écran dans Réglages suit les valeurs. Le résumé de la page dit « Opaque », « Sans fond », « Transparence 60 % » ou « Transparence par partie ».
- Comme aujourd'hui, la valeur s'applique au relâchement, ou 150 ms après la dernière touche.

### Barre, widgets, dock

`t` est la valeur de la partie, de 0 à 1.

- Aucun flou de Windows, à aucune valeur. Pour Windows, ces fenêtres sont celles du mode opaque actuel : marge d'ombre gardée, tuile à 20 px de rayon, dock à 22 px, aucune plaque sous le dock.
- Fond de la carte, bordure et ombre : multipliés par `1 − t`.
- Le texte secondaire va de sa couleur actuelle (`--at-ink2`), à `t = 0`, vers celle du texte principal quand `t` monte. À `t = 0`, l'aspect est exactement celui du mode opaque actuel.
- Les cartes à l'intérieur d'un widget (`.berth-inset`) et l'image de fond d'un widget (League of Legends) suivent aussi `1 − t`.
- 100 % est un état à part, dans les deux thèmes : les cartes internes deviennent un simple contour, l'image de fond est masquée, les filets et les jauges sont tirés de la couleur du texte pour rester visibles. Le petit saut entre 95 et 100 est voulu.
- Thème **Sombre** : halo de la couleur de la carte sous le texte ; à 100 %, l'aspect « Sans fond » actuel (ADR 0021) tel quel : texte secondaire à 88 %, ombre sombre.
- Thème **Clair** : le texte reste noir à toutes les valeurs, 100 % compris (propriétaire). Le halo blanc est à peine visible : une couche de 2 px, au plus 30 % (propriétaire). Aucune ombre sombre sous le texte ni les icônes de la barre et des widgets. Cela remplace la règle « même aspect dans les deux thèmes » de l'ADR 0021.
- Conséquence connue : en clair, à 100 %, le texte noir est presque invisible sur un fond d'écran sombre. Berth ne corrige rien.
- À 100 %, la bordure d'une tuile apparaît au survol, comme aujourd'hui.
- Les widgets installés suivent les mêmes règles dans leur cadre. Leur contrat ne casse pas : `bare` reste, et vaut vrai à 100 % ; la valeur `t` s'y ajoute, et les classes de Berth l'appliquent seules. Le thème transmis devient celui de Berth, clair compris. `docs/external-widgets.md` est mis à jour (proposé).

### Menus et fenêtres

Menus, menu contextuel, panneaux de la barre (centre de contrôle, calendrier, zone de notification), recherche, galerie, pastille de taille, aperçus du dock, infobulles d'état, Réglages et « Quoi de neuf ».

- 0 : opaque. Au-dessus : le flou actuel, et un fond à `100 % − 40 % × t`, donc jamais moins de 60 %. À 25 %, la maquette était illisible sur une application blanche.
- Même dans le mode « Ensemble » à 100 %, elles gardent ce fond.
- Champs et cartes internes s'allègent aussi, comme sur la maquette.

### Transparence désactivée dans Windows (proposé)

Menus et fenêtres prennent un fond opaque, comme aujourd'hui. La barre, les widgets et le dock suivent leur curseur : c'est un choix explicite, et il n'y a plus de flou.

### Données et mise à jour

- Les réglages gardent le mode, la valeur commune et les quatre valeurs. `glassPct` et `bare` disparaissent.
- Conversion depuis l'ancien curseur `p` et les parties sans fond, arrondie au pas de 5 :

| Partie | Sans fond avant | Sinon |
| --- | --- | --- |
| Barre, widgets | 100 | `0,30 × p` |
| Dock | 100 | `0,70 × p` |
| Menus et fenêtres | — | `0,75 × p` |

- Ces facteurs gardent la densité du thème sombre. Avec le thème « Clair » choisi, plus dense aujourd'hui, ils valent 0,20 pour la barre et les widgets et 0,50 pour les menus et fenêtres. En « Auto », ce sont ceux du sombre : le clair devient alors un peu plus transparent qu'avant, ce qui est accepté (proposé). Si les quatre valeurs sont égales, le mode est « Ensemble » ; sinon « Séparément », et la valeur commune reçoit celle des widgets.
- La version 23 des réglages appartient à `feat/widget-sizes`. Celle-ci prend la suivante.

## 2. Ouverture de Réglages

Cause : la fenêtre est créée visible et son flou posé aussitôt, avant le chargement de la page (`windows/settings.rs`, `create_settings`).

- Elle est créée cachée à la première demande, puis chargée entièrement.
- La vue se dit prête une fois les réglages reçus, la page dessinée et la police chargée. Une fenêtre cachée ne reçoit pas d'image d'animation : le signal ne doit pas en dépendre.
- Un clic avant ce signal n'affiche rien, puis montre la fenêtre complète. Après 3 s sans signal, elle s'affiche quand même et le journal le dit.
- Le flou ne vient jamais avant le contenu.
- « Quoi de neuf » suit la même règle d'affichage, sans être chargée d'avance.
- Aucune fenêtre préparée d'avance : pas de RAM en plus tant que Réglages n'est pas ouvert.

## 3. Galerie de widgets

- Fenêtre de 800 × 556 px logiques, centrée au-dessus du dock. Elle rétrécit pour tenir entre la barre et le dock de l'écran visé, avec 16 px au-dessus du dock. Sa taille ne dépend plus d'une mesure du contenu : c'est ce qui corrige la première ouverture (cause probable, lue dans le code et non reproduite sous Windows : hauteur mesurée une fois, parfois avant la police, et dock ignoré dans la hauteur maximale).
- **À gauche** : recherche, sans tenir compte des accents ni des majuscules, dans le nom et la description ; puis les widgets de Berth et les widgets installés sans erreur. « posé » marque ceux présents sur un écran. Seule cette liste défile. « Installer un fichier .zip… » reste en bas et mène aux réglages comme aujourd'hui.
- **À droite** : l'aperçu sur le fond d'écran, avec la transparence des widgets, réduit s'il ne tient pas ; le nom, la description, l'auteur d'un widget installé, les tailles et « Ajouter ».
- L'aperçu d'un widget de Berth utilise son vrai composant avec des données d'exemple fixes (proposé) : il est toujours rempli et ne lance aucune source de données.
- Un widget installé montre son icône et son nom : une page qui héberge une vue se limite à un seul widget (`FrameHost.tsx`).
- Fond de l'aperçu : l'image du fond d'écran de Windows, ou un fond neutre si elle n'est pas lisible. Un fond animé (Wallpaper Engine) n'est pas suivi (proposé).
- Tailles : celles que la pastille de taille propose. À l'ouverture d'un widget, la plus petite est choisie.
- « Ajouter » pose le widget dans la taille choisie, sur la première place libre de l'écran, et ferme la galerie ; il s'envole depuis l'aperçu. Sans place, le message s'affiche près du bouton et la galerie reste ouverte.
- Clavier : le champ de recherche a le focus ; flèches haut et bas dans la liste ; Entrée ajoute ; Échap ferme.

## Lots

1. **Ouverture de Réglages.** Indépendant, peut partir tout de suite.
2. **Transparence.** Après la fusion de `feat/widget-sizes`.
3. **Galerie.** Après le lot 2.

Un nouvel ADR remplace l'ADR 0021 et la partie barre, tuiles et dock de l'ADR 0004.

## Vérification

- Sur le PC du propriétaire : rafale de captures à la première ouverture de Réglages, juste après le démarrage et plus tard ; aucune image avec le fond seul.
- Mise à jour depuis des réglages avec tout sans fond, avec un curseur à 60, et à 0.
- Les quatre curseurs dans les deux thèmes, menu et calendrier au-dessus d'une application blanche.
- Galerie sur l'écran à 125 % et sur l'écran vertical à 150 %, première ouverture après démarrage.

## Laissé au constructeur

Noms des champs et commandes, découpage des fichiers, suppression du code du flou devenu inutile, et la façon de lire l'image du fond d'écran.
