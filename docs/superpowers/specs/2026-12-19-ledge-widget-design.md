# Widget Ledge (barre + tuile) — design

Date : 2026-12-19. Maquette : https://claude.ai/artifact/3izEw6Q1Wdmr7Jen4zjZdZ (planches « Barre du haut », « Tuile », « Idées »). Base : la planche du 2026-12-07 (UWUo6LEoV2kQKV1yEGdn4F), mise de côté à l'époque.

## Intention

Voir depuis le bureau de Berth quelles sessions d'agents Ledge tournent et, surtout, lesquelles attendent le propriétaire, puis ouvrir la bonne en un clic dans Ledge Desktop. Le widget est une fenêtre sur Ledge, pas une deuxième interface de Ledge.

## Objectifs

- Un widget `ledge` livré avec Berth : une vue de barre (`Bar`) et une tuile en trois tailles (`small`, `wide`, `large`).
- Les attentes passent devant tout, la plus ancienne en premier.
- Un clic sur une session, ou sur « Ouvrir », ouvre Ledge Desktop sur cette session.

## Non-objectifs

- Répondre depuis Berth (pas de Oui / Non, pas de saisie). Décision du propriétaire, 2026-12-19 : « seulement ouvrir ».
- Lancer une nouvelle session depuis Berth.
- Un panneau de barre riche : le clic sur l'élément de barre ouvre le menu du contrat actuel (`barMenu`). Pas d'extension du contrat.

## Anti-objectifs

- **Aucun impact sur Ledge** (décision 2026-12-19) : ni le daemon, ni Ledge Desktop, ni l'encoche ne changent. Le widget n'utilise que ce que Ledge offre déjà.
- Rien ne casse chez quelqu'un qui n'a pas Ledge : Berth est public.
- Pas de deuxième notifieur : pas de notification Windows ni de son. Ledge reste le seul à notifier.

## Ce que Ledge offre déjà (vérifié sur kl/main le 2026-12-19)

- Le daemon écoute en WebSocket sur `ws://127.0.0.1:47831`. Un client natif n'envoie pas d'en-tête `Origin` (accepté) ; il doit présenter le jeton du daemon, et l'hôte doit être loopback (`packages/ledge/src/daemon/server.ts`, `refusal`, et `packages/ledge/src/auth.ts` pour la façon de présenter le jeton).
- Le jeton est dans WSL, `${LEDGE_HOME:-$HOME/.ledge}/token`. Ledge Desktop le lit avec `wsl.exe --exec sh -c '…cat "$f"'` (`crates/ledge-native/src/daemon_token.rs`). La source Berth fait pareil et ne journalise jamais le jeton.
- À la connexion, le daemon envoie `{type:"snapshot", sessions:[…]}`, puis `session.updated` et `session.removed` (`packages/protocol/src/messages.ts`). Le schéma `SessionSchema` du même paquet donne le nom, l'outil, l'état et la question en attente.
- Ledge Desktop s'ouvre sur une session avec `ledge-desktop.exe --open '{"kind":"session","id":"<id>"}'`. S'il tourne déjà, son instance unique reçoit la cible et l'affiche (`apps/desktop/src-tauri/src/main.rs`, `crates/ledge-native/src/desktop.rs`).

## Approches considérées

1. **Barre : A pastilles / B « qui t'attend » / C seulement si besoin.** B retenue : le nom et la question de l'attente la plus ancienne disent quoi faire sans clic. A ne dit pas qui ; C cache que Ledge tourne.
2. **Clic dans la barre : menu `barMenu` / nouveau `BarPanel`.** Menu retenu : contrat actuel, pas d'ADR. Le panneau aurait demandé d'étendre le contrat pour un seul widget.
3. **Grande tuile : Oui / Non en ligne / seulement « Ouvrir ».** « Ouvrir » retenu : trancher depuis le bureau demandait une règle côté Ledge (quelles demandes sont sûres), donc un impact sur Ledge.

## Le design

### Données (source Rust `sources/ledge.rs`, kind `ledge`)

