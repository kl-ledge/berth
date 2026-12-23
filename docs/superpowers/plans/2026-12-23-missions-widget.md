# Widget Missions OpenRig — plan

Date : 2026-12-23. Spec : [`../specs/2026-12-23-missions-widget-design.md`](../specs/2026-12-23-missions-widget-design.md). Maquettes validées : `docs/mockups/berth-missions-widget.dc.html` et `-clair.dc.html`. Modèle le plus proche : le widget Ledge (plan [`2026-12-19-ledge-widget.md`](2026-12-19-ledge-widget.md)).

Branche `feat/missions-widget`, partie de `design/missions-widget-mockup` (257c45ea).

## Les points laissés au constructeur, tranchés

**Deux kinds sur une connexion.** La source `ledge` garde la connexion : une seule sonde du port, une seule lecture du token, un seul WebSocket. Dans `run`, elle crée un second `Publisher`, pour le kind `ledge-missions` (`Publisher::new` est `pub(crate)`, l'`AppHandle` vient de `publisher.app()`). La connexion reste ouverte tant que l'un des deux kinds est demandé. Les états `absent` et `offline` sont publiés pour les deux kinds.

Les actions d'un widget sont routées par son kind (`sources::find`). Il faut donc une source inscrite sous `ledge-missions` dans `sources::all()` : `MissionsSource`. Elle ne fait que les actions (`open`, `open-board`, `open-app`) ; son `run` ne lit rien et dort jusqu'à la sortie de Berth. Le test `every_source_kind_is_a_valid_unique_kind_with_a_manifest` garde les deux kinds distincts, chacun avec son manifeste.

Voie écartée : une seconde source qui s'abonne aux trames de la première. Elle demande un canal entre deux fils et le partage du token, pour le même résultat.

**Écrire vers le daemon.** Le trait `Frames` gagne `send(&mut self, text) -> bool`. `Link` l'écrit en `Message::Text` ; le script de test l'enregistre. C'est la seule écriture, et elle ne part qu'une fois par connexion.

**`machine:"local"`.** Vérifié dans le code de Ledge (kl/main d98812185) :
- `parseTarget` accepte `{kind:"card", machine, id}` quand `machine` est non vide, sans `:`, et que `id` fait 200 caractères au plus (`apps/desktop/src/open/target.ts`) ;
- `App.tsx:402-405` fait `dispatch({type:'openrig', machine: target.machine, section:'missions', card: target.id})` ;
- `requests` passe `ASKS_MACHINE`, qui vaut `'local'` (`asks/model.ts:4`), au même dispatch. Donc `'local'` désigne bien le daemon local.

Ce n'est qu'une lecture de code : l'ouverture réelle se vérifie au banc.

## Étapes

1. **Modèle Rust pur**, `apps/berth/src-tauri/src/sources/ledge/missions.rs` :
   - `capability(message) -> Option<bool>` : `Some(true)` pour un `snapshot` qui porte `daemon.openrigBoard === true`, `Some(false)` pour un autre `snapshot`, `None` pour tout autre message.
   - `board(message) -> Option<(Value, Skipped)>` : pour un `openrig.boardChanged`, la valeur publiée et les comptes de cartes écartées, par raison. Il applique les règles de la spec :
     - les états, `partial`, `counts` ;
     - les bornes 8 / 12, le tri, les coupes à 120 ;
     - `seat` sans `@rig` ;
     - les ids sûrs et les kinds connus ;
     - M6 : `denied.tool` seulement si `denied` est présent et que `waitsOn` n'a pas de `qitemId`. `waitsOn.text` d'une autorisation n'est jamais lu.
   - `state_only(state)` pour `absent`, `offline` et `outdated`.
   - Tests : M6 (une commande absente de la valeur publiée, avec un titre distinct), C1, `outdated`, bornes et comptes, tri, coupes, `seat`, ids refusés, kinds inconnus, `partial` et `error`, une valeur `openrig` inconnue qui vaut `unreachable`.
2. **La source** :
   - `ledge/mod.rs` : le cycle reçoit deux sinks.
     - Le `snapshot` fixe la capacité.
     - La requête `openrig.board` part une fois, dès que la capacité est là et que `ledge-missions` est demandé.
     - Sans la capacité, on publie `outdated`.
     - `boardChanged` n'est lu que si le kind est demandé.
     - Le journal ne reçoit que des états, des types de message, des comptes et des raisons.
   - `MissionsSource` pour les actions. `link::open_card_args(id)` et `link::open_board_args()` sont à côté de `open_args`.
   - Tests :
     - la requête n'est pas envoyée sans la capacité, ni quand le kind n'est pas demandé, et elle n'est envoyée qu'une fois ;
     - `absent` et `offline` sont publiés aux deux kinds ;
     - M6 dans le journal : la source journalise par une fonction injectée en test, et le test vérifie que la commande n'y apparaît pas ;
     - les actions : id refusé, cibles `card` et `requests`.
3. **Le widget TS**, `packages/widgets/src/ledge-missions/` :
   - `parse.ts` : la lecture de la valeur, les mots, les phrases, les règles « d’ », le singulier et le pluriel ;
   - `Missions.tsx` : petite, large et grande taille, et les avis ;
   - `MissionsBar.tsx` : la barre, le menu, `useFlash` ;
   - `manifest.ts` ;
   - l'inscription dans `registry.ts`.

   `sinceLabel` et `ARROW` sont repris du widget Ledge, qui ne change pas. Tests : parse, mots, phrases, les trois tailles, les avis, la barre et son menu.
4. **Rendus** : `tools/render/missions.cjs`, avec les données de la maquette et ses états. Ils se branchent dans `shot.cjs` et `bar.cjs`. Une planche par taille et par état, dans les deux thèmes, comparée aux captures de design-ux.
5. **Docs** : `apps/berth/README.md` ou `AGENTS.md` là où la source `ledge` est décrite, plus le CHANGELOG si le dépôt le tient à la main. La release s'en charge sinon.
6. **Vérifications** :
   - sous Windows : `cargo fmt`, `clippy -D warnings`, `cargo test -p berth --bin berth` ;
   - partout : `pnpm -r exec tsc --noEmit`, eslint, prettier, `pnpm -r test`.
7. **Revue** par review-qa, puis retour au lead.

## Pas vérifié sans le banc

- Le widget contre un vrai daemon Ledge ; `berth-win` peut construire et lancer Berth, mais voir la tuile demande l'écran de l'utilisateur.
- L'ouverture réelle de `--open card` dans Ledge Desktop.
