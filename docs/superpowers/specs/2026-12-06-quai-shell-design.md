# Quai — design du bureau (barre, dock, zone de notification)

Date : 2026-12-06 · État : identité, dock et zone de notification validés ; points ouverts listés en fin de document.
« Quai » est un nom de travail.

## Intention

Un projet personnel, pour le plaisir de le construire : remplacer la barre des tâches de Windows 11 par un bureau organisé comme macOS, avec l'identité visuelle de Ledge. Des équivalents existent (Seelen UI, MyDockFinder, YASB, Zebar) ; on ne part pas d'eux.

## Buts

- Barre fine en haut de chaque écran, dock en bas, widgets posés sur le fond d'écran, centre de contrôle, recherche.
- Tous les écrans dès la première version.
- L'île Ledge garde sa place au centre, en haut.

## Hors périmètre

- Les vrais menus de l'application active dans la barre (Fichier, Édition…).
- Tuiles de fenêtres, bureaux virtuels maison, remplacement d'Alt+Tab.
- Moteur de thèmes, widgets de tiers.
- Remplacer explorer.exe : on masque seulement sa barre.

## À éviter absolument

Laisser Windows sans barre des tâches après un plantage. La barre native est restaurée à la sortie, au plantage (processus de garde) et au démarrage suivant.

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

Rayons 8 / 10 / 12 / 16, police Geist. Ce qui est propre à Quai (hauteur de barre, tailles du dock) vit dans une couche à part qui dérive de ces jetons ; rien n'est ajouté au design system.

## Barre du haut

- 32 px, sur chaque écran, réserve son espace (une fenêtre agrandie s'arrête dessous).
- Gauche : menu Quai, puis icône et nom de l'application active, puis « Fenêtre », « Aide ».
- Menu Quai : À propos, Réglages, Rechercher, **Ouvrir / Vider la Corbeille**, Verrouiller, Veille, Redémarrer, Éteindre. La Corbeille n'est nulle part ailleurs.
- Menu de l'application : Réduire, Agrandir, Plein écran, Ancrer à gauche / à droite, Fermer la fenêtre, Quitter.
- Droite : zone de notification, puis volume / réseau / batterie (dessinés par Quai, ouvrent le centre de contrôle), puis date et heure.

## Zone de notification (validée)

- Chaque icône est soit dans la barre, soit masquée.
- Le chevron, avec le nombre d'icônes masquées, est à gauche des icônes de la barre. Il ouvre une **liste compacte** juste sous lui : une ligne de 28 px par icône masquée (icône 16 px, nom, poignée). Aucun texte d'aide, aucun bouton.
- **Glisser-déposer** : une ligne glissée vers la barre épingle l'icône ; une icône de la barre glissée vers la liste ou le chevron la masque. La zone cible se cerne de pointillés corail pendant le geste.
- Clic gauche et clic droit sont transmis à l'application, comme sous Windows.

## Dock (validé)

- Coque pleine en pilule : carte opaque, liseré de 1 px, 58 px de haut, rayon 22, flottante à 10 px du bas, centrée.
- Icônes réelles des applications, 32 px, 12 px d'écart.
- **Loupe** : l'icône sous la souris monte à environ 52 px, ses voisines en dégradé sur 2,6 rangs ; elles dépassent au-dessus de la coque, qui garde sa hauteur. Le nom s'affiche au-dessus de l'icône survolée.
- Application active : trait corail (12 × 3 px) sous l'icône. Autres applications ouvertes : point gris de 4 px.
- **Séparateurs** posés par l'utilisateur : clic droit sur une icône › « Ajouter un séparateur après » ; clic sur un séparateur pour le retirer.
- Une application ouverte non épinglée apparaît après un séparateur automatique, tant qu'elle tourne.
- « Mouvement réduit » de Windows : pas de transition.

Écarté par le propriétaire : icônes de 44 ou 36 px, icônes brutes dans une coque translucide, application active qui s'élargit avec son nom, icônes serrées, et les solutions sans dock (applis dans la barre, rail au bord, palette seule).

Référence : `docs/mockups/quai-proto.dc.html` (copie de la planche interactive du canevas).

## Faits techniques établis par le prototype

Windows 26H2 build 26300, écran principal 3840×2160 à 125 %, écran portrait 2160×3840 à 150 %.

- Réserver l'espace des barres (`SHAppBarMessage`) marche sur les deux écrans.
- Masquer la barre native et la restaurer à la sortie marche ; Windows la réaffiche 2 ou 3 fois dans les premières secondes, il faut la remasquer.
- Une fenêtre espionne de classe `Shell_TrayWnd` reçoit et relaie les messages ; après une diffusion `TaskbarCreated`, environ 18 icônes lues avec leur image.
- Widgets : une fenêtre enfant de `Progman` au-dessus des icônes du bureau, ou une fenêtre ordinaire maintenue en bas de pile, reçoivent les clics. Sous les icônes, aucun clic : écarté.
- Wallpaper Engine tourne sur cette machine.

## Lots

| Lot | Contenu |
|---|---|
| 1 | Socle, écrans, masquage / restauration, barre du haut, zone de notification |
| 2 | Dock |
| 3 | Widgets sur le bureau |
| 4 | Centre de contrôle |
| 5 | Recherche |

Chaque lot a son plan. Les lots 2 à 5 sont indépendants une fois le lot 1 posé.

## Laissé au constructeur

Découpage en modules, format du fichier de réglages, tests, détail des animations au-delà de ce qui est décrit.

## Ouvert (au propriétaire)

1. Quai porte-t-il la marque Ledge (logos, bots) ou seulement le cœur neutre avec le corail ?
2. L'île Ledge : 8 px sous la barre (maquette actuelle) ou logée dans la barre ?
3. Barre du haut, panneaux et widgets : translucides (maquette actuelle, ajout de la maquette) ou opaques comme Ledge et comme le dock ?
4. Widgets : enfant du bureau ou fenêtre en bas de pile ; dépend de ce qui s'affiche bien et survit à Win+D sur la machine.
5. La barre native revient-elle seule quand le processus est tué ; comportement au redémarrage d'Explorer.
6. Réordonner les icônes du dock et de la barre par glisser, et le contenu du clic droit du dock.