- Ne tourne que si une tuile ou la barre la demande (`publisher.wanted()`).
- Sonde d'abord le port (connexion TCP de 1 s à `127.0.0.1:47831`) ; ne lit le jeton que si le port répond, pour ne jamais démarrer WSL ni le daemon. Puis ouvre le WebSocket, tient la liste des sessions à jour à partir de `snapshot` / `session.updated` / `session.removed`.
- Envoie `Authorization: Bearer <jeton>` à la poignée de main ; ignore tout message autre que `snapshot`, `session.updated`, `session.removed`.
- Ne lit que le daemon **local** (pas les machines SSH ou pairs que Ledge Desktop agrège).
- Garde les sessions `starting`/`working` (au travail), `waiting_input`/`waiting_permission` (attend, question = `pending.text`), `idle` (au repos). Écarte `exited`, `error`, les sessions archivées (`archivedAt` présent) et les sièges OpenRig (champ `rig` présent) : le propriétaire répond aux rigs par l'opérateur.
- « Depuis » d'une attente : l'heure où la source l'a vue pour la première fois ; après une reconnexion ou un redémarrage, `lastActivityAt` de la session. Pour les autres : `lastActivityAt`.
- L'id publié est l'id qualifié que Ledge Desktop attend : `local:` + `encodeURIComponent(id)` (règle `qualify` de `packages/fleet/src/machines.ts` côté Ledge).
- Publie un état d'affichage, pas un journal : `{ state: "ok" | "offline" | "absent", sessions: [{ id, name, tool, project, status: "waiting" | "working" | "idle", question, since }] }`, sessions triées attentes d'abord (la plus ancienne en premier), puis au travail, puis au repos. Bien sous 64 KiB : au plus 20 sessions, question coupée à 120 caractères.
- `absent` : pas de `%LOCALAPPDATA%\Ledge Desktop\ledge-desktop.exe` (installation NSIS par utilisateur), pas de WSL, ou pas de jeton. `offline` : Ledge Desktop installé mais rien n'écoute sur le port (aucun `wsl.exe` lancé), ou daemon injoignable ; nouvel essai toutes les 30 s.
- Action `open` (tuile) et `bar_action` `open` (menu de barre), payload `{ id }` : lance Ledge Desktop avec `--open`. Action `open-app` sans id : lance Ledge Desktop sans cible.

### Barre (variante B)

- Glyphe Ledge (corail s'il y a une attente, gris sinon), puis :
  - attente : **nom** + question (BarText, 220 px) + pastille « +N » s'il y en a d'autres ;
  - calme : « 2 au travail » (sessions au travail seulement), « 3 au repos » si personne ne travaille ;
  - `offline` : « Ledge ne répond pas ».
- `barHidden` vrai seulement en `absent` (rien à montrer chez qui n'a pas Ledge).
- `barHint` : « Sessions d'agents ».
- `barMenu` : une entrée par attente (« Nova · Fusionner feat/lot-4 ? », glyphe flèche, action `open`), puis « Ouvrir Ledge » (`open-app`).
- Signal : quand une nouvelle attente apparaît, l'élément s'illumine une fois en corail (300 ms) ; rien si « réduire les animations ».

### Tuile

- **Petite** : nombre d'attentes en corail ; en calme, les sessions au travail, sinon au repos ; « Aucune session » sans session ; une pastille par session.
- **Large (2×1)** : trois lignes, attentes d'abord, avec depuis combien de temps ; « +N » sur la dernière s'il en reste.
- **Grande** : section « À toi · N » en deux cartes au plus (nom, projet · outil, durée, question coupée à deux lignes). Comme dans la maquette, seule la plus ancienne porte « Ouvrir » ; la seconde s'ouvre d'un clic n'importe où. Puis les autres sessions en lignes, autant qu'il en tient, l'outil à droite et « +N » sur la dernière s'il en reste.
- Chaque ligne est un `<button>` qui ouvre la session.
- `offline` : « Ledge ne répond pas » + « Le daemon ne tourne pas dans WSL. La tuile réessaie toutes les 30 s. » Le bouton « Démarrer Ledge » de la maquette lance Ledge Desktop (qui démarre le daemon comme aujourd'hui) : c'est `open-app`, sans rien de neuf côté Ledge.
- `absent` : « Ledge n'est pas installé » ; le widget reste proposé dans la galerie (contrat : tous les widgets enregistrés y sont), sans lien externe.
- Pas de menu propre à la tuile : le contrat n'accepte que des intents existants, aucun n'envoie d'action à une source. Berth garde ses entrées (« Afficher dans la barre », « Retirer »). Les sessions au repos sont toujours montrées. « Ouvrir Ledge » est dans le menu de barre et sur l'état `offline`.

## Laissé au constructeur

- Où trouver `ledge-desktop.exe` (dossier d'installation NSIS de Ledge, registre ou chemin connu) ; s'il est introuvable, l'état est `absent`.
- Les rendus `tools/render` pour chaque taille et chaque état.
