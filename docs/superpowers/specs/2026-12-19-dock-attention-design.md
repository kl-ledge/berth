# Berth — demande d'attention dans le dock, et invite UAC en attente

Date : 2026-12-19 · État : **construit le 2026-12-19 (ADR 0019).** Banc dans l'app passé le 2026-12-20 sur la 0.20.0 installée : `docs/recette/dock-attention.md`.

- Maquette : [`docs/mockups/berth-dock-attention.html`](../../mockups/berth-dock-attention.html) (sombre, clair, un autre accent, mouvement réduit).
- Spec mère : [`2026-12-06-berth-shell-design.md`](2026-12-06-berth-shell-design.md), section « Dock ».

## Intention

Le propriétaire a perdu une invite UAC : `wsl --update` a demandé les droits admin et rien ne s'est affiché. Pendant 12 minutes l'installateur a attendu, puis il a échoué 4 s après que le propriétaire eut quitté Berth (journal de Windows Installer : début 20:17:29, échec 20:29:30 ; `berth.log` : sortie propre à 20:29:26). Relancée sans Berth, l'installation a réussi en 46 s.

Cause, reproduite le 2026-12-19 : quand l'élévation est demandée au nom d'une fenêtre qui n'est pas au premier plan, Windows ne montre pas l'invite. `consent.exe` pose sur le bureau une fenêtre d'attente, classe `$$$Secure UAP Dummy Window Class For Interim Dialog`, titre « <Programme> demande votre autorisation », visible, sans propriétaire, style étendu `0x100`, qui n'existe que pour donner un bouton clignotant à la barre des tâches. Un clic sur ce bouton (ou Alt+Tab, mesuré) ouvre l'invite sur le bureau sécurisé. Avec Berth :

- la barre des tâches native est masquée (ADR 0005) ;
- le dock écarte la fenêtre : `consent.exe` tourne en SYSTEM, `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)` est refusé (erreur 5), et `task_windows::identify` comme `app_info` rendent `None` sans chemin d'exécutable ;
- Berth ignore le signal « demande d'attention » de Windows (`HSHELL_FLASH`), pour toutes les fenêtres.

Le propriétaire veut les deux corrections (2026-12-19, « 3 ») : l'invite UAC en attente apparaît dans le dock, et le dock reprend la demande d'attention de toutes les applications.

## Objectifs

1. Une invite UAC en attente a une entrée dans le dock ; un clic dessus ouvre l'invite.
2. Une fenêtre qui demande l'attention (clignotement de la barre des tâches) marque l'icône de son application d'une pastille qui bat, à la couleur d'accent.
3. Le dock caché réapparaît tant qu'une demande est en cours ; en plein écran, seule l'invite UAC le fait revenir.

## Hors périmètre

- Ouvrir l'invite UAC tout seul, sans clic : Windows la met en attente exprès pour ne pas voler le premier plan (option 2 écartée par le propriétaire).
- Un compteur ou un texte de notification sur l'icône : la pastille dit seulement « quelque chose t'attend ».
- La barre du haut, la zone de notification, les widgets : rien ne change.
- Un réglage pour couper le signal ou la réapparition. Pas demandé ; à ajouter si le propriétaire le trouve envahissant à l'usage.

## Anti-objectifs

- Un film ou un jeu en plein écran interrompu par un message Discord ou Teams. Décision du propriétaire, 2026-12-19 : en plein écran, seule l'invite UAC sort le dock.
- Une entrée UAC qui lance `consent.exe`, se laisse épingler ou propose « Nouvelle fenêtre » : ce n'est pas une application.
- Une pastille qui reste après que la fenêtre a été vue.

## Comportement

### La demande d'attention

