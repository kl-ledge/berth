# Berth — design du bureau (barre, dock, zone de notification)

Date : 2026-12-06 · État : identité, dock, zone de notification, premiers widgets et réglages décidés ; points ouverts listés en fin de document.
Nom : **Berth** (choisi par le propriétaire le 2026-12-06 ; « Quai » était le nom de travail, « Lintel » écarté : une appli macOS du même nom fait l'inverse).

## Intention

Un projet personnel, pour le plaisir de le construire : remplacer la barre des tâches de Windows 11 par un bureau organisé comme macOS, dans le style visuel de Ledge mais sans aucun lien fonctionnel avec lui. Des équivalents existent (Seelen UI, MyDockFinder, YASB, Zebar) ; on ne part pas d'eux.

## Buts

- Barre fine en haut de chaque écran, dock en bas, widgets posés sur le fond d'écran, centre de contrôle, recherche.
- Tous les écrans dès la première version.
- Premiers widgets : lecteur de musique, heure et date, météo, calendrier.
- Une page de réglages.

## Hors périmètre

- Les vrais menus de l'application active dans la barre (Fichier, Édition…).
- Tuiles de fenêtres, bureaux virtuels maison.
- Moteur de thèmes.
- (Les widgets installés sans recompiler Berth, hors périmètre jusqu’au 2026-12-30, sont spécifiés dans [`2026-12-30-external-widgets-design.md`](2026-12-30-external-widgets-design.md) et l’ADR 0022.)
- Remplacer explorer.exe : on masque seulement sa barre.
- Tout lien avec Ledge : pas de widget Ledge, pas d'île, pas d'affichage propre à Ledge, pas de logos ni de bots Ledge (décision du propriétaire). Ledge Desktop n'y apparaît que comme n'importe quelle application installée.

## À éviter absolument

Laisser Windows sans barre des tâches. Si le processus est tué ou plante, on retourne sur Windows (décision du propriétaire) : la barre native est restaurée par un processus de garde, ainsi qu'à la sortie normale et au démarrage suivant. Ce comportement n'est pas réglable.

## Approches considérées

1. **Tauri + Rust + React de zéro — retenue par le propriétaire.** Pile de Ledge, design system réutilisable.
2. Natif C# / WinUI avec ManagedShell : plus léger, mais quitte React et le design system.
3. Partir de Seelen UI : rapide, mais leur architecture et leur licence AGPL.

## Identité (validée)

Habillage « Atelier » de Ledge 0.73, palette Établi, copié depuis `kl-ledge/design-system` (c47727f ou plus récent) : `tokens/tokens.css` et `src/core/skin.ts`.

| | Sombre | Clair |
|---|---|---|
| Fond | `#221f1b` | `#fbf7f1` |
| Carte | `#2c2924` | `#fffefb` |
| Relief | `#35312d` | `#e9e5df` |
| Encre / encre 2 | `#f3eee6` / `#a09a93` | `#251e14` / `#70685c` |
| Corail | `#f27a63` | `#d6543d` |

Rayons 8 / 10 / 12 / 16, police Geist. Ce qui est propre à Berth (hauteur de barre, tailles du dock) vit dans une couche à part qui dérive de ces jetons ; rien n'est ajouté au design system.

## Logo (décidé par le propriétaire)

La grille déjà présente dans la barre, avec les arrondis de Ledge : une barre large posée sur deux tuiles. Référence : `docs/mockups/berth-logo.dc.html`.

- Grille de 16 unités, marges de 2 ; barre 12 × 5, deux tuiles 5 × 5, écart de 2 ; rayon 1,5 (choix du rédacteur, même rapport que le rayon 12 de Ledge sur un bouton de 40).
- À 20 et 24 px, le dessin est repris sur sa propre grille (20 : marges 2, formes hautes de 6, tuiles larges de 7, rayon 2 ; 24 : marges 3, formes de 8, rayon 2,5).
- Couleurs : corail sur sombre (#f27a63), corail sur clair (#d6543d), version une couleur à l'encre.
- Icône d'application : le logo à 62 % sur une tuile de rayon 22 sur 96. Fichier .ico à fournir en 16, 20, 24, 32, 48 et 256 px.
- Le B à fentes et les quatre premières pistes sont écartés.

## Surfaces : opaque, translucide, verre liquide

Un réglage, « Surfaces », à trois valeurs. Il s'applique d'un bloc à la barre, au dock, aux panneaux et aux widgets, en sombre comme en clair (maquette claire validée par le propriétaire).

| Valeur | Rendu |
|---|---|
| **Opaque** (défaut, choix du rédacteur) | carte pleine |
| **Translucide** | acrylique de Windows sous une carte à 70 %, 80 % en clair (#57, #58), coins de 8 px (barre et tuiles : flou du dock depuis #51 ; panneaux de la barre opaques, R19 ; coque du dock à 30 %, voir Dock) |
| **Verre liquide** (demande du propriétaire) | acrylique de Windows sous une teinte : clair, carte à 80 % ; sombre, #12100c à 90 % ; reflet en dégradé à 135° (deux fois plus léger en sombre), liseré clair en haut, bord blanc à 26 %, coins de 8 px (panneaux de la barre : la même parure sur un fond plein, R19 ; coque du dock : base à 30 %, voir Dock) |

Risque à lever au lot 1 : dans une fenêtre transparente, le flou CSS ne floute que le contenu de la vue web, pas le bureau ni les fenêtres derrière. Translucide et verre liquide demandent donc le flou fourni par Windows, qui s'applique à un rectangle de fenêtre ; son rendu derrière un dock ou une tuile à coins très arrondis est à mesurer sur la machine. Si le résultat est mauvais, ces deux valeurs restent limitées aux surfaces où il est bon.

Mesuré et livré au lot 1 (ADR 0004, décision du propriétaire « Acrylique + verre liquide ») :
- Les deux valeurs de verre utilisent l'acrylique de Windows (DWMSBT_TRANSIENTWINDOW), gardé actif en permanence. Mica et le flou « blur » sont écartés.
- Pour une tuile de verre, la fenêtre se réduit à la carte (pas de marge d'ombre). L'ombre est celle de DWM.
- En opaque, l'ombre de la carte (`0 4px 12px -6px`, noir à 60 %) tient dans une marge de 6, 2, 6 et 10 px, soit sa moitié de la gouttière de 14 px : les fenêtres et les ombres de deux tuiles voisines ne se chevauchent plus.
- Les coins de verre font 8 px, ceux de DWM, au lieu de 20, à toute taille de widget : le rayon de la carte vaut 8 px divisés par le zoom des widgets, car DWM ne suit pas ce zoom. Une région arrondie à 20 px ne découpe pas l'acrylique.
- Teintes livrées. Translucide : carte à 70 % (80 % en clair depuis #57/#58). Verre liquide en clair : carte à 80 %. Verre liquide en sombre : #12100c à 90 %, avec un reflet à 135° deux fois plus léger. Le liseré est gardé.
- Ces teintes du verre liquide visent un contraste d'au moins 4,5:1 pour l'encre 2. L'opaque reste inchangé.
- Barre du haut, verre liquide en clair (R20, mesuré au lot 2) : derrière la bande, l'acrylique claire est plus grise que derrière les tuiles. À 80 %, la date (encre 2) mesurait 3,93:1 (écran paysage) et 4,07:1 (portrait). La teinte de la bande passe à **92 %** en clair : 4,82 à 4,92:1. Les tuiles gardent 80 %.
- Panneau de recherche (lot 5, estimé, ADR 0004) : fenêtre à part, donc vraie acrylique ; sous verre la fenêtre se réduit à la carte, coins DWM de 8 px (16 px et marge de 24 px en opaque). Teintes relevées pour l'encre 2 à 4,5:1 : translucide **92 %**, verre liquide clair **92 %**, sombre #12100c à **94 %**. À mesurer au banc.

Barre du haut (lot 2, R19, ADR 0004) :
- La bande suit le réglage à chaud sur chaque écran : même acrylique, coins carrés (elle borde le haut de l'écran), seul le liseré du bas, comme dans les maquettes. En clair, le liseré du verre liquide prend la ligne du thème : le blanc à 26 % ne se voit pas sur un fond clair.
- Les panneaux et menus de la barre sont dessinés dans la fenêtre de la barre, qui s'agrandit vers le bas quand l'un s'ouvre. L'acrylique couvrirait tout ce rectangle agrandi : la fenêtre la retire tant qu'un panneau est ouvert et la remet une fois repliée. Sans rien de flouté derrière, une teinte transparente au-dessus d'une fenêtre blanche fait tomber l'encre 2 sous 4,5:1 (panneau à 88 % : 3,55:1 en sombre). Donc : panneaux translucides opaques, panneaux de verre liquide dans la parure du verre liquide (reflet, bord, liseré) sur un fond plein, et la bande sur ce même fond plein tant que l'acrylique n'est pas revenue (Rust publie l'état de l'acrylique de chaque barre).
- En sombre, translucide au repos garde la carte à 70 % : l'encre 2 de la date et du chevron reste sous 4,5:1 sur un fond d'écran clair en sombre, comme les tuiles du lot 1 (3,22:1 sombre, 3,98:1 clair).
- En thème clair, la bande translucide et les tuiles translucides passent à la carte à 80 % (comme les tuiles en verre liquide clair ; tuiles depuis #58) : sous le flou du dock, la date était à 2,83:1 ; elle mesure 3,52 à 3,61:1 (ADR 0004).

## Barre du haut

- 32 px, sur chaque écran, réserve son espace (une fenêtre agrandie s'arrête dessous).
- Gauche : menu Berth, puis icône et nom de l'application active, puis « Fenêtre », « Aide ».
- Menu Berth : À propos, Réglages, Rechercher, **Ouvrir / Vider la Corbeille**, Verrouiller, Veille, Redémarrer, Éteindre. La Corbeille n'est nulle part ailleurs.
- Menu de l'application : Réduire, Agrandir, Plein écran, Ancrer à gauche / à droite, Fermer la fenêtre, Quitter.
- Droite : zone de notification, puis volume / réseau / batterie (dessinés par Berth, ouvrent le centre de contrôle ; un éclair corail barre la batterie tant que le chargeur est branché, demande du propriétaire, 2026-12-16, [conception](2026-12-16-battery-charging-design.md)), puis date et heure. Un clic sur la date et l'heure ouvre le panneau de l'horloge : l'heure à la seconde, la date en toutes lettres, et le calendrier du mois que les flèches parcourent (demande du propriétaire, 2026-12-14 ; [conception](2026-12-14-clock-panel-design.md), maquette `docs/mockups/berth-clock-panel.html`).
- Centre : les widgets mis dans la barre (demande du propriétaire, 2026-12-11), côte à côte, séparés d'un filet, centrés sur la barre tant que chaque côté tient dans sa moitié ; sinon ils se décalent et rétrécissent, sans jamais couvrir les menus ni la zone de notification. Un widget a un mode barre quand son manifeste porte une vue `Bar` d'une ligne : Musique (pochette, titre · artiste, sans bouton, jusqu'à 400 px ; absente de la barre quand rien ne joue, filet compris), Système (CPU et RAM, ambre dès 90 %), Réseau (débits descendant et montant), Avions (nombre et vol le plus proche avec sa route). Ils sont indépendants des tuiles : un widget peut être dans la barre sans tuile sur le bureau, et sa source tourne tant qu'il y est. Réglages › Barre du haut : un interrupteur par widget le met dans la barre (en dernière position) ou l'en retire ; « ← » et « → » le déplacent d'une place. Le réglage `barWidgets` (schéma 7) garde la liste dans l'ordre de la barre.

## Zone de notification (validée)

- Chaque icône est soit dans la barre, soit masquée.
- Le chevron, avec le nombre d'icônes masquées, est à gauche des icônes de la barre. Il ouvre une **liste compacte** juste sous lui : une ligne de 28 px par icône masquée (icône 16 px, nom, poignée). Aucun texte d'aide, aucun bouton.
- **Glisser-déposer** : une ligne glissée vers la barre épingle l'icône ; une icône de la barre glissée vers la liste ou le chevron la masque. La zone cible se cerne de pointillés corail pendant le geste.
- Clic gauche et clic droit sont transmis à l'application, comme sous Windows.

## Dock (validé)

- Coque pleine en pilule : carte opaque, liseré de 1 px, 58 px de haut, rayon 22, flottante à 10 px du bas, centrée.
- Le dock suit le réglage Surfaces (décision du propriétaire, 2026-12-07). En opaque : la pilule ci-dessus. Sous translucide et verre liquide : une plaque de verre, seconde fenêtre native de la taille de la coque qui porte l'acrylique de DWM derrière la fenêtre du dock, coque au rayon 8 (ADR 0007). La coque ne porte que des icônes : sa teinte est plus légère que celle des tuiles et de la barre, pour que le fond flouté se voie (décision du propriétaire, 2026-12-07) : translucide, carte à 30 % ; verre liquide, la base de la matière (clair : la carte ; sombre : #12100c) à 30 %, avec le reflet, le liseré clair et le bord blanc. Le liseré et l'ombre de la plaque détachent le dock d'un fond clair.
- Icônes réelles des applications, 32 px, 12 px d'écart.
- **Loupe** : l'icône sous la souris monte à environ 52 px, ses voisines en dégradé sur 2,6 rangs ; elles dépassent au-dessus de la coque, qui garde sa hauteur. Le nom s'affiche au-dessus de l'icône survolée.
- Application active : trait corail (12 × 3 px) sous l'icône. Autres applications ouvertes : point gris de 4 px.
- **Séparateurs** posés par l'utilisateur : clic droit sur une icône › « Ajouter un séparateur après » ; clic sur un séparateur pour le retirer.
- Une application ouverte non épinglée apparaît après un séparateur automatique, tant qu'elle tourne.
- **Aperçus des fenêtres** (validé, ADR 0016 et 0023) : le pointeur reste 400 ms sur l'icône d'une application qui a au moins une fenêtre, et un panneau s'ouvre au-dessus, centré sur l'icône et gardé dans l'écran ; il se ferme 250 ms après que le pointeur a quitté l'icône et le panneau, ou tout de suite à un clic, un menu ou un glisser. Une carte par fenêtre : titre sur une ligne, image en direct (miniature de Windows, entière, sans déformation) et point corail pour la fenêtre au premier plan. Le pointeur 250 ms sur une carte montre sa fenêtre à sa taille et à sa place réelles, sous le dock, tant qu'il y reste (spec : `docs/superpowers/specs/2026-12-30-dock-window-peek-design.md`). Un clic sur une carte amène sa fenêtre devant, la croix (au survol) demande à cette seule fenêtre de se fermer. Les cartes rétrécissent de 220 à 140 px ; si elles ne tiennent pas dans l'écran, le panneau montre la liste des titres. Maquette : `docs/mockups/berth-dock-previews.html`.
- **Attention et invite UAC en attente** (validé, ADR 0019) : une pastille corail qui bat sur l'icône d'une application dont une fenêtre demande l'attention (clignotement de la barre des tâches), jusqu'à ce que cette fenêtre passe au premier plan ; une invite UAC restée en arrière-plan devient une entrée bouclier qui l'ouvre au clic. L'attention fait revenir un dock masqué, et seule l'invite le fait devant un plein écran. Spec : `docs/superpowers/specs/2026-12-19-dock-attention-design.md` ; maquette : `docs/mockups/berth-dock-attention.html`.
- **Applications de l'écran** (validé, ADR 0020) : avec un dock sur chaque écran, le réglage « Applications ouvertes » laisse chaque dock secondaire ne montrer que les applications ouvertes sur son écran, en plus des épinglées ; le dock principal les montre toujours toutes. Le clic, les aperçus et le menu visent les fenêtres de l'écran du dock, ou toutes s'il n'y en a pas ; « Fermer » ne ferme que celles de cet écran. L'invite UAC reste sur tous les docks. Par défaut, tous les docks montrent tout. Spec : `docs/superpowers/specs/2026-12-22-dock-apps-per-screen-design.md` ; maquette : `docs/mockups/berth-dock-screens.html`.
- « Mouvement réduit » de Windows : pas de transition.

Écarté par le propriétaire : icônes de 44 ou 36 px, icônes brutes dans une coque translucide, application active qui s'élargit avec son nom, icônes serrées, et les solutions sans dock (applis dans la barre, rail au bord, palette seule).

Références : `docs/mockups/berth-proto.dc.html` (sombre) et `docs/mockups/berth-proto-clair.dc.html` (clair), copies des planches interactives du canevas.

## Widgets (première série)

Posés sur le fond d'écran, derrière les fenêtres, en **tuiles carrées** sur une grille stricte (direction B, validée par le propriétaire ; les cartes de la première version et les directions sans tuile, panneau unique et capsules sont écartées). Module : carré de 142 px de large sur 150 de haut, gouttière 14 ; une tuile occupe un ou deux modules en largeur. Tuile : rayon 20, marge intérieure 14, surface selon le réglage. Chacun peut être affiché ou masqué depuis les réglages.

| Widget | Contenu |
|---|---|
| Heure et date | deux tuiles simples : horloge à aiguilles (pivot corail) ; jour de la semaine en corail, grand chiffre du jour, mois |
| Météo | tuile double : lieu, température en grand, état du ciel, pictogramme, trois jours suivants |
| Lecteur de musique | tuile double : pochette en grand (120 px), titre, artiste, progression, précédent / lecture-pause / suivant ; pilote le lecteur en cours de Windows |
| Calendrier | tuile double : nom du mois et numéro de semaine à gauche, mois courant à droite, semaine du lundi au dimanche, jour courant en pastille corail, numéro de semaine |

## Centre de contrôle (disposition validée, habillage refait)

Ouvert par le groupe volume / réseau / batterie de la barre. Panneau de 364 px sous la barre, à droite, rayon 22, fait de modules (fond encre à 6 %, rayon 14, sans bord). Le propriétaire trouvait la première version « trop brut ».

- Module connexions : Réseau et Bluetooth, chacun une pastille ronde de 32 px avec pictogramme, nom et état. Pastille corail quand c'est actif. Variante de référence : **connexion par câble**, « Par câble ».
- Deux modules courts à droite : Mode sombre, Ne pas déranger, même pastille.
- Module Son : nom de la **sortie audio** à droite du titre (déroule la liste, point corail sur la sortie courante), curseur épais de 28 px avec pictogramme et bouton blanc, puis deux liens toujours visibles : **« Mélangeur de volume »** et **« Paramètres du son »**, qui ouvrent ceux de Windows.
- Module Luminosité : même curseur épais.
- Pied Batterie, sous Luminosité, sur une machine qui a une batterie : une ligne de 32 px avec l'icône, le pourcentage, l'état (« En charge », « Branchée », « Sur batterie · environ 3 h 10 », « Batterie faible » en corail sous 20 %) et une roue dentée « Options d'alimentation » vers la page Windows. Elle remplace le module du matin (demande du propriétaire, 2026-12-17 ; [conception](2026-12-17-status-hover-design.md), maquette `docs/mockups/berth-status-hover.html`).
- Bulle d'état sous le pictogramme survolé du bouton d'état (son, réseau ou batterie), même conception et même maquette : elle s'ouvre après 400 ms de pointeur immobile sur le pictogramme et se ferme 250 ms après sa sortie, sans délai d'un pictogramme à l'autre. Deux lignes : « Volume 65 % » et la sortie (« Son coupé » en sourdine) ; « Wi-Fi · nom » ou le nom du câble, avec les débits ↓ et ↑ comme le widget Réseau, « … » tant qu'il n'a rien publié, « Hors ligne » ; « Batterie 72 % » et l'état, en corail sous 20 %. Elle ne prend jamais le focus ni le pointeur, et un clic sur le bouton ouvre toujours le centre de contrôle.

Choix du rédacteur : noms de sorties d'exemple ; pas de choix du micro dans le panneau.

## Réglages

Une fenêtre « Réglages » de 1200 × 800 à l'ouverture, ouverte depuis le menu Berth, qui se redimensionne (940 × 560 au moins), s'agrandit et se place comme celle d'une autre application ([conception](2026-12-22-settings-window-design.md)), avec une **barre latérale** : chaque partie est sa propre page (demande du propriétaire). L'entrée courante porte la teinte corail à 18 %.

| Page | Contenu |
|---|---|
| Apparence | Surfaces : trois cartes à choisir (Opaque, Translucide, Verre liquide), chacune avec un aperçu de la matière |
| Barre du haut | taille en % ; widgets au centre de la barre et leur ordre |
| Dock | taille en %, espacement 4–24 px, loupe au survol |
| Widgets | taille en %, un interrupteur par widget avec une ligne de description |
| Général | lancer Berth au démarrage de Windows ; ouvrir la recherche avec Alt+Espace ; remplacer Alt+Tab ; rappel que la barre Windows revient si Berth s'arrête |
| À propos | logo, nom, version, licence, présentation en une phrase ; état des mises à jour avec « Rechercher » puis « Installer » ; liens vers le code, les notes de version et le signalement d'un problème ; crédits et mentions légales repliés |

Le menu Berth gagne « Quitter Berth ».

## Sélecteur de fenêtres (demande du propriétaire)

Berth peut remplacer l'Alt+Tab de Windows par le sien. Un panneau centré, de la famille des autres panneaux, montre une carte par fenêtre : aperçu, icône, nom ; la carte courante porte l'anneau corail et la teinte à 18 %. Réglage dans Général : « Remplacer Alt+Tab », activé par défaut (choix du rédacteur). La maquette montre l'icône à la place de l'aperçu ; le produit affichera la vraie miniature de la fenêtre.

À construire : interception du raccourci, liste des fenêtres dans l'ordre d'usage, miniatures vivantes, Maj+Alt+Tab, relâchement d'Alt pour valider. Si Berth s'arrête, l'Alt+Tab de Windows reprend sa place.

## Recherche (lot 5)

Décidé le 2026-12-07. Le propriétaire a validé d'avance la spécification et le plan (« Je valide d'avance les spécifications et le plan. Travaille en full autonomie », message relayé par Nova le 2026-12-06). Chaque point ci-dessous a donc été tranché par le rédacteur sur sa recommandation. Les décisions sont consignées dans `.superpowers/sdd/lot-5-ledger.md`.

### Intention

Le lot 2 masque la barre native, et avec elle le bouton Démarrer et la loupe. Avec la recherche de Berth, on lance une application, on ouvre une page de Paramètres ou un fichier, ou on fait un calcul, sans passer par Windows. La maquette en donne la forme : un panneau centré, un champ « Rechercher une application, un fichier, un réglage », des résultats groupés, et dans le menu Berth l'entrée « Rechercher » avec Alt Espace.

### Approches considérées

1. **Sources de Windows, classement par Berth (retenue).** Les applications viennent du dossier « Applications » de Windows (`shell:AppsFolder`, la liste du menu Démarrer : raccourcis et applis du Store). Les fichiers viennent de l'index de Windows Search, déjà tenu par le système. Les réglages sont une liste française écrite dans Berth. Berth ne tient aucun index : la correspondance et le classement sont purs et testés dans `berth-core`.
2. Un index de fichiers à Berth (parcours et surveillance des dossiers de l'utilisateur). Écartée : du disque, de la mémoire et de la surveillance pour refaire ce que Windows Search fait déjà.
3. Tout passer par Windows Search, applications comprises. Écartée : Berth ne maîtriserait plus le classement (sigles, compteur d'ouvertures), et les applis du Store y sont mal décrites.

### Ce que la recherche couvre

| Groupe | Source | Ouvrir (Entrée ou clic) |
|---|---|---|
| Applications | dossier Applications de Windows, lu au démarrage puis relu à l'ouverture si la dernière lecture date de plus de 60 s ; les entrées « Désinstaller… » / « Uninstall… » sont écartées | lance l'application (`shell:AppsFolder\<id>`) |
| Réglages | environ 60 pages de Paramètres, titre français et mots-clés (« wifi », « bluetooth », « écran », « son »…), tenues dans `berth-core` | ouvre la page (`ms-settings:…`) |
| Fichiers | index de Windows Search, nom de fichier contenant chacun des mots tapés, dossiers de l'utilisateur seulement, 5 au plus, les plus récemment modifiés d'abord | ouvre le fichier ; Ctrl+Entrée ouvre son dossier, fichier sélectionné |
| Calcul | `+ − × / ^ %`, parenthèses, virgule ou point décimal, dès que le texte est une expression avec au moins un opérateur | copie le résultat dans le presse-papiers |
| Web | une dernière ligne « Rechercher « … » sur le web » | ouvre Google dans le navigateur par défaut (choix du rédacteur) |

Rien n'est envoyé hors de la machine, sauf quand on choisit la ligne Web. Si le service Windows Search manque ou ne répond pas dans le délai, le groupe Fichiers est absent et le journal le dit ; le reste fonctionne.

### Ouverture

- **Alt+Espace**, raccourci global enregistré par Berth (`RegisterHotKey`), et « Rechercher », avec le raccourci affiché, dans le menu Berth, entre « Réglages de Berth… » et la Corbeille, comme dans la maquette. Alt+Espace quand le panneau est ouvert le ferme.
- La touche Windows seule et Win+S restent à Windows : la recherche n'installe pas de crochet clavier (le seul crochet de Berth ne prend que Win+← → ↑ ↓, voir « Fenêtres »).
- Réglages › Général : un interrupteur « Ouvrir la recherche avec Alt+Espace », activé par défaut. Si une autre application tient déjà Alt+Espace, une ligne le dit sous l'interrupteur : « Alt+Espace est déjà utilisé par une autre application. » L'entrée du menu Berth reste toujours disponible.

### Affichage

- Le panneau de la maquette : 640 px de large, champ de 56 px avec la loupe, rayon 16, la surface et l'ombre des menus de la barre. Une fenêtre `search`, créée cachée au démarrage puis montrée et cachée, pour qu'elle s'ouvre sans attendre.
- Sur l'écran où se trouve la souris, centré horizontalement dans sa zone de travail, le haut de la carte à 22 % de la hauteur de cette zone (200 sur 900 dans la maquette), à l'échelle de l'écran.
- La fenêtre prend la hauteur de son contenu. Lignes de 40 px avec une icône de 22 px, en-têtes de groupe de 12 px en encre 2. 14 lignes au plus.
- Champ vide : « Applications », les six plus ouvertes, complétées par ordre alphabétique.
- En tapant : « Meilleur résultat » en tête (le calcul quand le texte en est un, sinon la meilleure application ou le meilleur réglage ; jamais un fichier, qui arrive après les autres), puis Applications (5 au plus), Réglages (4), Fichiers (5), Calcul (1), Web (1). Le meilleur résultat n'est pas répété dans son groupe. Les fichiers arrivent après les autres : si la sélection n'a pas bougé depuis la dernière frappe, elle revient sur la première ligne ; sinon elle reste sur sa ligne, sans sauter.
- Clavier : ↑ et ↓ déplacent la sélection, Entrée ouvre, Ctrl+Entrée ouvre le dossier d'un fichier, Échap ferme. La sélection revient sur la première ligne à chaque frappe. Un clic ouvre la ligne. Le motif ARIA est celui d'une liste déroulante (combobox avec `aria-activedescendant`).
- Fermeture : Échap, Alt+Espace, un clic ailleurs (perte du focus), ou après avoir ouvert un résultat. Avec Échap ou Alt+Espace, le premier plan revient à la fenêtre qui l'avait avant. Le champ est vidé à chaque ouverture.
- Mouvement réduit : aucune transition.

### Classement

- Texte comparé sans casse ni accents. Ordre des correspondances : nom identique, début du nom, début d'un mot du nom, sigle (« vsc » → Visual Studio Code), mot-clé (réglages), puis suite de lettres dans l'ordre (un mot-clé exact comme « wifi » ne doit pas perdre contre un titre qui contient ces lettres en désordre lointain). Sans aucune correspondance, l'entrée est écartée.
- Chaque ouverture d'une application ou d'un réglage incrémente son compteur, enregistré dans le dossier de données de Berth (`usage.json`, typé et versionné). Le compteur départage et fait monter, sans jamais passer devant une meilleure correspondance de texte. Aucun historique de ce qui est tapé. Les fichiers ne sont pas comptés.

### Architecture

- `berth-core::search` (pur) : entrées, normalisation, correspondance et score, groupes et meilleur résultat, compteurs d'ouverture et leur format, évaluateur de calcul, liste des réglages.
- `berth-shell` : raccourci global (fenêtre de messages, `RegisterHotKey`), lecture du dossier Applications (nom, identifiant, icône), requête de Windows Search, ouverture d'une cible (`ShellExecuteExW`, `AllowSetForegroundWindow`), presse-papiers.
- Application : la fenêtre `search` (création, placement, focus, fermeture), des commandes minces (`search_query`, `search_files`, `search_open`, `search_close`, `search_resize`). Les résultats reviennent à la vue comme valeur de retour de `search_query` et `search_files`, avec le numéro de la requête ; seule l'ouverture du panneau est un événement, `berth://search-open`. La vue ignore toute réponse plus ancienne que sa dernière requête.
- Réglages : `search_hotkey: bool` (défaut vrai), schéma suivant avec migration. Le numéro de version se fixe au rebase sur les lots 2 et 3.

### Hors périmètre du lot 5

Remplacer la touche Windows ou Win+S, un index de fichiers à Berth, la recherche dans le contenu des fichiers, les suggestions du web, un aperçu des résultats, les extensions, la conversion d'unités, l'historique des recherches, « Exécuter en tant qu'administrateur ».

## Tailles en pourcentage (demande du propriétaire)

Barre du haut, dock et widgets ont chacun une taille de 75 à 150 %, par pas de 5. Pour le dock, 100 % vaut des icônes de 32 px (le réglage en pixels disparaît). L'espace réservé à l'écran suit la taille de la barre et du dock.

## Disposition des widgets (exigence du propriétaire)

Les widgets doivent être faciles à ajouter, à placer et à verrouiller, sur n'importe quel écran, par glisser-déposer. Le mécanisme est décrit dans `CLAUDE.md` (registre, grille par écran, mode édition, verrous, écran qui disparaît). Il fait partie du lot 1 ; la maquette du mode édition et de la galerie reste à faire.

Précision du propriétaire : chaque widget se déplace seul, sur une grille, avec alignement. Retenu et vérifié dans l'essai 0.0.4 : une fenêtre par widget ; grille par écran (pas = une tuile + gouttière, à l'échelle de l'écran) ; au lâcher, le widget s'aligne sur la case la plus proche, ou sur la case libre la plus proche si elle est prise ; il change d'écran en gardant l'échelle de l'écran d'arrivée ; la disposition est enregistrée ; un réglage « Verrouiller la disposition » bloque les déplacements.

Décisions du propriétaire (2026-12-06), après relecture du design :
- Un même widget se pose plusieurs fois (par exemple une horloge par écran) ; la disposition est donc une liste d'instances, chacune avec son type, sa taille, son écran et sa case.
- Trois tailles au choix par widget : petite (1 case), large (2 cases en largeur), grande (2 × 2). Planche `docs/mockups/berth-widget-sizes.dc.html`, à valider. Le jour du mois devient la petite taille du calendrier ; l'horloge et la date ne sont plus un seul interrupteur.
- Pas de mode édition à part : on glisse une tuile à tout moment, sauf si la disposition est verrouillée.
- Clic droit sur un widget : Taille, Ajouter un widget, Retirer ce widget, Verrouiller la disposition, Réglages, Quitter Berth. C'est aussi l'accès aux réglages tant que la barre du haut n'existe pas (lot 1).
- Météo : Open-Meteo (sans compte ni clé), ville saisie dans les réglages.

Mes choix pour le lot 1, à corriger si besoin :
- Calendrier : grille du mois seulement, pas de rendez-vous.
- Réglages livrés au lot 1 : Apparence, Widgets, Général (lancement au démarrage), À propos ; les autres pages arrivent avec leur lot.
- Surfaces : opaque, translucide et verre liquide sont livrés au lot 1 pour les widgets, après mesure (ADR 0004).
- Processus de garde : construit et testé au lot 1 (processus tué → il rend la main à Windows, sans relancer Berth), même s'il n'a encore rien à restaurer avant le lot 2.
- Si tous les widgets sont retirés, relancer Berth ouvre les réglages.

## Fenêtres (demande du propriétaire)

- Placement au clavier dans la zone libre entre la barre et le dock, avec une marge réglable (0 à 24 px, 10 par défaut) autour et entre les fenêtres : moitiés (Ctrl Alt ← →), remplir (Ctrl Alt ↑), centrer (Ctrl Alt ↓), quarts (Ctrl Alt U I J K), tiers (Ctrl Alt D F G) et deux tiers (Ctrl Alt R Y), empilés de haut en bas sur un écran vertical, côte à côte sinon. Page « Fenêtres » des réglages.
- Win+← et Win+→ posent aussi les moitiés tant que Berth a coupé l'ancrage de Windows aux bords de l'écran ; Berth les prend par un crochet clavier, Explorer refusant de les céder. Détail : ADR 0011.
- Les quatre Win+flèches changent aussi d'écran (demande du propriétaire, 2026-12-11). Win+← pose la moitié gauche, Win+→ la moitié droite, Win+↑ remplit, Win+↓ centre. Une fenêtre déjà à cette place passe à l'écran voisin dans ce sens : Win+→ depuis la moitié droite la pose dans la moitié gauche de l'écran de droite, Win+← depuis la moitié gauche dans la moitié droite de l'écran de gauche, Win+↑ depuis une fenêtre remplie ou agrandie remplit l'écran du dessus, Win+↓ depuis le centre la centre sur l'écran du dessous. Sans écran dans ce sens, elle ne bouge pas. Win+↑ n'agrandit plus et Win+↓ ne réduit plus tant que Berth tourne ; avec Maj, Ctrl ou Alt, les Win+flèches restent à Windows.
- Placement à la souris (décidé par le propriétaire le 2026-12-07) :
  - glisser une fenêtre par sa barre de titre vers le bord gauche ou droit la pose en moitié sur un écran horizontal, vers un coin en quart, vers le haut la remplit ;
  - sur un écran vertical, le bord gauche ou droit propose le tiers à hauteur du pointeur ; les coins (le huitième haut et bas) gardent les quarts ;
  - un aperçu montre la place avant le lâcher, avec la même marge que le clavier ;
  - Ctrl maintenu pendant le glisser affiche des zones de dépôt sur l'écran du pointeur : chaque zone est dessinée là où la fenêtre atterrira, et la survoler montre sa place exacte, marge comprise. Sur un écran horizontal, les zones sont les deux moitiés ; sur un écran vertical, les trois tiers, et les moitiés haute et basse dans une bande de 240 px logiques autour du milieu. Les coins, « Remplir » et les deux tiers restent au clavier. Relâcher le bouton dans une zone y pose la fenêtre ; relâcher Ctrl rend le glisser normal. Pour annuler, relâcher Ctrl, puis appuyer sur Échap : Ctrl+Échap peut ouvrir le menu Démarrer. Maquette : `docs/mockups/drag-zones.md`.
  - une fenêtre agrandie se tire aussi par sa barre de titre : Windows lui rend sa taille normale et elle suit le pointeur, d'un écran à l'autre et vers les bords (demande du propriétaire, 2026-12-16) ;
  - cela remplace l'ancrage de Windows aux bords de l'écran tant que Berth tourne ; Windows le retrouve quand Berth s'arrête, même brutalement (processus de garde). Détail : ADR 0011.
- Plein écran (F11, vidéo) : la barre de cet écran et le dock se masquent, et reviennent à la sortie. Réglage pour le désactiver.
- Fenêtre agrandie (décidé par le propriétaire le 2026-12-07) :
  - pas de marge : elle va de sous la barre jusqu'en bas de l'écran, et la barre ne recouvre jamais le haut d'une page ;
  - le dock ne lui retire pas de place : il ne réserve plus sa bande et se masque tant que la fenêtre au premier plan de son écran est agrandie ;
  - il revient quand le pointeur touche le bas de l'écran, ou quand plus aucune fenêtre agrandie n'est au premier plan.
- Ctrl Alt ← → restent des moitiés gauche et droite sur un écran vertical. Détail : ADR 0011.

## Version d'essai

`berth-trial` : la maquette posée dans de vraies fenêtres Windows (barre sur chaque écran, dock, widgets, réglages), contenu statique, pour juger le rendu réel avant d'écrire le produit. Code jetable, hors du dépôt.

## Faits techniques établis par le prototype

Version d'essai du 2026-12-06, sur la machine du propriétaire :
- Widgets en fenêtre transparente enfant du bureau : la fenêtre existe, Windows la dit visible, rien n'est dessiné. Écarté.
- Widgets en fenêtre ordinaire tenue en bas de pile : s'affichent. Avec Win+D ils disparaissent ; parade vérifiée dans l'essai 0.0.4 : les passer au-dessus tant que le bureau (`Progman` ou `WorkerW`) est au premier plan, en ignorant nos propres fenêtres (sinon l'état oscille).
- Les widgets doivent être déplaçables (rappel du propriétaire).

Windows 26H2 build 26300, écran principal 3840×2160 à 125 %, écran portrait 2160×3840 à 150 %.

- Réserver l'espace des barres (`SHAppBarMessage`) marche sur les deux écrans.
- Masquer la barre native et la restaurer à la sortie marche ; Windows la réaffiche 2 ou 3 fois dans les premières secondes, il faut la remasquer.
- Une fenêtre espionne de classe `Shell_TrayWnd` reçoit et relaie les messages ; après une diffusion `TaskbarCreated`, environ 18 icônes lues avec leur image.
- Widgets : une fenêtre enfant de `Progman` au-dessus des icônes du bureau, ou une fenêtre ordinaire maintenue en bas de pile, reçoivent les clics. Sous les icônes, aucun clic : écarté.
- Wallpaper Engine tourne sur cette machine.

Essai 0.0.4, vérifié par le banc `tools/win-test` (captures et mesures) :
- Win+D : les cinq widgets restent visibles, sans oscillation ; au retour des fenêtres ils repassent derrière.
- Glisser un widget : alignement sur la grille, évitement d'une case occupée, passage sur l'écran portrait à 150 %.
- F11 dans Chrome : barre de l'écran et dock masqués, barre de l'autre écran intacte, tout revient à la sortie. Windows réaffiche sa barre native à chaque bascule, elle est remasquée en moins d'une seconde.
- Placement : les huit raccourcis posent la fenêtre à 12 px physiques (10 px à 125 %) des bords et des voisines, cadre visible mesuré par DWM.
- Non vérifié : redémarrage d'Explorer, processus tué, jeu en plein écran exclusif, fenêtres qui refusent d'être redimensionnées.

Lot 1, mesuré au banc pendant les tâches 7 à 15 et à la recette du 2026-12-06 (`docs/recette/lot-1.md`), sur Berth 0.1.0 :
- Tuiles, une fenêtre par widget, en bas de pile : une petite tuile opaque fait 194 × 204 px physiques à 125 % (carte 178 × 188 plus la marge de l'ombre) et 231 × 243 à 150 %. Avec l'échelle des widgets à 125 %, elle passe à 240 × 253 sur l'écran à 125 %. Le pas de la grille suit les deux échelles.
- Glisser : le dépôt s'aligne sur la case visée ; sur une case occupée, la tuile va à la case libre la plus proche ; sur l'autre écran, elle prend la taille de cet écran et son identifiant d'écran est enregistré.
- Win+D : les tuiles passent devant tant que le bureau a le premier plan, et repassent en bas de pile quand une autre fenêtre le prend. À la recette, une seule observation de ce retour : le client League of Legends s'est activé seul deux secondes après Win+D. Le second Win+D (retour des fenêtres) a été vu à la tâche 7, pas à la recette.
- Redémarrage d'Explorer : la barre native revient en moins de 10 s. Les tuiles gardent leurs fenêtres et leur place, juste au-dessus de `Progman`, sans relancer Berth.
- Processus tué : la garde le voit en moins de 3 s, journalise `guard: parent exited`, retire son marqueur et s'arrête. Sortie propre : `quit: clean exit` puis `guard: parent exited cleanly`.
- Démarrage avec Windows : seule la valeur `Berth` de HKCU `Run` est écrite ou retirée ; `StartupApproved` n'est jamais touché. Une build de debug n'écrit rien et ne retire que sa propre valeur, `Berth-dev`.
- Instance unique : un second lancement s'arrête et montre Réglages dans le processus en cours, au premier plan. Le verrou porte sur l'identifiant `dev.berth.app`.
- Une build de debug (banc) a sa propre identité, décidée à la compilation : identifiant `dev.berth.app.dev` (verrou d'instance unique et données WebView2 dans `%LOCALAPPDATA%\dev.berth.app.dev`), dossiers `%APPDATA%\Berth-dev` et `%LOCALAPPDATA%\Berth-dev\run` (journal et marqueur de garde), valeur Run `Berth-dev`. Elle tourne à côté du Berth installé sans rien lire ni écrire du sien, et `berth-win stop` n'arrête que l'exécutable du banc. Jusqu'à la revue finale du lot 1, les deux partageaient l'identifiant et les dossiers `Berth`.
- Un clic sur une tuile donne le premier plan à sa WebView2 malgré `WS_EX_NOACTIVATE`. Hors Win+D, la tuile repasse aussitôt en bas de pile et la fenêtre qui avait le premier plan le retrouve (une autre application ou Réglages) ; un clic droit laisse le menu faire de même à sa fermeture.
- Réglages ouverts au démarrage (aucune tuile) : lancés par un processus d'arrière-plan, Windows leur refuse le premier plan ; ils s'ouvrent derrière la fenêtre active.
- Surfaces : translucide et verre liquide s'appliquent à chaud ; la fenêtre se réduit à la carte (coins DWM de 8 px) et reprend sa marge en opaque.
- Météo : à la tâche 13, la tuile montrait la ville choisie et ses données moins de 5 s après le choix ; à la recette, les données de la ville du propriétaire étaient là 6 s après le clic, valeurs identiques à une requête directe à Open-Meteo au même moment. Aucun temps de réponse du service n'a été mesuré en tant que tel. Le géocodage renvoie des homonymes au libellé identique (trois résultats au même libellé « ville, région, pays »).
- Musique : la session média de Windows donne titre, artiste, pochette et position du lecteur en cours. Lecture/pause et suivant agissent aussitôt. « Précédent » suit la règle du lecteur, qui repart du début du titre.
- Installeur NSIS par utilisateur : 3,6 Mio, installé dans `%LOCALAPPDATA%\Berth`, le même dossier que les journaux (`run\`).
- Toujours non vérifié : plein écran exclusif, changement d'échelle de Windows à chaud, veille, fin de session, effets de transparence désactivés, autres builds de Windows.

Lot 2, mesuré au banc pendant les tâches 10 à 15 et à la recette du 2026-12-07 (`docs/recette/lot-2.md`), sur le build de debug puis sur la release installée :
- Barres : une app bar (`SHAppBarMessage`) par écran, à y = 0. À 100 % : 40 px physiques sur l'écran à 125 %, 48 px sur l'écran à 150 % ; à 150 % : 60 et 72 px. Les zones de travail commencent sous elles et les tuiles se rangent dessous.
- Windows peut déplacer une app bar après l'avoir accordée : après une relance rapide, et après un changement de taille à chaud, la barre s'est retrouvée plus bas que la zone accordée (40 px après une relance rapide, 60 px après le passage à 150 %). Deux parades : replacer la barre quand elle s'affiche, et ramener chaque déplacement (`WM_WINDOWPOSCHANGING`) sur l'origine accordée.
- Pas de boucle de placement : quelques `ABM_SETPOS` à l'ouverture d'un menu, puis le calme.
- Changement d'échelle de Windows à chaud, sur le portrait (150 → 125 → 150 %) : la barre passe de 48 à 40 px et revient ; la réserve suit.
- Barre native : masquée par le masquage automatique et remasquée chaque fois que Windows la réaffiche, en 10 à 30 ms ; rendue à la sortie, par la garde (processus tué, moins de 3 s) et par `--restore`, même sans marqueur.
- Redémarrage d'Explorer : reprise silencieuse. Barre native remasquée, réserves refaites, fenêtre espionne reprise et icônes recueillies de nouveau (18 sur cette machine), sans relancer Berth.
- Plein écran (F11 dans Edge, vidéo) : la barre de cet écran se masque, l'autre reste ; tout revient à la sortie.
- Win+D : les barres restent, les tuiles passent devant.
- Zone de notification : la fenêtre espionne reçoit les icônes. Une icône se nomme par la première ligne de son infobulle, sinon par la description de son exécutable. Certaines icônes propres à l'Explorateur (volume, micro, Bluetooth) arrivent sans message de rappel : aucun clic ne les atteint, elles sont écartées de la liste.
- Le clic droit sur une icône ouvre le menu de son application. Ce menu prend le clavier : à sa fermeture, Windows donne le premier plan à une autre fenêtre et refuse de le rendre à Berth (vu deux fois, menu Win32 et menu dessiné par l'application). La liste se replie alors : `EVENT_SYSTEM_MENUPOPUPEND`, ou une autre application au premier plan, met fin à sa tenue.
- Les Paramètres rapides (Win+A) s'ouvrent en bas de l'écran même quand la barre native est masquée, loin de la barre du haut : le groupe d'état ouvre plutôt des pages de Paramètres (`ms-settings:`).
- Une fenêtre ouverte par Berth depuis sa barre (Réglages) arrive au premier plan si elle s'ouvre pendant que la barre le détient encore ; ouverte après la fermeture du menu, qui rend le premier plan à la fenêtre d'avant, elle arrivait derrière.
- La release n'ouvre aucune console ; la valeur Run `Berth` lance le Berth installé.

Centre de contrôle (lot 4, mesuré le 2026-12-07, `docs/recette/lot-4.md`) :
- Le panneau est dessiné dans la fenêtre de la barre, qui grandit de 560 px logiques : 3840 × 740 à 125 %, 2160 × 888 à 150 %.
- La sortie par défaut change par `IPolicyConfig` (non documenté) depuis le fil d'état (MTA) ; la liste suit.
- Ne pas déranger se lit par WNF ; l'écrire ne change pas le réglage de Windows : la pastille ouvre la page Notifications.
- Luminosité : les deux écrans de cette machine acceptent DDC/CI (min 0, max 100) ; environ 60 ms par lecture ou écriture, sur un fil à part.
- Une page des Paramètres ouverte depuis le panneau arrive devant si le panneau se replie sans rendre le premier plan à la fenêtre d'avant.
- Toujours non vérifié : plein écran exclusif, veille, verrouillage, fin de session réelle, session à distance, processus élevés, écran débranché en cours de route, batterie.

Lot 3 (dock) : à écrire après la recette (`docs/recette/lot-3.md`, tâche 13). Déjà établi au banc : Explorer remonte au-dessus de sa propre réserve une fenêtre d'app bar cachée déjà posée sur sa bande quand on la montre (ADR 0007).

Lot 5, mesuré pendant la tâche 7 (sonde `examples/probe/search.rs`) et à la recette du 2026-12-07 (`docs/recette/lot-5.md`), sur la release installée de l'intégration des lots 2 à 5 :
- Applications : 199 lues en 2,85 s, toutes avec une icône de 48 px. La liste se relit à l'ouverture si la précédente a plus de 60 s.
- Fichiers : une requête à l'index prend environ 120 ms (de 91 à 237 ms), une seule lettre 1,7 s ; d'où le seuil de deux caractères. À la frappe rapide, trois requêtes ont dépassé 2 s : elles n'ont laissé qu'une ligne de journal, et les suivantes ont eu leurs fichiers.
- Alt+Espace était libre sur la machine.
- Panneau : centré sur l'écran du pointeur, à son échelle (fenêtre de 860 px de large à 125 %, 1032 px à 150 %). Il ne grandit que vers le bas, et la carte ne bouge d'aucun pixel quand le nombre de lignes change (1 800 captures par écran).
- Calcul : Entrée copie le résultat et rend le premier plan à la fenêtre d'avant.

## Lots

Ordre demandé par le propriétaire : les widgets en premier.

| Lot | Contenu |
|---|---|
| 1 | Socle (processus, écrans, réglages, processus de garde) et widgets : heure et date, météo, lecteur de musique, calendrier |
| 2 | Barre du haut et zone de notification, masquage / restauration de la barre native |
| 3 | Dock |
| 4 | Centre de contrôle |
| 5 | Recherche |
| 6 | Fenêtres : placement au clavier et à la souris avec marge, fenêtre agrandie sur toute la hauteur sous la barre |
| 6 bis | Tiers pour les écrans verticaux, zones de dépôt sous Ctrl |

Chaque lot a son plan.

## Laissé au constructeur

Découpage en modules, format du fichier de réglages, tests, détail des animations au-delà de ce qui est décrit.

## Ouvert (au propriétaire)

4. Comportement au redémarrage d'Explorer. **Tranché le 2026-12-06 : A**, reprise silencieuse (lot 2).
5. Réordonner les icônes du dock et de la barre par glisser, et le contenu du clic droit du dock. **Tranché le 2026-12-06 : 1A, 2A, 3A, 4A** (lot 3).
   - Dock : oui, par glisser le long du dock ; glisser une application ouverte non épinglée dans la partie épinglée l'épingle à cet endroit ; glisser hors du dock ne retire rien.
   - Zone de notification : pas de réordonnancement au lot 3.
   - Clic droit sur une icône : en-tête au nom de l'application, ses fenêtres ouvertes, « Nouvelle fenêtre », « Ajouter un séparateur après » ou « Retirer le séparateur », « Garder dans le dock » ou « Désépingler du dock », « Fermer » si elle a des fenêtres. Clic droit sur le fond du dock : « Réglages du dock… ».
   - Un seul dock, sur l'écran principal.
- Luminosité : les écrans externes ne se règlent que s'ils acceptent DDC/CI. **Mesuré le 2026-12-07 (lot 4)** : les deux écrans l'acceptent ; un écran sans DDC/CI affiche « Indisponible ».
