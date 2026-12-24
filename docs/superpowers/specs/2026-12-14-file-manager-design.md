# Berth — gestionnaire de fichiers au choix

Date : 2026-12-14 · État : approche A, case masquable (1b) et repli signalé choisis par le propriétaire le 2026-12-14 ; design relu, en attente de validation.

## Intention

Le dock démarre avec l'Explorateur de fichiers épinglé. Le propriétaire utilise Total Commander et veut que cette place soit celle de *son* gestionnaire de fichiers, choisi dans les réglages, comme le Finder sur macOS. Berth est public : le réglage doit accepter n'importe quel gestionnaire, pas seulement Total Commander.

Le même réglage sert partout où Berth ouvre un dossier ou montre un fichier dans son dossier (la recherche aujourd'hui).

## État actuel (main 7da5f01, v0.7.0)

- Le dock par défaut est une seule épingle ordinaire : `DockEntry::App { key: "exe:c:\\windows\\explorer.exe", name: "Explorateur de fichiers", target: "C:\\Windows\\explorer.exe" }` (`crates/berth-core/src/dock/mod.rs`, `default_dock`). Rien ne la distingue des autres : on peut la désépingler.
- Les fenêtres de dossier sont rangées sous la clé `exe:c:\windows\explorer.exe` (`berth-shell/src/task_windows.rs`, `identify` : un processus qui n'est pas `ApplicationFrameHost` est identifié par son exécutable). Une fenêtre de Total Commander aurait la clé `exe:<chemin de TOTALCMD64.EXE>`.
- Un clic sur une app du dock : `Core::dock_target(key)` donne la cible, `berth_shell::launch(&Launch::File(target))` la lance (`apps/berth/src-tauri/src/dock/running/actions.rs`).
- La recherche : « ouvrir le dossier » d'un fichier passe par `Launch::Reveal(path)`, soit `explorer.exe /select,"<chemin>"` (`berth-shell/src/launch.rs`, `shell_target`, avec ses règles : `"` refusé, `\` final retiré). Un résultat « application » File Explorer passe par `Launch::App("Microsoft.Windows.Explorer")`, soit `explorer.exe`.
- Réglages en version 8 (`SETTINGS_VERSION`). Jusqu'ici chaque version n'a fait qu'ajouter des champs, lus avec leur valeur par défaut (`settings/migrate.rs`).
- Page « Dock » des réglages : Taille, Espacement, Loupe au survol (`apps/berth/src/views/settings/pages/Dock.tsx`).
- Le clic droit d'une icône du dock propose « Garder dans le dock » / « Désépingler du dock » (spec du bureau, point 5).

## Objectifs

- Une case « Fichiers » dans le dock : elle ne se désépingle pas, elle se déplace et accepte un séparateur comme les autres. Seul l'interrupteur « Afficher dans le dock » des réglages la masque (décision du propriétaire, 1b).
- Son programme vient d'un réglage « Gestionnaire de fichiers » : Explorateur (par défaut), Total Commander, ou Personnalisé.
- Les fenêtres du gestionnaire choisi s'affichent sous cette case (point lumineux, liste des fenêtres, clic qui ramène ou réduit), comme pour une app épinglée.
- La recherche montre un fichier dans son dossier avec le gestionnaire choisi.

## Non-objectifs

- Intercepter Win+E, ou changer le programme par défaut des dossiers dans Windows (registre). Hors de Berth, Windows continue d'ouvrir l'Explorateur.
- Les dossiers ouverts depuis une autre application.
- Plusieurs gestionnaires à la fois.

## Anti-objectifs

- Un clic sur la case qui ne fait rien : un gestionnaire introuvable ne doit pas laisser l'utilisateur sans explorateur.
- Un chemin qui, glissé dans la ligne de commande, en change le sens (guillemets, `\` final), comme le fait déjà la règle de `Launch::Reveal`.
- Perdre la case sans l'avoir voulu : seul l'interrupteur « Afficher dans le dock » la retire ; ni une migration, ni un glisser, ni un changement de gestionnaire.
- Imposer une icône : un utilisateur qui avait retiré l'Explorateur de son dock ne la voit pas revenir avec la mise à jour.
- Changer le comportement d'un utilisateur qui garde l'Explorateur : il ne doit voir aucune différence.

## Approches

| | Approche | Ce qu'elle donne | Ce qu'elle coûte |
| --- | --- | --- | --- |
| **A (choisie)** | Un nouveau type de case du dock, `files`, sans données propres : nom, icône, clé et programme viennent du réglage | Le dock sait que c'est la case Fichiers ; une seule source de vérité ; le menu s'adapte | Un type de plus là où le dock lit ses cases (vue, réordonnancement, menu, normalisation) |
| B | L'épingle reste `App`, avec une étiquette de rôle ; changer le réglage réécrit sa clé, son nom, sa cible | Moins de code dans le dock | Deux copies de la même information qui peuvent diverger ; le refus de désépingler devient un cas spécial d'`App` |
| C (écartée) | Le réglage ne change que la cible de l'épingle par défaut | Presque rien à écrire | Pas de case permanente : contraire à la demande |

Le propriétaire a choisi A le 2026-12-14.

## Design

### Le réglage `fileManager`

Nouveau champ de `Settings`, version 10 (la 9 a été prise par `dockScreens`, #82, fusionnée pendant ce travail) :

```json
"fileManager": { "kind": "explorer" }
"fileManager": { "kind": "totalCommander", "exe": "C:\\Program Files\\totalcmd\\TOTALCMD64.EXE" }
"fileManager": { "kind": "hold", "exe": "C:\\Users\\moi\\AppData\\Local\\Hold\\hold.exe" }
"fileManager": { "kind": "custom", "name": "Directory Opus", "exe": "C:\\…\\dopus.exe",
                 "openArgs": "\"{chemin}\"", "revealArgs": "/select \"{chemin}\"" }
```

**Hold, ajouté le 2026-12-24** (réglages version 20 ; spec dans le dépôt de Hold, `docs/specs/2026-12-24-hold-lot-7-design.md`) : ouvrir un dossier passe `"<dossier>"`, le montrer passe `--select "<chemin>"`. Son programme se trouve par `InstallLocation` sous `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Hold`, puis dans `%LOCALAPPDATA%\Hold`.

Par défaut `explorer`. Le jeton `{chemin}` est en français parce que l'utilisateur l'écrit lui-même.

Ce que lance chaque gestionnaire. Le calcul est une fonction pure de `berth-core`, testée sur tous les OS ; elle renvoie un exécutable et ses paramètres :

| Action | Explorateur | Total Commander | Personnalisé |
| --- | --- | --- | --- |
| Lancer (clic sans fenêtre, « Nouvelle fenêtre ») | `explorer.exe` | `<exe>` | `<exe>` |
| Ouvrir un dossier | `explorer.exe "<dossier>"` | `<exe> /O /T /L="<dossier>"` | `<exe> <openArgs>` |
| Montrer un fichier | `explorer.exe /select,"<fichier>"` (règle actuelle) | `<exe> /O /T /L="<fichier>"` | `<exe> <revealArgs>`, ou « ouvrir le dossier » du fichier si `revealArgs` est vide |

Total Commander : `/O` réutilise l'instance ouverte, `/T` ouvre un onglet, `/L=` vise le panneau gauche. Donner un fichier à `/L=` doit placer le curseur dessus. **À vérifier au banc** ; si ce n'est pas le cas, montrer un fichier ouvre son dossier.

Règles sur le chemin, communes aux trois gestionnaires et reprises de `Launch::Reveal` : un chemin contenant `"` est refusé, le `\` final est retiré. Le chemin remplace chaque `{chemin}` tel quel : c'est au modèle de l'entourer de guillemets, et les préréglages le font.

### La case `files` du dock

- Nouveau variant `DockEntry::Files`, sérialisé `{"kind":"files"}`, sans données.
- Sa clé est celle du gestionnaire : `AppKey::exe(<exe>)` (`exe:c:\windows\explorer.exe` pour l'Explorateur). Les fenêtres de dossier, ou de Total Commander, s'y rattachent donc sans changer le regroupement des fenêtres.
- Son nom : « Explorateur de fichiers », « Total Commander », ou le `name` du gestionnaire personnalisé (le nom de l'exécutable s'il est vide). Son icône : celle de l'exécutable, lue comme celle d'une épingle.
- Le dock en contient au plus une, et sa présence *est* l'interrupteur « Afficher dans le dock » : pas de booléen à part, une seule source de vérité. Allumer l'interrupteur ajoute la case en tête ; l'éteindre la retire (sa place est perdue, c'est accepté). La normalisation (`dock::normalize`) garde la première s'il y en a plusieurs et, quand la case est là, retire toute épingle `App` de même clé : épingler Total Commander puis le choisir comme gestionnaire ne donne pas deux icônes. Case masquée, une épingle `App` du gestionnaire reste une épingle ordinaire.
- Case masquée ou non, le réglage sert à la recherche.
- `dock_pin(key, false)` sur la case est refusé par le cœur. Son menu de clic droit n'a ni « Désépingler du dock » ni « Garder dans le dock ». Il garde l'en-tête, les fenêtres, « Nouvelle fenêtre », le séparateur et « Fermer ».
- `dock_target(key)` sur la case renvoie la commande « Lancer » du gestionnaire.
- Changer de gestionnaire garde la case à sa place ; seules sa clé, son nom et son icône changent.

### Migration 9 → 10

Première migration qui transforme une donnée au lieu d'en ajouter une. L'épingle `App` de clé `exe:c:\windows\explorer.exe` devient la case `files`, à la même place. Sans cette épingle (l'utilisateur l'avait retirée), aucune case n'est ajoutée : l'interrupteur « Afficher dans le dock » est éteint chez lui. `fileManager` prend sa valeur par défaut. `default_dock()` renvoie `[DockEntry::Files]` : une nouvelle installation a la case.

### Lancer une commande

`berth-shell` gagne un moyen de lancer un exécutable avec ses paramètres (`ShellExecuteExW` avec `lpParameters`, comme `Launch::Reveal` aujourd'hui) et ne décide de rien : il exécute la commande calculée par le cœur.

Si le gestionnaire ne démarre pas (exécutable introuvable), Berth lance la même action avec l'Explorateur et écrit une ligne au journal ; la page Dock affiche « Programme introuvable » sous le champ Programme (décision du propriétaire). Pas de notification à l'écran : Berth n'en a pas.

Limites connues, acceptées :
- la fenêtre de l'Explorateur ouverte par le repli ne se range pas sous la case, dont la clé est celle du gestionnaire ;
- un programme qui démarre puis se ferme aussitôt n'est pas rattrapé : `ShellExecuteExW` ne signale que l'échec du démarrage.

### Recherche

- « Ouvrir le dossier » d'un fichier → l'action « Montrer un fichier » du gestionnaire.
- Le résultat « application » File Explorer reste l'Explorateur : c'est l'application qu'on a cherchée.
- La recherche de fichiers ne renvoie que des fichiers (`CreateFileQueryWithOptions` sur le profil) : aucun résultat dossier n'est à rediriger. L'action « Ouvrir un dossier » ne sert qu'au gestionnaire personnalisé sans `revealArgs`.

### Page « Dock » des réglages

Un groupe de plus, sous la loupe :

```
Gestionnaire de fichiers   [ Total Commander       ▾ ]
Afficher dans le dock      [●]
                            Explorateur de fichiers
                            Total Commander
                            Personnalisé

  (Total Commander)
  Programme                 [ C:\Program Files\totalcmd\TOTALCMD64.EXE ]

  (Personnalisé)
  Nom                       [ Directory Opus ]
  Programme                 [ C:\…\dopus.exe ]
  Ouvrir un dossier         [ "{chemin}" ]
  Montrer un fichier        [ /select "{chemin}" ]
  {chemin} est remplacé par le dossier ou le fichier.
```

Quand on choisit Total Commander, le champ Programme est prérempli s'il est trouvé : `InstallDir` de `HKCU\Software\Ghisler\Total Commander` puis de `HKLM`, sinon `%ProgramFiles%\totalcmd\TOTALCMD64.EXE`. Sinon le champ est vide et la case reste sur l'Explorateur tant qu'il n'est pas rempli. Le réglage est refusé si le programme est vide. « Programme introuvable » s'affiche sous le champ quand le fichier n'existe pas, à la saisie comme après un repli ; l'application le vérifie, pas le cœur.

## Ce qui reste au constructeur

- Les noms exacts (variant de `Launch` ou fonction à part, module du cœur pour les commandes).
- Les libellés d'erreur.
- La signature de `normalize` (elle doit connaître la clé du gestionnaire), le rang que `dock_move` donne à la case, la relecture de l'icône épinglée quand le gestionnaire change, le nettoyage du chemin saisi (guillemets, espaces), l'état de brouillon de la page Dock pendant la saisie.
- Saisie ou sélecteur de fichier pour le programme. L'application n'a pas encore de plugin de dialogue : une saisie suffit ; un sélecteur demande d'ajouter `tauri-plugin-dialog`.
- Les tests : calcul des commandes (les trois gestionnaires, guillemets, `\` final, `revealArgs` vide), normalisation (case absente, en double, doublon d'`App`), migration vers 10 (avec et sans l'épingle de l'Explorateur), refus de désépingler, page Dock.
- La recette sur la machine du propriétaire, avec Total Commander : clic sur la case sans fenêtre puis avec, fenêtres listées, « Ouvrir le dossier » depuis la recherche (curseur sur le fichier ?), gestionnaire introuvable, retour à l'Explorateur.
