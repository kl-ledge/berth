# Berth — « Démarrer » dans la barre et icône Netflix

Date : 2026-12-29 · État : validée par le propriétaire le 2026-12-29 (barre : approche A).

Maquette : [`docs/mockups/berth-start-netflix.html`](../../mockups/berth-start-netflix.html) (aujourd'hui et proposition, clair et sombre).

## Intention

Demandes du propriétaire, le 2026-12-29 :

1. Touche Windows : la barre affiche « Microsoft® Windows® Operating System » comme application. Changer ce nom.
2. Netflix en lecture : le widget Musique doit montrer l'icône Netflix.

## Constats (PC du propriétaire, Windows 10.0.26300)

- `SearchHost.exe` n'a pas de `FileDescription` : `display_name` (`berth-shell/src/app_info/version.rs`) prend alors son `ProductName`, « Microsoft® Windows® Operating System ». `StartMenuExperienceHost.exe` donnerait « Windows Start Experience Host ». Le nom vu par le propriétaire désigne donc `SearchHost.exe`, dont le champ de recherche est dans le menu Démarrer.
- La barre propose alors « Fenêtre », « Aide » et le menu d'application (« Réduire », « Quitter l'application »…) sur ce processus de Windows.
- Netflix dans Chrome, lu dans la session multimédia : source `Chrome`, titre « Netflix », ni artiste, ni album, ni pochette. Position et durée sont fournies, lecture/pause est permis, précédent et suivant ne le sont pas.

## Comportement

### Barre

- Quand `SearchHost.exe` ou `StartMenuExperienceHost.exe` est devant, la barre montre le logo Windows et « Démarrer », sans « Fenêtre » ni « Aide ». Comme « Bureau », ce nom n'ouvre rien, et aucune action d'application ne vise ce processus.
- Le même nom vaut pour la recherche de Windows (Win+S) : c'est le même processus, Berth ne distingue pas les deux.
- À la fermeture du menu, la barre reprend le nom de la fenêtre qui revient devant, comme aujourd'hui.

### Netflix

- Règle : titre exactement « Netflix », artiste vide et aucune pochette. L'icône (le N rouge sur carré noir) remplace alors le carré vide, dans les trois tailles du widget et dans la barre, aux tailles et arrondis de la pochette.
- Une vraie pochette, si le lecteur en donne une, passe toujours avant.
- L'icône est décorative : le titre dit déjà « Netflix ».

## Non-objectifs

- Le titre du film ou de la série : Chrome ne le transmet pas.
- YouTube, Prime Video, Disney+ et les autres services.
- L'application Netflix de Windows : elle n'est pas installée sur ce PC, son comportement n'est pas vérifié.
- Griser « précédent » et « suivant » quand le lecteur les refuse.
- Le nom des réglages rapides et des notifications (`ShellExperienceHost.exe`).

## Approches

### Barre

- **A. « Démarrer » avec le logo Windows (retenue par le propriétaire).** Dit ce qui est devant, comme « Bureau ». Il faut un état de plus dans l'instantané.
- **B. Garder l'application précédente**, comme pour Alt+Tab (`is_shell_helper`). Presque rien à écrire, mais la barre nomme une application qui n'a plus le clavier.
- Écartée : changer seulement le nom dans `display_name`. « Quitter l'application » viserait toujours un processus de Windows.

### Netflix

- **Dans la vue (retenue par l'auteur de la spec).** Titre, artiste et pochette sont déjà dans l'instantané : ni Rust ni contrat à changer. Contrepartie : un morceau intitulé « Netflix », sans artiste ni pochette, serait pris pour Netflix.
- Écartée : ajouter la source (`SourceAppUserModelId`) à l'instantané. Elle vaut `Chrome` ici et ne dit donc rien de Netflix.

## Construction (choix de l'auteur de la spec)

- `berth-shell` : une fonction publique, bâtie sur `is_shell_host`, dit si une fenêtre est celle du menu Démarrer.
- `foreground.rs` : cette fenêtre s'enregistre sans cible d'action, comme le bureau, mais avec un état « Démarrer » distinct dans l'instantané. Le type TypeScript suit.
- `LeftMenus.tsx` : la branche « Démarrer », à côté de celle de « Bureau ». Le logo Windows est dessiné dans `icons.tsx`.
- `packages/widgets/src/music` : la règle Netflix et son icône, en un seul endroit, utilisées par `Music.tsx` et `MusicBar.tsx`. SVG intégré, aucun chargement réseau.

## Vérification

- Rust : les deux exécutables donnent « Démarrer » sans cible d'action ; l'application suivante reprend sa place.
- Vitest : la barre sur « Démarrer » (pas de menus, ← et → depuis le menu Berth) ; Netflix avec et sans pochette, avec un artiste, dans les trois tailles et dans la barre.
- Sur le PC du propriétaire : touche Windows, Win+S, retour à l'application ; Netflix en lecture puis en pause.
