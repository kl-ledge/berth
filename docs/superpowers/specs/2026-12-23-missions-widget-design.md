# Widget Missions OpenRig (barre + tuile) — design

Date : 2026-12-23. Maquette validée par l'utilisateur le 2026-12-23 : `docs/mockups/berth-missions-widget.dc.html` (sombre) et `docs/mockups/berth-missions-widget-clair.dc.html` (clair), branche `design/missions-widget-mockup`. Proposition d'origine : ligne de queue qitem-20261223183231-177aa244, sections 2 et 3. Spec sœur : `2026-12-19-ledge-widget-design.md`.

## Intention

Voir depuis le bureau de Berth l'état des missions OpenRig de l'utilisateur, et d'abord celles qui l'attendent, puis ouvrir la bonne carte en un clic dans Ledge Desktop. Le widget est une fenêtre sur le tableau Missions de Ledge, pas une seconde interface.

## Objectifs

- Un widget `ledge-missions` livré avec Berth : une vue de barre (`Bar`) et une tuile en trois tailles (`small`, `wide`, `large`).
- Ce qui attend l'utilisateur passe devant tout.
- Un clic sur une carte ou une ligne ouvre Ledge Desktop sur cette carte.

## Non-objectifs

- Répondre, autoriser ou saisir quoi que ce soit depuis Berth. Décision de l'utilisateur du 2026-12-23 (i1) : on ne fait qu'ouvrir.
- Lister les missions livrées : « Livré » n'est qu'un compte, et seulement en grande taille. Décision (ii1).
- Toucher au widget Ledge (sessions d'agents) : il ne change pas. Décision (b).
- Voir les missions des machines pairs : seul le daemon local est lu, comme pour le widget Ledge.

## Anti-objectifs

- **Aucun impact sur Ledge.** Ni le daemon, ni Ledge Desktop, ni le protocole ne changent. Le widget n'utilise que ce que Ledge offre déjà. Un coût est connu et accepté : la première requête `openrig.board` lance dans le daemon le relevé du tableau toutes les 15 s (`startBoard`, `server.ts:552-557`), et ce relevé ne s'arrête qu'avec le daemon (`boardPoll` n'est nettoyé qu'à sa fermeture, :2962), même après que Berth a cessé de demander. Ledge Desktop fait déjà de même dès qu'on ouvre ses Missions.
- **Aucune commande ne quitte la source** (décision M6 du 2026-12-23). Pour une demande d'autorisation, la source Rust ne publie jamais la commande ni l'action demandée. Elle ne publie que le nom de l'outil, quand il est connu (voir « Autorisations »). Il ne suffit pas de masquer la commande à l'affichage : elle ne doit entrer ni dans la valeur publiée, ni dans le journal de Berth (voir « Journal »). Une tuile reste visible, y compris pendant un partage d'écran, et une commande peut porter un secret.
- Rien ne casse chez qui n'a pas Ledge, ou a un Ledge trop ancien.
- Pas de deuxième notifieur : pas de notification Windows ni de son.

## Ce que Ledge offre déjà (vérifié sur kl/main le 2026-12-23)

- **La capacité.** Le message `snapshot` qu'envoie le daemon à la connexion porte `daemon.openrigBoard: true` quand le daemon sait servir le tableau (`packages/protocol/src/messages.ts:165`, posé dans `sendSnapshot`, `packages/ledge/src/daemon/server.ts:1064`). Il n'y a pas de message `hello` venant du daemon : `client.hello` va du client au serveur.
- **La requête.** Le client envoie `{type:"openrig.board", requestId}`. Le daemon inscrit ce client parmi ses demandeurs, lance la lecture du tableau s'il ne tournait pas (relevé toutes les 15 s), puis répond `openrig.boardChanged` avec le même `requestId` (`server.ts:2006-2011`, `startBoard` :552-557).
- **Les mises à jour.** Le daemon pousse ensuite `openrig.boardChanged` **sans** `requestId` aux seuls clients inscrits, et seulement quand le contenu a changé pour ce client (`server.ts:537-540`, regroupé sur 600 ms). Il n'y a pas de désinscription : le client est retiré à la fermeture du WebSocket (`leaveBoard`, :558, :2926).
- **Le format.** `OpenRigBoardChangedSchema` (`packages/protocol/src/openrig.ts:778-787`) contient :
  - `openrig` (`ok | absent | stopped | unreachable`, une valeur inconnue vaut `unreachable`) ;
  - `cards` (à lire carte par carte : une carte qui ne se lit pas est ignorée seule, comme `parseBoardCards`, :758) ;
  - `partial?` et `error?`.

  Une carte (`BoardCardSchema`, :733-754) porte les champs `id`, `column`, `kind`, `since`, `title` (300 au plus), `waitsOn?`, `holder?.seat`, `fact?`, `news?` et `denied?`.
- **L'ouverture.** Ledge Desktop accepte :
  - `--open '{"kind":"card","machine":"<m>","id":"<id de carte>"}'`, où `machine` est non vide et sans `:` et `id` fait 200 caractères au plus ;
  - `--open '{"kind":"requests"}'`, qui ouvre le tableau Missions de la machine locale.

  Voir `apps/desktop/src/open/target.ts:21-35` et `App.tsx:392-405`. L'id est l'id **brut** de la carte (un id de qitem, ou `mission:<id>`), pas un id qualifié `local:…` comme celui des sessions.

## Approches considérées

1. **Un widget séparé ou le widget Ledge étendu** : séparé, décision (b). Les tailles du widget Ledge sont pleines, et une session n'est pas une mission.
2. **Une seconde connexion ou la connexion existante** : la connexion existante. Le token est lu une fois, et il y a un seul WebSocket.
3. **Masquer la commande à l'affichage ou ne pas la publier** : ne pas la publier (M6).

## Le design

### Données (source Rust, kind `ledge-missions`)

**Connexion partagée.** La source s'appuie sur la connexion que la source `ledge` ouvre déjà (`apps/berth/src-tauri/src/sources/ledge/`) : sonde du port, lecture du token, WebSocket avec `Authorization: Bearer`. Il n'y a ni seconde connexion ni seconde lecture du token. Comment deux kinds partagent cette connexion est laissé au constructeur (voir plus bas). La règle est : un seul WebSocket vers le daemon, ouvert tant que l'un des deux kinds est demandé.

**Quand demander le tableau.** Seulement si les deux conditions suivantes sont réunies :
- le `snapshot` reçu à la connexion porte `daemon.openrigBoard === true` ;
- le kind `ledge-missions` est demandé (une tuile posée ou la barre affichée, `publisher.wanted()`).

La source envoie alors `{"type":"openrig.board","requestId":"berth-<n>"}`, une fois par connexion. C'est la première écriture de Berth vers le daemon : la liaison actuelle ne fait que lire (`ledge/mod.rs:4`). Si le kind cesse d'être demandé alors que la connexion reste ouverte pour le widget Ledge, la source ignore les `openrig.boardChanged` reçus. Le daemon continue de les envoyer jusqu'à la fermeture : c'est accepté, il n'y a pas de désinscription dans le protocole.

**Messages lus.** `snapshot` (pour la capacité) et `openrig.boardChanged`. Tout autre message est ignoré par cette partie de la source.

**États publiés**, de haut en bas, le premier qui s'applique :

| État | Quand | Tuile | Barre |
|---|---|---|---|
| `absent` | Mêmes conditions que le widget Ledge : pas de `ledge-desktop.exe`, pas de WSL ou pas de token | « Ledge n'est pas installé » | masquée (`barHidden`) |
| `offline` | Mêmes conditions que le widget Ledge : port fermé ou daemon injoignable ; nouvel essai toutes les 30 s | « Ledge ne répond pas » + « Démarrer Ledge » | « Ledge ne répond pas » |
| `outdated` | Connecté, mais le `snapshot` ne porte pas `daemon.openrigBoard: true` ; aucune requête n'est envoyée | « Mettre Ledge à jour » + « Ouvrir Ledge » | « Mettre Ledge à jour » |
| `stopped` | `openrig` vaut `absent` ou `stopped` | « OpenRig ne tourne pas » + « Ouvrir les missions » | « OpenRig ne tourne pas » |
| `unreachable` | `openrig` vaut `unreachable`, ou une valeur inconnue | « OpenRig injoignable » + « Ouvrir les missions » | « OpenRig injoignable » |
| `ok` | `openrig` vaut `ok` | le tableau | le tableau |

Avant le premier `openrig.boardChanged`, la valeur reste `null` : la tuile et la barre affichent « … ».

**Valeur publiée.** C'est un état d'affichage, pas un journal :

```json
{
  "state": "ok",
  "partial": false,
  "counts": { "mine": 3, "waiting": 2, "running": 4, "delivered": 5 },
  "cards": [
    { "id": "qitem-…", "column": "mine", "kind": "permission", "title": "Bug de veille du panneau",
      "seat": "dev-rust", "since": "2026-12-23T18:40:00Z", "text": "Bash", "news": false }
  ]
}
```

- Hors `ok` : `{ "state": "<état>", "partial": false, "counts": {0,0,0,0}, "cards": [] }`.
- `partial` vaut `true` si le message porte `partial: true` ou un `error` non vide.
- `counts` compte **toutes** les cartes lues de chaque colonne, avant toute coupe.
- `cards` ne contient que les colonnes `mine`, `waiting` et `running`, jamais `delivered`.

**Champs d'une carte publiée :**
- `id` : l'id brut de la carte. Une carte dont l'id est vide, fait plus de 200 caractères, ou contient `"`, `\` ou un caractère de contrôle n'est pas publiée.
- `column`, `kind` : repris tels quels. Une carte dont le `kind` n'est pas dans la table des mots plus bas n'est pas publiée, comme une carte qui ne se lit pas.
- `title` : coupé à 120 caractères, `…` compris.
- `seat` : `holder.seat` sans la partie `@rig` (`dev-rust@berth-dev` → `dev-rust`) ; `null` s'il n'y a pas de holder.
- `since` : repris tel quel (ISO 8601).
- `text` : la ligne secondaire, selon la colonne. Coupé à 120 caractères, `…` compris ; `null` si rien.
  - `mine` : sauf pour `permission`, `waitsOn.text`, la question ou le choix posé.
  - `mine` + `permission` : voir « Autorisations ».
  - `waiting` : rien ; l'affichage compose « nature · siège ».
  - `running` : `fact`.
- `news` : `true` si la carte porte `news`.

**Bornes.** Au plus 8 cartes `mine` (le menu de barre en montre 8), puis au plus 12 cartes `waiting` et `running` réunies. Avec des titres et des textes de 120 caractères, la valeur reste bien sous la limite de 64 KiB du contrat (`WIDGET_DATA_MAX`, `crates/berth-core/src/core/mod.rs:76`).

**Tri.** Par colonne, `mine` puis `waiting` puis `running`. Dans chaque colonne, la plus ancienne d'abord (`since` croissant), puis l'id pour départager deux dates égales. La maquette montre l'ordre inverse : la spec prévaut (décision de l'utilisateur du 2026-12-23, 1a).

**Autorisations (M6).** Pour une carte `column: "mine"` et `kind: "permission"` :
- `text` vaut `denied.tool`, par exemple `"Bash"`, **seulement** si l'attente vient du refus lui-même : la carte porte `denied` **et** son `waitsOn` n'a pas de `qitemId` (`packages/ledge/src/daemon/openrigRowState.ts:92-93`) ;
- sinon `text` vaut `null`.

Pourquoi les deux conditions : une carte qui attend une autorisation demandée par le siège (:88, `waitsOn.qitemId` présent) peut porter en plus un ancien refus du mode auto, sur un autre outil (commentaire de `denied` dans `openrig.ts` : la demande passe devant). Afficher `denied.tool` dans ce cas montrerait le mauvais outil.

`waitsOn.text` d'une autorisation n'est **jamais** lu dans la valeur publiée. Il contient la commande (`<outil> : <action>`, :92-93), le texte de la demande (:88) ou la raison brute d'une saisie en attente (:101). Une autorisation venue d'une demande du siège ou d'une saisie en attente n'a pas d'outil connu : `text` est `null`.

**Le titre.** `title` est repris tel quel (coupé à 120 caractères) et n'est pas filtré. C'est le titre de la mission, choisi par celui qui l'a créée, pas la commande.

**Journal.** La source ne journalise jamais le contenu d'un message ni d'une carte : ni `waitsOn`, ni `denied`, ni `title`, ni `fact`, ni un message entier qui ne se lit pas. Elle ne journalise que des types de message, des comptes et des raisons de rejet (par exemple « 2 cartes ignorées : kind inconnu »).

### Les mots

Tous viennent du tableau de Ledge Desktop, `apps/desktop/src/i18n/fr.ts` : lignes 2355 (colonnes) et 2358-2359 (natures). Ces lignes sont identiques sur kl/main et sur la branche de release `chore/release-v0.87.0`. Berth recopie ces mots ; il ne les lit pas dans Ledge.

| Colonne / kind | Mot affiché | Où il apparaît |
|---|---|---|
| `mine` | À toi | en-tête de section, légendes |
| `waiting` | En attente | légendes |
| `running` | En cours | légendes |
| `delivered` | Livré | pied de la grande taille |
| `question` | Question | carte, barre, menu |
| `permission` | Autorisation | carte, barre, menu |
| `team_choice` | Choix d'équipe (apostrophe typographique ’) | carte, barre, menu |
| `blocked` | Bloquée | ligne en attente |
| `held` | Attente prévue | ligne en attente |
| `stalled` | Sans activité | ligne en attente |
| `unclaimed` | À prendre | ligne en attente |
| `working` | (rien : la ligne montre `fact`) | ligne en cours |

Les kinds `delivered`, `denied` et `canceled` ne sont que dans la colonne `delivered`, qui n'est que comptée.

**Phrases composées :**
- **Carte « À toi »** : « `<Nature>` de `<siège>` : `<text>` ». On écrit « d’ » (apostrophe typographique) quand le siège commence par a, e, i, o, u ou y, accentuée ou non, en majuscule ou non (« Question d’ops-lead ») ; jamais devant h ni une autre lettre. Sans `text` : « `<Nature>` de `<siège>` ». Sans siège : « `<Nature>` : `<text>` », ou « `<Nature>` » seul.
- **Ligne « En attente »** : « `<Nature>` · `<siège>` » (« À prendre · dev-rust ») ; sans siège, « `<Nature>` » seul (« À prendre »).
- **Ligne « En cours »** : `text` (le fait) ; rien s'il est `null`.
- **Durée** (« 6 min », « 1 h », « 3 j ») : la même fonction que le widget Ledge (`sinceLabel`), calculée à partir de `since`.

### Barre

- Glyphe drapeau (tracé `M5 21V4M5 4h12l-2.5 4L17 12H5`, trait 2, jointure arrondie), corail s'il y a au moins une carte `mine`, gris (`--at-ink2`) sinon.
- `ok` avec au moins une carte `mine` : le titre de la première carte `mine` en gras, la nature en gris, coupés ensemble à 220 px (`BarText`), puis la pastille « +N » s'il y en a d'autres (N = `counts.mine` − 1).
- `ok` sans carte `mine` : « `counts.running` missions en cours ». S'il n'y a aucune mission en cours : « `counts.waiting` missions en attente ». S'il n'y a aucune carte ouverte : « Aucune mission ». Au singulier : « 1 mission en cours », « 1 mission en attente ».
- Hors `ok` : le texte du tableau des états, en gris.
- `barHidden` est vrai seulement en `absent`. `barHint` : « Le tableau Missions de Ledge ». Ce texte n'est pas le nom du widget, pour que l'en-tête du menu ne dise « Missions OpenRig » qu'une fois. Décision de l'utilisateur du 2026-12-23 (2a).
- Le menu garde la largeur commune des menus de barre, 260 px, et non les 340 px de la maquette. Un titre trop long y est coupé par « … ». Décision (2a).
- `barMenu` :
  - en `ok` : une entrée par carte `mine` publiée (8 au plus), « `<titre>` · `<Nature>` », glyphe flèche (`ARROW` du widget Ledge), action `open` avec la charge `{ id }`. Puis « Ouvrir les missions » (action `open-board`) ;
  - en `stopped` et `unreachable` : seulement « Ouvrir les missions » ;
  - en `offline` et `outdated` : seulement « Ouvrir Ledge » (`open-app`) ;
  - en `absent` : rien.
- Signal : quand une nouvelle carte `mine` apparaît, l'élément s'illumine une fois en corail pendant 300 ms, comme le widget Ledge (`useFlash`). Rien si « réduire les animations » est actif.

### Tuile

En-tête : « Missions ». Chaque ligne et chaque carte est un `<button>` qui envoie `open` avec `{ id }`.

**Petite (1×1) :**
- En haut, « Missions » à gauche et le total ouvert à droite (`mine + waiting + running`) quand quelqu'un attend.
- Avec des cartes `mine` : leur nombre en corail, 44 px, puis « t'attend » ou « t'attendent ».
- Sinon, avec des missions en cours : leur nombre à l'encre normale, puis « en cours · N en attente » (sans « · N en attente » si N = 0).
- Sinon, avec des missions en attente : leur nombre, puis « en attente ».
- Sans aucune carte ouverte : « Aucune mission ».
- Au pied, au plus 12 points, calculés sur `counts` (pas sur `cards`) : d'abord `counts.mine` points corail pleins, puis `counts.waiting` anneaux gris, puis `counts.running` points bleus (`--info`), et on s'arrête à 12. Avec `counts.mine = 20`, la rangée fait 12 points corail.

**Large (2×1) :**
- En-tête : « Missions · N ouvertes » à gauche (« 1 ouverte » au singulier). À droite, « N t'attend(ent) » en corail, ou « rien ne t'attend ». Si `partial` : « Missions · lu en partie ».
- Trois lignes dans l'ordre du tri : point, titre en gras coupé, puis « siège · durée » à droite ; sans siège, la durée seule.
- La dernière ligne montre « siège · +N » au lieu de la durée s'il reste des cartes ouvertes (sans siège, « +N » seul). N = ouvertes − 3, calculé sur `counts`.
- Pas de marque « nouveau ». Sans carte ouverte : « Aucune mission » + « Rien d'ouvert dans OpenRig. ».

**Grande (2×2)** : hauteur utile 284 px, comme le widget Ledge (`LARGE_H`).
- En-tête (20 px) : « Missions » et, à droite, « N en cours · N en attente », précédé de « lu en partie · » si `partial`. Une partie à zéro est omise avec son « · » (« lu en partie · 2 en cours », comme dans la maquette) ; si les deux sont à zéro, il ne reste que « lu en partie » ou rien.
- **Section « À toi · N »** (N = `counts.mine`), puis au plus 2 cartes (70 px chacune, fond `--at-raise`, rayon 12) :
  - première ligne : le titre en gras coupé, la marque « nouveau » si `news`, la durée, la flèche ↗ ;
  - puis la phrase de la carte sur 2 lignes au plus, la nature en gras à l'encre (pas en corail : contraste en clair), le siège en gris.
  - Toute la carte est le bouton ; il n'y a pas de bouton « Ouvrir » (accepté par l'utilisateur).
- **Lignes**, après un filet : les cartes ouvertes qui restent, dans l'ordre du tri. Chaque ligne fait 34 px avec un écart de 4 : point, titre en gras, « nouveau » si `news`, durée à droite, puis en dessous le texte secondaire en gris.
  - Il en tient 6 sans carte, 3 avec une carte, 1 avec deux cartes.
  - La dernière montre « +N » au lieu de la durée s'il en reste.
- **Pied** : coche verte et « Livré · `counts.delivered` », s'il est supérieur à 0.
- Sans carte ouverte : « Aucune mission », « Rien d'ouvert dans OpenRig. », un bouton « Ouvrir les missions », et le pied « Livré » s'il y a lieu.

**Avis (états hors `ok`)**, dans les trois tailles :
- « Missions » en petit, le titre de l'état, une phrase et au plus un bouton, centrés verticalement et alignés à gauche.
- En petite taille, le titre seul, plus le bouton pour `offline` et `outdated`.

| État | Phrase (large et grande) | Bouton |
|---|---|---|
| `offline` | Le daemon ne tourne pas dans WSL. La tuile réessaie toutes les 30 s. | Démarrer Ledge (`open-app`) |
| `stopped` | Le tableau revient dès qu'OpenRig redémarre. | Ouvrir les missions (`open-board`) |
| `unreachable` | Ledge n'arrive pas à lire OpenRig. Il réessaie de lui-même. | Ouvrir les missions (`open-board`) |
| `outdated` | Ce Ledge ne connaît pas encore le tableau des missions. | Ouvrir Ledge (`open-app`) |
| `absent` | Les missions OpenRig se lisent par Ledge Desktop. | aucun |

Couleurs : les jetons de `apps/berth/src/styles/tokens.css` qu'utilise déjà le widget Ledge (`--at-coral`, `--at-ink`, `--at-ink2`, `--at-raise`, `--at-line`, `--info`, `--success`). Le survol de menu et le fond de bouton de la maquette sont dessinés à la main : le code prend les jetons existants.

### Actions

- **`open`**, charge `{ id }` : vérifie l'id (non vide, 200 caractères au plus, sans `"`, `\` ni caractère de contrôle). Puis lance `ledge-desktop.exe --open "{\"kind\":\"card\",\"machine\":\"local\",\"id\":\"<id>\"}"`.
- **`open-board`**, sans charge : lance `ledge-desktop.exe --open "{\"kind\":\"requests\"}"`.
- **`open-app`**, sans charge : lance Ledge Desktop sans cible, comme le widget Ledge.

`ledge-desktop.exe` se trouve comme pour le widget Ledge (`%LOCALAPPDATA%\Ledge Desktop\ledge-desktop.exe`, `ledge/link.rs:70-80`). Il se lance par `berth_shell::launch`.

## Ce qui change par rapport à l'existant

- La source `ledge` écrit pour la première fois vers le daemon : une seule requête `openrig.board` par connexion, à la condition ci-dessus.
- Elle lit `snapshot.daemon.openrigBoard`, qu'elle ignore aujourd'hui.
- Le lancement de Ledge Desktop gagne deux cibles, `card` et `requests`, à côté de `session`.
- Un nouveau widget `ledge-missions` : `packages/widgets/src/ledge-missions/` (manifeste, vue de tuile, vue de barre, lecture de la valeur), inscrit dans `packages/widgets/src/registry.ts`. Le widget Ledge ne change pas.

## Laissé au constructeur

- **Comment deux kinds partagent une connexion.** Aujourd'hui une `Source` n'a qu'un `kind()` et un `Publisher` (`sources/mod.rs:23-26`, `publisher.rs:41`). Deux voies : une source qui tient deux publishers, ou une seconde source branchée sur la connexion de la première. La règle à garder est un seul WebSocket et une seule lecture du token.
- **Le `machine` d'une carte locale.** La spec écrit `"local"`, la valeur qu'utilise Ledge Desktop pour sa machine locale (`asks/model.ts:4`). Avant de coder, vérifier dans `apps/desktop/src/open/target.ts` et dans le dispatch `openrig` que `"local"` ouvre bien la carte du daemon local.
- Les rendus `tools/render` pour chaque taille et chaque état, sur le modèle de `tools/render/ledge.cjs`, avec les données de la maquette.
- Les tests :
  - la commande d'une autorisation n'est jamais publiée ni journalisée. Le test prend un titre de mission distinct de la commande et vérifie que la commande n'apparaît nulle part dans la valeur publiée ni dans le journal. Le titre, lui, n'est pas filtré ;
  - une carte qui attend une demande du siège et porte aussi un ancien `denied` publie `text: null`, pas l'outil du refus ;
  - l'état `outdated` quand la capacité manque ;
  - les bornes 8 / 12 et les comptes ;
  - le tri ;
  - les mots ;
  - le singulier et le pluriel.

## Questions ouvertes

Aucune pour l'utilisateur. Un seul point a été tranché dans cette spec et n'était pas dans la maquette : une autorisation sans outil connu s'affiche « Autorisation de dev-rust », sans rien après. Elle vient d'une demande d'un siège ou d'une saisie en attente, et Ledge ne donne alors pas d'outil séparé de la commande. C'est la seule lecture compatible avec M6.

Relecture : review-qa, ligne qitem-20261223190935-c313f9a9 (C1, C2, m1 à m6 appliqués).
