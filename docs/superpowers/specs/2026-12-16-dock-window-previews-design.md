# Berth — aperçus des fenêtres dans le dock

Date : 2026-12-16 · État : maquette, déclencheur (survol), approche (miniatures de Windows) et design validés par le propriétaire le 2026-12-16.

Maquette : [`docs/mockups/berth-dock-previews.html`](../../mockups/berth-dock-previews.html) (sombre et clair, interactive).

## Intention

Avec deux fenêtres Chrome ouvertes, un clic sur l'icône du dock ramène toujours la dernière utilisée. Le propriétaire veut voir un petit aperçu de chaque fenêtre et choisir la bonne.

## État actuel (main 5466267)

- `dock/running/actions.rs`, `decide` : le clic active la fenêtre la plus haute de l'application, ou réduit celle qui est déjà devant.
- Le menu du clic droit (`DockMenu.tsx`) liste les fenêtres par titre (`dock_windows`) et en active une (`dock_activate_window`). Les ids viennent d'une seule liste, `Running::listed`, remplacée à chaque appel.
- La fenêtre du dock couvre sa bande et ne change pas de taille (ADR 0013). Hors de la coque, elle laisse passer les clics (ADR 0007).
- Devant une fenêtre agrandie, le dock révélé se cache dès que le pointeur monte au-dessus de `hover_rect` (`reveal_step`).

## Objectifs

```
 ┌───────────────────────────────────┐
 │ Gmail – Chrome  ×  GitHub – Chr…  │
 │ ┌─────────────┐   ┌─────────────┐ │
 │ │   aperçu    │   │   aperçu    │ │
 │ └─────────────┘   └─────────────┘ │
 └───────────────────────────────────┘
            [Chrome]  [Code]
```

**Ouverture**
- Le pointeur reste 400 ms sur l'icône d'une application qui a au moins deux fenêtres : le panneau s'ouvre au-dessus, centré sur l'icône et gardé dans l'écran. La pastille du nom s'efface.
- Panneau ouvert, passer sur une autre application à plusieurs fenêtres change son contenu sans attendre.
- Avec zéro ou une fenêtre, rien ne change : seul le nom s'affiche.

**Contenu**
- Une carte par fenêtre : titre sur une ligne, coupé au besoin, puis image en direct, entière et sans déformation. Un liseré de 1 px entoure l'image, à l'extérieur, pour qu'une page blanche se détache en thème clair. La fenêtre au premier plan est marquée en corail.
- Les cartes suivent l'ordre dans lequel Berth a vu les fenêtres, pour que chacune garde sa place d'une ouverture à l'autre.
- Les cartes tiennent sur une rangée et rétrécissent si besoin, de 220 à 140 px de large. Si elles ne tiennent toujours pas, le panneau montre la liste des titres, sans images.
- Si Windows ne donne pas d'image pour une fenêtre, la carte montre l'icône de l'application.

**Actions**
- Clic sur une carte : la fenêtre vient devant, restaurée si elle était réduite, et le panneau se ferme.
- Croix, visible au survol de la carte : demande à cette seule fenêtre de se fermer. Le panneau se met à jour et se ferme s'il reste moins de deux fenêtres.
- Clic sur l'icône : comportement actuel inchangé, et le panneau se ferme.

**Fermeture**
- 250 ms après que le pointeur a quitté à la fois l'icône et le panneau, ce qui laisse le temps de passer de l'un à l'autre.
- Tout de suite à l'ouverture d'un menu, au début d'un glisser, ou quand le dock se cache. Aucun panneau ne s'ouvre tant qu'un menu du dock est ouvert.
- Devant une fenêtre agrandie, le dock reste révélé tant que le pointeur est sur le panneau.

## Non-objectifs

- Montrer la fenêtre en grand au survol de sa carte.
- Les onglets de Chrome : une carte correspond à une fenêtre, pas à un onglet.
- Un réglage pour désactiver les aperçus ou changer le délai.
- La navigation au clavier dans le panneau. Le menu de l'application liste toujours ses fenêtres.

## À éviter

- Prendre le focus : survoler le dock ne doit jamais interrompre la frappe dans une autre fenêtre.
- Bloquer les clics autour du panneau ou laisser un panneau orphelin à l'écran.
- Copier, garder ou journaliser le contenu des fenêtres.

## Approches

- **Retenue : miniatures en direct de DWM** (`DwmRegisterThumbnail`). L'image est vivante, Berth ne copie rien et la charge reste faible. En contrepartie, rien ne se dessine sur l'image : titre et croix sont au-dessus.
- Écartée : captures fixes. Style libre, mais image figée, rien à capturer en général pour une fenêtre réduite, et des applications qui peuvent sortir en noir. Elle reste le repli si l'essai échoue.
- Écartée : dessiner le panneau dans la fenêtre du dock. Il faudrait l'agrandir, ce qui ramènerait le décalage d'image corrigé par l'ADR 0013.

## Conception

1. **Essai d'abord.** Sur la machine du propriétaire, avec son accord au moment de le lancer : une miniature posée sur une fenêtre Tauri transparente. On vérifie qu'elle passe au-dessus de la vue web, ce que donne une fenêtre réduite, et le placement à 125 % et 150 %. Si la vue web la couvre, les miniatures vont dans une fenêtre native vide placée juste au-dessus du panneau, sur le modèle de `Plate`. Si cela échoue aussi, retour au propriétaire pour les captures.
2. **`berth-shell`** : un type `Thumbnail` sûr (enregistrer, lire la taille de la source, placer, libérer au `Drop`). Tout l'`unsafe` reste là. `Win32_Graphics_Dwm` est déjà activé.
3. **Fenêtre `preview`** : une seule pour tous les docks, créée cachée puis réutilisée, construite comme celle du dock (sans focus, toujours devant, hors de la barre des tâches), avec sa propre capability. La vue dessine les cartes et renvoie le rectangle de chaque image ; Rust y pose les miniatures, puis montre la fenêtre.
4. **Ouverture et fermeture** : Rust tient l'état, car lui seul voit le pointeur passer du dock au panneau. Les transitions (délais, changement d'application, menu, glisser, dock caché) sont une fonction pure, testée sans fenêtre.
5. **Ids** : le panneau a sa propre liste, distincte de celle du menu, pour que l'une n'invalide pas l'autre. Un id périmé est refusé, comme aujourd'hui.
6. **Apparence** : la matière `.berth-panel` des panneaux de la barre (fond plein, sombre et clair). Textes et `aria-label` en français.
7. **Documentation** : un ADR 0016 pour la fenêtre et les miniatures, et la section « Dock » de la spec du bureau.

## Vérification

- Tests automatiques : transitions d'ouverture et de fermeture, géométrie (bords d'écran, rétrécissement, passage à la liste), ordre stable, ids périmés, vue React.
- Sur Windows, dans la version publiée : deux fenêtres Chrome, dont une réduite ; passage de l'icône au panneau ; frappe dans une autre fenêtre pendant le survol ; fenêtre agrandie avec dock révélé ; second écran à 150 % ; croix sur un document non enregistré ; clic droit et glisser pendant que le panneau est ouvert.

## Laissé au constructeur

- Les noms des commandes et des événements, et le découpage des fichiers.
- Les tailles exactes, marges et transitions du panneau, sans transition en « Mouvement réduit ».
- L'ajustement des délais (400 et 250 ms) s'ils gênent à l'usage.
