# Recette du mouvement, lot B (fenêtres)

Date : 2026-12-16 de 23:43 à 2026-12-17 00:16, sur la machine du propriétaire, en son absence (accord : « Je vais dormir, tu peux tester sur mon pc à tes besoins »). Personne ne regardait l'écran : les « où va l'animation » viennent de rafales de captures GDI prises juste après chaque réduction ou restauration, et des journaux. Ce qui demande un œil humain est marqué **à confirmer par le propriétaire**.

Machine, garde, double Berth (l'installé 0.13.0 resté en marche à côté du build debug), réglages et captures : comme dans `motion-lot-a.md`, « Build et machine ». Captures : `docs/recette/captures/motion-ab-2026-12-17/` (local, hors git).

## Spike HSHELL_GETMINRECT (tâche 1)

### Build et conditions

- Branche jetable `spike/getminrect` = `bef0322` + `e9bc5f4` (`spike: probe HSHELL_GETMINRECT (never merged)`), build debug du 2026-12-16 23:39. La sonde, dans `window_proc` à la place de `min_rect::on_get_min_rect` : une ligne `events: GETMINRECT lparam=… sent=…` par message ; si le message est envoyé (`ISMEX_SEND`), `VirtualQuery` sur lParam avant toute lecture (page engagée et lisible), puis `hwnd` et `rc` lus et journalisés ; avec `BERTH_SPIKE_MINRECT=write1` / `write0` (debug seulement), écrit dans `rc` le carré 64 × 64 en haut à gauche de l'écran de la fenêtre et rend 1 / 0. Branche supprimée après le banc, jamais fusionnée.
- Préalables relevés : `MinAnimate` = 1 (« Animer les fenêtres lors de la réduction et de l'agrandissement »), `SPI_GETCLIENTAREAANIMATION` = 1 (« Effets d'animation »). Chaque passage écrit `taskbar: native taskbar hidden` dans `berth.log` (debug). Le dock du debug est sur le principal, mais celui du Berth installé le couvrait souvent.
- Écart : le Bloc-notes du propriétaire est une seule fenêtre à onglets (quatre onglets, dont `.env.local` non enregistré). `Start-Process notepad` l'a seulement ramené au premier plan, sans ajouter d'onglet (capture `np-owner`). Il n'a ensuite plus été touché. Le banc a utilisé à la place deux formulaires WinForms à lui : `bench-min` (principal, `[1300,600 1200x800]`) et `bench-p` (portrait, `[-1900,1200 1200x800]`).
- Restauration : au premier passage par l'icône PowerShell du dock (celui du Berth installé, au-dessus) ; ensuite par `ShowWindow(SW_RESTORE)` depuis l'aide du banc, faute d'un dock debug toujours accessible et parce qu'un clic sur l'icône groupée restaurait l'autre fenêtre.

### Journaux (les trois passages)

À chaque réduction et restauration, sur les deux écrans :

```
events: GETMINRECT lparam=0x8f8afe4f0 sent=0x1 mode=""
events: GETMINRECT page n=48 state=0x1000 protect=0x4 readable=true
events: GETMINRECT hwnd=0x4b00ed4 rc=(141428697,144574426,0,0)
events: GETMINRECT wrote (0,0,64,64) ret=1            (write1)
events: GETMINRECT wrote (-2160,0,-2096,64) ret=1     (write1, portrait)
events: GETMINRECT wrote (0,0,64,64) ret=0            (write0)
```

- Le message arrive bien à la fenêtre du crochet de Berth, **envoyé** (`InSendMessageEx` = `ISMEX_SEND`, jamais `REPLIED`), une fois par réduction et une fois par restauration.
- lParam pointe dans une page engagée en lecture-écriture (`MEM_COMMIT`, `PAGE_READWRITE`) du processus de Berth : le `SHELLHOOKINFO` est lisible et inscriptible. Son `hwnd` est exactement la fenêtre réduite (`0x4b00ed4` = `bench-min`, `0x9e04f8` = `bench-p`).
- Le `rc` entrant n'est **pas** nul : deux valeurs sans sens, constantes par fenêtre (`141428697,144574426,0,0`), un rectangle vide. Ni zéros ni la réponse d'Explorer.
- Aucun plantage dans les trois passages.

### Où va l'animation (captures)

| Passage | Cas | Ce que montrent les rafales |
|---|---|---|
| sans variable | réduire `bench-min` par le bouton | vers le bas, au milieu de l'écran (`r0-min-winDown`, image 01 : petite fenêtre vers `[1720-2215, 1640-1830]`) |
| sans variable | restaurer par le dock | grandit depuis le bas au milieu (`r0-restore-sheet`, image 01) |
| sans variable | portrait, réduire | vers le bas au milieu du portrait (`r0-p-sheet`, image 02) |
| `write1` | portrait, réduire | **vers le coin en haut à gauche du portrait** : image 01 réduite et décalée vers le haut à gauche, image 02 petit carré en haut à gauche (`r1-p-sheet2`) |
| `write1` | portrait, restaurer | **depuis le coin en haut à gauche** (`r1-p-restore-sheet` image 00, `r1-p-sheet2` restore image 00) |
| `write1` | principal, réduire (bouton, Win+↓) | aucune trajectoire saisie : la fenêtre a déjà disparu à la 1ʳᵉ image, 49 ms après le clic (`r1-prim-sheet`, `r1b-sheet`) |
| `write1` | principal, restaurer | aucune trajectoire saisie : la fenêtre est déjà entière à la 1ʳᵉ image, 33 ms après (`r1b-sheet`) |
| `write0` | principal et portrait | **comme sans variable** : vers et depuis le bas au milieu (`r2-sheet`, `r2-p-sheet`) |

### Verdict

- Lisible : oui. Valeur de retour : **1** (`write1`) ; avec 0, Windows ignore le rectangle écrit (`write0` = comportement par défaut). Cela confirme `ANSWERED = LRESULT(1)`.
- Règle de la tâche : GO si, dans `write1`, la réduction et la restauration de la fenêtre **du principal** volent vers et depuis le coin. Sur le portrait, oui, nettement dans les captures. Sur le principal, aucune animation saisie : la fenêtre disparaît en moins de 50 ms et réapparaît entière en moins de 33 ms, alors que sans réponse la même rafale saisit l'animation vers le bas. Les journaux, eux, sont identiques sur les deux écrans.
- **GO probable, à confirmer par le propriétaire** : la lecture et la valeur de retour sont établies. Reste à voir de ses yeux ce que fait la réduction sur le principal quand Berth répond (vol rapide vers le coin, ou animation supprimée). Si l'animation est supprimée sur le principal, c'est un NO-GO partiel à lui soumettre avant de basculer `ANSWER_MIN_RECT`.

## Réduire vers le dock (tâche 6)

Build : `bef0322` + l'interrupteur local `BERTH_BENCH_MINRECT=1` (debug seulement, jamais versé ; la constante `ANSWER_MIN_RECT` reste `false` dans le code). Comme Windows, verre 100, sombre, `dockScreens` = principal.

| Interrupteur | Cas | Ce que montrent les rafales |
|---|---|---|
| tel quel (`false`) | réduire `bench-min` (demi-écran droit) par le bouton | vers le bas au milieu de l'écran, là où était le bouton d'Explorer (`b6f-s`, image 03) |
| tel quel | restaurer | depuis le bas au milieu (`b6f-s`, `b6f-sw` image 00) |
| `true` (local) | réduire par le bouton | aucune trajectoire saisie : partie à la 1ʳᵉ image, ~95 ms (`b6t-s`) |
| `true` | restaurer (`SW_RESTORE`) | déjà entière à la 1ʳᵉ image, ~60 ms (`b6t-s`) |
| `true` | Win+↓ (sans mode banc) | partie à la 1ʳᵉ image (`b6t-s`) |
| `true` | `bench-p` sur le portrait (pas de dock là : vise le dock du principal) | images toutes les 130 ms, rien de concluant (`b6t-ps`) |

Lecture : avec la réponse de Berth, sur le principal, comme dans le spike, aucune animation n'est saisie, ni vers l'icône du dock ni ailleurs. Le build ne journalise pas ses réponses : rien ne prouve dans le journal que la source a rendu un rectangle (icône PowerShell présente dans le dock debug). **À confirmer par le propriétaire**, sur le principal, que la fenêtre vole vers son icône.

Non joué : Chrome et l'Explorateur (fenêtres du propriétaire), dock masqué « Toujours », boîte de dialogue sans bouton, `dockScreens` = tous, niveaux Réduites et Aucune. Le clic du dock pour réduire : l'icône PowerShell groupait deux fenêtres, le clic a activé l'autre. Win+↓ en mode banc est pris par le placement de Berth (pas une réduction).

## Pose des fenêtres (tâche 9)

Build : `bef0322`, debug, mode banc (`placement: bench mode, injected keys count as physical for the placement keys`), Comme Windows, verre 100, sombre. Le build debug a bien reçu les accords Ctrl Alt (glissements journalisés). Fenêtres : `bench-min`, `bench-p` et la console du build debug (Windows Terminal), quand elle avait le premier plan à la place de `bench-min`.

| Cas | Journal | Rectangle final / remarque |
|---|---|---|
| Glisser déposer sur le bord droit (demi-zone) | `37 frames in 245 ms` | `[1918,82 1919x2007]` |
| Win+← depuis la moitié droite | `32 frames in 241 ms` | moitié gauche `[3,82 1919x2007]` |
| Win+← depuis la moitié gauche → portrait 150 % | `19 frames in 243 ms` | `[-1081,102 1076x3733]` |
| Win+→ retour au principal | `20 frames in 253 ms` | **`[2,82 1921x2008]`, cadre `1907x2001`** au lieu de `[3,82 1919x2007]`, `1905x2000` : 1 à 2 px de trop après la traversée des DPI |
| Ctrl Alt ↑, U, ← | `34`, `54`, `43 frames` en 241 à 243 ms | — |
| Ctrl Alt → (console) | `57 frames in 242 ms` | — |
| Win+→ depuis agrandie (après `SW_MAXIMIZE`, 1,5 s d'attente) | `21 frames in 241 ms` | glisse depuis le rectangle restauré ; dans la rafale, un dépassement d'environ 55 px avant la pose (`b9-frommax-s`) |
| Win+→ puis clic 80 ms après (sur la barre debug) | `cut short by a click, put on its place` | posée à sa place |
| Win+← puis `SW_MAXIMIZE` 80 ms après | `dropped, the window closed, minimized or maximized` | agrandie ; restaurée ensuite au rectangle intermédiaire (`1874` de large) |
| Win+← puis Win+↑ 80 ms après (mode banc) | un seul `48 frames in 241 ms` | Win+↑ est le « plein écran » de Berth, qui remplace le glissement : pas de `dropped` (attendu) |
| Win+→ puis appui sur la barre de titre 60 ms après | `stopped, the user took the window` | s'arrête où elle est |
| « Fenêtre qui le touche » : Win+→, Win+←, Win+↓ (console, jusqu'au bas de la zone libre) | `39`, `37`, `37 frames` en 240 à 249 ms | le dock debug reste affiché dans les 10 images de chaque rafale (jusqu'à ~180 ms) ; la fenêtre s'arrête à y = 2089, au-dessus de la plaque (y = 2092) (`b9-touch-s`, `b9-touch3-s`) |

Lecture :
- Chaque glissement : **19 à 57 images en 241 à 253 ms**, au-dessus du seuil de la tâche (12 images en 200 à 300 ms). Les traversées vers le portrait donnent le moins d'images (19, 20).
- Défaut trouvé : la fin d'un aller-retour entre écrans de DPI différents laisse le cadre 2 × 1 px plus grand que la même place prise sur place (point « bordures visées en DPI mixte » du registre).
- Pas de saut ni de clignotement de taille relevé à la traversée, mais les captures du double écran ne prennent qu'une image toutes les 120 ms : **à confirmer par le propriétaire**.

Décision KEEP ou DROP : **non prise**. Les journaux passent la règle ; la fluidité par application (Chrome, l'Explorateur, VS Code), que la tâche demande au propriétaire, n'a pas été jouée : ce sont ses fenêtres. Rien n'a été revenu ni modifié.

## Non fait

- Spike : les mots du propriétaire sur la réduction du principal.
- Tâche 6 : voir ci-dessus ; l'ADR et le basculement d'`ANSWER_MIN_RECT` attendent le propriétaire.
- Tâche 9 : Chrome, l'Explorateur et VS Code ; une zone Ctrl ; un quart du bas ; l'accord Ctrl Alt sur une fenêtre à cheval sur deux écrans ; la fluidité à l'œil.

## Remise en état

Voir `motion-lot-a.md`, « Remise en état » : fenêtres du banc fermées, build debug arrêté puis `--restore`, réglages `Berth-dev` remis à l'identique, zones de travail d'origine, Berth installé toujours en marche, premier plan rendu à `Ledge Desktop`. La branche `spike/getminrect` est supprimée. Le Bloc-notes du propriétaire est resté à sa place, avec ses quatre onglets.
