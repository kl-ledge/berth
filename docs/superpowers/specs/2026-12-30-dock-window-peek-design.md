# Berth — la fenêtre en grand au survol de son aperçu

Date : 2026-12-30 · État : validée par le propriétaire le 2026-12-30.

Complète [`2026-12-16-dock-window-previews-design.md`](2026-12-16-dock-window-previews-design.md) et l'ADR 0016. Remplace deux points de cette spec : le seuil de deux fenêtres, et le non-objectif « montrer la fenêtre en grand au survol de sa carte ».

## Intention

Dans la barre des tâches de Windows, passer sur une petite preview affiche la fenêtre tant que le pointeur y reste. Le propriétaire veut ce comportement dans le dock.

## Objectifs

- Une application avec une seule fenêtre ouvre aussi le panneau, après les mêmes 400 ms. Fermer une fenêtre par sa croix ne ferme le panneau que s'il n'en reste aucune.
- Pointeur sur une carte, ou sur une ligne de la liste des titres : la fenêtre s'affiche à sa taille et à sa place réelles, par-dessus les autres fenêtres, sous le dock, son panneau et la barre.
- Passer à une autre carte change de fenêtre. Quitter les cartes, ou fermer le panneau, rend l'écran tel qu'il était.
- Clic sur la carte : la fenêtre vient devant, comme aujourd'hui, sans clignotement entre l'image et la vraie fenêtre.
- Une fenêtre réduite s'affiche là où elle se rouvrirait, et reste réduite.

## Non-objectifs

- Rendre les autres fenêtres transparentes, comme le fait Windows.
- Un réglage pour désactiver l'affichage en grand, et la navigation au clavier.

## À éviter

- Prendre le focus, ou déplacer, restaurer ou réordonner la vraie fenêtre pendant le survol.
- Laisser une image orpheline à l'écran.
- Lire, garder ou journaliser le contenu des fenêtres.

## Approches

- **Retenue : miniature DWM à taille réelle**, dans une fenêtre native vide posée à l'emplacement de la source. Fonctions documentées, déjà utilisées par le panneau. En contrepartie, les autres fenêtres sont recouvertes, pas transparentes.
- Écartée : l'aperçu natif de Windows (`DwmpActivateLivePreview`). Effet identique à Windows, mais fonction non documentée, qu'une mise à jour peut casser.
- Écartée : amener la vraie fenêtre devant, puis la remettre. Cela change l'ordre des fenêtres et oblige à restaurer celles qui sont réduites.

## Conception

1. **`berth-core`** : le seuil passe à une fenêtre. Une fonction pure décide quand l'image paraît, change et disparaît, à partir de la carte survolée et de l'heure.
2. **`berth-shell`** : la fenêtre de l'image, sur le modèle de `Plate` (sans focus, traversée par les clics), avec une `Thumbnail`. S'y ajoute la lecture de l'emplacement de restauration d'une fenêtre réduite, agrandie ou non. L'image d'une fenêtre agrandie est coupée au bord de son écran.
3. **Ordre des fenêtres** : l'image se place sous les docks, leurs plaques de verre et les barres. La glisser juste sous le panneau pourrait couvrir le dock ; juste sous le dock, cacher son verre.
4. **Vue** : elle signale la carte survolée par son id. Rust tient l'état ; un id périmé est refusé.
5. **Fin** : l'image disparaît avec le panneau (menu, glisser, dock caché, fenêtre source fermée). Après un clic, elle reste jusqu'à ce que la fenêtre soit devant, avec une durée maximale.
6. **Documentation** : ADR 0022, et la section « Dock » de la spec du bureau.

Choix proposés : 250 ms sur la première carte avant l'affichage, pour ne rien déclencher en allant vers la croix ou en traversant le panneau ; ensuite, changement immédiat d'une carte à l'autre ; fondu court à l'apparition, absent si les animations sont coupées. Si Windows refuse l'image d'une fenêtre (application lancée en administrateur, par exemple), rien ne s'affiche en grand.

## Vérification

- Tests automatiques : seuil, délais, changement de carte, fermeture, id périmé, emplacement d'une fenêtre réduite, vue React.
- Sur le PC du propriétaire, avec son accord : fenêtre recouverte, réduite, agrandie ; second écran et 125 / 150 % ; frappe dans une autre fenêtre pendant le survol ; clic sur la carte ; dock en verre.

## Laissé au constructeur

- Les noms, le découpage des fichiers, et l'ajustement des délais à l'usage.