- **Début.** Windows envoie `HSHELL_FLASH` (`HSHELL_REDRAW | HSHELL_HIGHBIT`, lParam = la fenêtre) au crochet du shell quand une application appelle `FlashWindow`/`FlashWindowEx` : c'est ce qui rend orange le bouton de la barre des tâches native. Berth retient la fenêtre comme « en attente d'attention ». Plusieurs signaux pour la même fenêtre n'en font qu'un. Un signal pour la fenêtre déjà au premier plan, ou pour une fenêtre de Berth, est ignoré.
- **Fenêtre hors de la liste du dock.** Le signal est rattaché à la fenêtre racine propriétaire (`GetAncestor(GA_ROOTOWNER)`) : un dialogue qui clignote marque l'application de sa fenêtre principale. Une fenêtre en attente qui n'est pas (encore) dans la liste du dock — liste rafraîchie 150 ms après le dernier changement, fenêtre d'un autre bureau virtuel, fenêtre cachée — reste retenue sans pastille, et la pastille paraît dès qu'elle est listée. *(Choix de l'agent.)*
- **Fin.** La fenêtre passe au premier plan (par le dock, Alt+Tab, un clic, ou l'application elle-même), ou elle est détruite (`IsWindow` faux). Sortir de la liste sans être détruite (autre bureau virtuel, cachée) ne l'efface pas. Comme la barre des tâches native, Berth ne retire pas la pastille parce que le clignotement s'est arrêté de lui-même : seule la venue au premier plan compte. Un `HSHELL_REDRAW` sans bit haut n'efface rien : Windows envoie le même code à chaque changement de titre ou d'icône, et Teams ou Discord changent leur titre (« (3) … ») au moment où ils clignotent. *(Choix de l'agent.)*
- **Par application.** L'icône porte la pastille tant qu'au moins une de ses fenêtres listées est en attente. Une application épinglée et ouverte la porte comme une non épinglée.

### L'invite UAC en attente

- **Reconnaissance.** Une fenêtre de la liste des fenêtres du dock dont la classe est exactement `$$$Secure UAP Dummy Window Class For Interim Dialog` est l'invite UAC en attente, même si Windows refuse de dire son processus. Elle est rattachée à `%SystemRoot%\System32\consent.exe` (chemin construit, pas lu), comme une application à part.
- **Toujours en attente d'attention**, tant qu'elle existe, sans attendre `HSHELL_FLASH` : on n'a pas mesuré si Windows l'envoie pour elle, et elle n'existe que pour être cliquée.
- **Nom** : le titre de la fenêtre (« Interpréteur de commandes Windows demande votre autorisation »), lu comme pour une application Store. **Icône** : le bouclier de Windows (`SHGetStockIconInfo(SIID_SHIELD)`), pas celle de `consent.exe`.
- **Clic** : ouvre l'invite sur le bureau sécurisé, par `SwitchToThisWindow` (mesuré, voir « Risques et mesures au banc »). Jamais de lancement, jamais de réduction (même si elle est déjà « au premier plan »).
- **Menu (clic droit)** : l'en-tête et la fenêtre, rien d'autre. Ni « Garder dans le dock », ni « Nouvelle fenêtre », ni séparateur, ni « Fermer » (UIPI refuserait de toute façon un message vers une fenêtre SYSTEM). *(Choix de l'agent.)*
- **Glisser** : l'entrée ne s'épingle pas en la glissant dans la partie épinglée. *(Choix de l'agent.)*
- L'entrée disparaît quand l'invite est acceptée, refusée ou expire : la fenêtre d'attente est détruite.
- **Deux invites en attente** (rare) : une seule entrée, comme deux fenêtres d'une même application. Son nom est le titre de la première ; le menu liste chaque invite par son titre ; un clic ouvre celle du dessus, puis la suivante reste en attente avec sa pastille. *(Choix de l'agent.)*

### Le dock qui réapparaît

Le cœur calcule déjà la visibilité de chaque dock (`dock_layout.rs`, `dock_placement`) : caché en plein écran (`fullscreen_hides_bar`), ou caché par le mode « Masquer le dock » (fenêtre agrandie, fenêtre qui le touche, toujours) sauf révélé par le pointeur. Nouvelle règle :

- Une demande d'attention en cours, de n'importe quelle application, montre le dock caché par le mode, comme une révélation par le pointeur.
- Une invite UAC en attente montre aussi le dock caché pour un plein écran. Une autre demande ne le fait pas : l'icône porte sa pastille, qui se verra à la sortie du plein écran.
- Le dock reste visible tant qu'une demande qui le justifie est en cours, puis la règle habituelle reprend : il se cache à nouveau si le pointeur n'est pas dessus (même suite qu'après une révélation par le pointeur).
- Avec un dock sur chaque écran (`dock_screens`), tous les docks montrent les mêmes applications (sauf avec le réglage « Celles de l’écran », ajouté depuis : ADR 0020) : chacun porte la pastille et chacun réapparaît selon la règle de son écran (un écran en plein écran ne réapparaît que pour l'UAC).

### La pastille

Maquette `docs/mockups/berth-dock-attention.html`, option D choisie par le propriétaire parmi quatre (point qui pulse, rebond, halo, pastille).

- Disque de 10 px au coin haut droit de l'icône (décalé de 4 px vers l'extérieur), au-dessus de l'icône, liseré de 2 px à la couleur de la carte du dock pour la détacher de l'icône.
- Couleur : l'accent, `var(--at-coral)`, qui suit le réglage « Couleur d'accent » (Corail par défaut ; décision du propriétaire : « la couleur primaire de Berth », pas un corail fixe).
- Mouvement `full` : elle grossit de 35 % et revient, toutes les 1,1 s, en boucle. `reduced` et `none` : fixe (c'est un mouvement, pas un fondu ; règle de `lib/motion.ts`).
- Elle suit la loupe : elle reste au coin de l'icône agrandie.
- Le point ou le trait « ouverte / active » ne change pas.
- Lecteur d'écran : l'état « demande votre attention » s'ajoute à la description du bouton, comme « ouverte » et « active » aujourd'hui.

## Où vit quoi

Le chemin habituel du dock : `berth-shell` lit Windows, l'app relaie, `berth-core` décide, la vue dessine.

- **`berth-shell`**
  - `ShellEvent::Attention { window }` émis sur `HSHELL_FLASH` par `win_events::on_shell_hook` (aujourd'hui il ne garde que le plein écran). Les fenêtres de ce processus ne comptent pas.
  - `task_windows` : une fenêtre de la classe UAC sans chemin lisible donne un `TaskWindow` d'identité `AppIdentity::Exe(<System32>\consent.exe)` au lieu d'être écartée, avec une marque qui dit que c'est l'invite UAC. Les autres fenêtres sans chemin restent écartées.
  - `app_info` : pour cette fenêtre, nom = titre de la fenêtre, icône = bouclier de stock.
  - La reconnaissance par classe est une fonction pure, testée sans Windows si possible (comme `is_desktop_class`).
- **`berth-core`**
  - L'ensemble des fenêtres en attente d'attention (identifiants bruts de fenêtres racines) ; entrée sur `Attention`, sortie sur venue au premier plan ou destruction. La pastille d'une application se déduit de cet ensemble et des fenêtres de son groupe, à chaque lecture de la liste. Fonctions pures, testées.
  - `RunningApp` et `DockItemView::App` portent `attention: bool` ; l'entrée UAC porte en plus de quoi la rendre non épinglable et la priver des actions d'application (nom de champ au choix du constructeur).
  - `dock_placement` : la nouvelle règle de visibilité ci-dessus, testée dans `dock_visibility_tests.rs` / `dock_hide_tests.rs`.
- **App (`apps/berth/src-tauri`)** : relaie `Attention` et la venue au premier plan au cœur, publie, et refuse côté Rust les actions interdites sur l'entrée UAC (épingler, lancer, réduire, fermer), pas seulement dans la vue.
- **Vue (`apps/berth/src/views/dock`)** : la pastille dans `DockItem.tsx`, le style dans `dock.css` sous `[data-motion="full"]`, l'état pour le lecteur d'écran, le menu réduit pour l'entrée UAC. Tests Vitest.
- **Docs** : la section « Dock » de la spec mère gagne une puce qui renvoie ici ; une ADR (0019) consigne la reconnaissance de l'invite UAC par classe et le relais de `HSHELL_FLASH`.

## Approches considérées

1. **Écouter `HSHELL_FLASH` et reconnaître l'invite UAC par sa classe** (retenue). Suit le chemin existant shell → cœur → vue ; une seule source par signal.
2. **Lire périodiquement l'état « clignote » des fenêtres** : Windows n'offre aucune fonction qui le dise. Écartée.
3. **Ne traiter que l'invite UAC** : corrige le cas vécu, laisse les autres clignotements invisibles. Écartée par le propriétaire (il a choisi l'option qui couvre tout).
4. **Ouvrir l'invite UAC d'office dès qu'elle paraît** : zéro clic, mais contourne la protection de Windows contre le vol du premier plan et échoue quand Berth n'a pas le droit de donner le premier plan. Écartée par le propriétaire.

## Risques et mesures au banc

- **Le clic ouvre-t-il l'invite ?** `SetForegroundWindow` (ou le chemin `berth_shell::activate`) d'un processus en intégrité moyenne vers une fenêtre SYSTEM : Alt+Tab y arrive (mesuré le 2026-12-19), le dock doit être vérifié. Repli à mesurer si refusé : `SwitchToThisWindow`. Le plan commence par cette mesure, avant le reste. Si les deux sont refusés, le travail s'arrête là et revient au propriétaire : pas de troisième voie inventée (Alt+Tab simulé, barre native rendue). *(Choix de l'agent.)*
  - **Mesuré le 2026-12-19** (`probe --prompt`, après un clic sur une boîte de la sonde, comme le clic sur le dock) : la fenêtre d'attente est réduite. `activate` répond `true` mais l'invite reste en attente : sa restauration passe par `ShowWindowAsync`, un message que UIPI ne laisse pas passer vers une fenêtre SYSTEM. `SwitchToThisWindow(hwnd, TRUE)` l'ouvre tout de suite sur le bureau sécurisé. Le dock utilise donc `berth_shell::open_elevation_prompt`.
- **`HSHELL_FLASH` arrive-t-il ?** À vérifier pour une application ordinaire (`FlashWindowEx` depuis un petit script) et pour la fenêtre UAC ; l'UAC ne dépend pas de la réponse.
- **`GA_ROOTOWNER`** : vérifier au banc qu'un dialogue qui clignote marque bien l'application de sa fenêtre principale.
- **Le dock au-dessus d'un plein écran** : un jeu en plein écran exclusif peut empêcher de le voir ; l'invite UAC bascule de toute façon sur le bureau sécurisé quand on la clique. À noter dans la recette.
- **Reproduire l'invite en attente** : demander l'élévation par `ShellExecuteEx` avec le verbe `runas` et pour `hwnd` une fenêtre visible d'une autre application qui n'est pas au premier plan (c'est ce qui l'a reproduite le 2026-12-19 ; `Start-Process -Verb RunAs`, une tâche planifiée ou un job en arrière-plan affichent l'invite directement). Commande inoffensive (`cmd.exe /c exit`), répondre Non.

## Laissé au constructeur

Les noms des champs, de l'événement et des fonctions ; le découpage en tâches ; la forme exacte du bouclier en PNG (taille du dock, `DOCK_ICON_PX`) ; la façon de garder la pastille au coin de l'icône agrandie.
