# Berth — widget League of Legends

Date : 2026-12-12 · État : approche, maquette et design validés par le propriétaire le 2026-12-12. Lots 0 (contrat) et 1 (profil) réalisés, sur les branches `feat/widget-action-result` et `feat/lol-widget` ; lot 2 (direct) non commencé. Voir « Lots ».

Maquette : <https://claude.ai/artifact/Aqh64C1ypvboobbU3Kqse9> (planche « Widget League of Legends, trois tailles »). Elle fait foi pour la disposition, les tailles de texte et les couleurs ; ses chiffres sont des exemples.

## Intention

Le propriétaire joue à League of Legends et veut voir sur son bureau, sans ouvrir le client ni un site, où il en est : son rang, ses dernières parties, et pendant une partie le score en direct sur un second écran. La tuile doit marcher pour n'importe quel utilisateur de Berth sans rien configurer, puisque Berth est public.

## État actuel (origin/main d0edf1f, v0.5.0)

- Un widget avec données est un dossier `packages/widgets/src/<id>/`, une ligne dans `registry.ts` et une source Rust dans `apps/berth/src-tauri/src/sources/<id>.rs` (`docs/widgets.md`). La source publie du JSON (64 Kio au plus, une publication par seconde) et ne tourne que tant qu'une tuile de sa sorte existe.
- Le précédent le plus proche est `aircraft` : logique pure et analyse des réponses dans `berth-core` (`berth_core::aircraft`), client HTTP dans l'application (`aircraft_http.rs`), source mince. `reqwest` 0.13 (rustls) est déjà une dépendance.
- Une tuile ne peut pas charger d'image du réseau : la CSP est `default-src 'self'` et rien sous `packages/widgets/src` n'appelle `fetch`. La musique reçoit sa pochette en URL `data:` par une action dédiée (`mediaArt`). L'action générique `send(name, payload)` ne renvoie rien (`Promise<void>`, `Source::action -> Result<(), String>`).
- Les données d'une source ne survivent pas à un redémarrage de Berth.

## Ce qui a été vérifié sur la machine du propriétaire (2026-12-12, client ouvert, partie en cours)

Lecture seule, avec le jeton du fichier `lockfile` du dossier d'installation (`nom:pid:port:mot de passe:protocole`), en HTTPS sur `127.0.0.1`, authentification basique `riot:<mot de passe>`, certificat auto-signé.

| Besoin | Route | Réponse |
| --- | --- | --- |
| Phase du client | `GET /lol-gameflow/v1/gameflow-phase` | chaîne JSON, `"InProgress"` ce jour-là |
| Joueur | `GET /lol-summoner/v1/current-summoner` | `gameName`, `tagLine`, `puuid`, `profileIconId`, `summonerLevel` |
| Rang | `GET /lol-ranked/v1/current-ranked-stats` | `queueMap` : par file, `tier`, `division`, `leaguePoints`, `wins`, `losses`, `isProvisional`, `queueType` |
| Historique | `GET /lol-match-history/v1/products/lol/current-summoner/matches?begIndex=0&endIndex=49` (`MATCHES_PATH` ; la première version de la spec disait `endIndex=19`) | `games.games[]` : `gameId`, `gameCreation`, `gameDuration`, `queueId`, `gameMode`, `participants`, `participantIdentities`, `teams`. 50 parties renvoyées, dont les 20 plus récentes (`RECENT`) nourrissent les moyennes et la bande de résultats. Chaque partie ne contient que le participant du joueur : `participants` et `participantIdentities` ont une entrée, et `participantIdentities[0].player.puuid` est celui du joueur. `participants[0].stats` : `win`, `kills`, `deaths`, `assists`, `totalMinionsKilled`, `neutralMinionsKilled`, `visionScore`, `item0`… |
| Icône de champion | `GET /lol-game-data/assets/v1/champion-icons/<id>.png` | PNG, environ 28 Ko |
| Partie en direct | `GET https://127.0.0.1:2999/liveclientdata/allgamedata` (sans authentification) | `activePlayer` (`riotId`, `level`), `allPlayers[10]` (`championName`, `team`, `riotId`, `scores` : `kills`, `deaths`, `assists`, `creepScore`, `wardScore`, `items`), `gameData` (`gameTime`, `gameMode`) |
| Files du rang | `GET /lol-ranked/v1/current-ranked-stats` | `queueMap` a une entrée par file (`RANKED_SOLO_5x5`, `RANKED_FLEX_SR`, `JADE_RANKED_SOLO_5x5`, `RANKED_TFT`…), chacune avec un `queueType` égal à sa clé ; une entrée non classée a `tier` `""` et `division` `"NA"` |
| Champions | `GET /lol-game-data/assets/v1/champion-summary.json` | liste de `{ id, name, alias, squarePortraitPath, … }` |
| Emblème de rang | `/lol-game-data/assets/v1/ranked-emblem…`, `/lol-static-assets/…`, `/fe/lol-static-assets/images/ranked-emblem\|ranked-mini-crests/…` | non servi par le client : 400 ou 404 sur tous les chemins essayés. Décision : le lot 1 n'affiche pas d'emblème |
| Illustration, icône d'objet (lot 2) | `/lol-game-data/assets/v1/champions/<id>.json`, `/lol-game-data/assets/v1/items.json` | l'illustration est `skins[0].splashPath` ; l'icône d'un objet est `iconPath` |

Non vérifié, à vérifier par le constructeur avant de s'appuyer dessus :

- les routes de la file d'attente (`/lol-lobby/v2/lobby/matchmaking/search-state` ou équivalent) et de la sélection des champions ;

## Buts

- Une sorte de widget `lol`, en petite, large et grande taille, conforme à la maquette.
- Aucune configuration : le compte est celui du client ouvert sur la machine.
- La file classée, Solo ou Flex, se choisit dans les réglages, sur une page « League of Legends » sous « Configuration » (demande du propriétaire, planche « Réglages » de la maquette). Le choix vaut pour toutes les tuiles `lol`.
- Client fermé, la tuile montre le dernier relevé, y compris après un redémarrage de Berth, avec sa date.
- Les images du jeu (icônes de champions, emblème de rang, illustration du champion joué, objets) viennent du client local, sont mises en cache sur disque et s'affichent client fermé.
- La tuile suit la phase du client : profil, file d'attente, partie en cours, fin de partie.

## Hors périmètre

- L'API Riot en ligne (clé, Riot ID saisi) : écartée, voir Approches. À reprendre plus tard si le propriétaire veut un relevé à jour client fermé.
- Une vue dans la barre du haut (`Bar` du manifest).
- Les autres jeux Riot (TFT, Valorant), les modes sans score classique (Arena, Swarm) au-delà d'un affichage dégradé : rang et historique seulement.
- L'analyse des parties : c'est le rôle de lol-coach, un autre projet.
- Les LP gagnés quand le palier ou la division change (promotion, relégation) : la tuile montre alors le nouveau rang sans différence.

## À éviter absolument

- Que le jeton du `lockfile` apparaisse dans le journal, dans le snapshot ou dans un message d'erreur.
- Qu'une requête parte vers autre chose que `127.0.0.1` : ce widget n'utilise pas Internet.
- Écrire quoi que ce soit dans le client (toute requête autre que `GET`) : accepter une partie, changer un réglage, etc.
- Qu'une image, un nom de joueur ou un identifiant d'un vrai compte entre dans le dépôt : les fixtures de test sont anonymisées, aucune image Riot n'est commitée.
- Sonder le client quand aucune tuile `lol` n'existe.

## Contraintes

- Tout le Win32 et tout `unsafe` restent dans `berth-shell` ; `berth-core` n'a ni Windows ni Tauri ; `packages/widgets` n'a ni Tauri ni `fetch`.
- Textes affichés en français, code et documentation de code en anglais.
- Le client local est une interface non officielle de Riot, tolérée en lecture. Ses routes peuvent changer avec une mise à jour du jeu : une réponse qui ne se laisse pas analyser ne doit jamais faire tomber la source, seulement laisser la partie concernée de la tuile sur le dernier relevé.
- Mention légale de Riot dans le `README.md` : Berth n'est ni approuvé ni sponsorisé par Riot Games.
- Une build de développement utilise son propre dossier (`Berth-dev`), comme le reste de Berth.

## Approches

1. **Client local (retenue par le propriétaire).** La source lit le client League ouvert sur la machine et, en partie, l'interface du jeu sur le port 2999. Aucune clé, aucune configuration, score en direct complet, images servies en local. Limite : rien de neuf quand le client est fermé, d'où le cache.
2. **API Riot en ligne.** Données à jour client fermé, interface officielle. Écartée : il faut une clé par utilisateur (une clé ne peut pas être livrée dans un binaire public, une clé de développement expire en 24 h), un Riot ID à saisir, donc une page de réglages et un stockage de secret, et le direct y est très pauvre.
3. **Lire le serveur local de lol-coach.** Écartée : lie un widget public à un outil personnel du propriétaire.

## Design

### Découpage

- `crates/berth-core/src/lol/` : types de la vue publiée, analyse des réponses du client et du jeu, calculs (taux de victoire, KDA moyen, sbires par minute, différence de LP), choix de la cadence. Pur, testé sans Windows à partir de fixtures.
- `crates/berth-shell` : trouver le dossier d'installation du client en cours d'exécution (chemin de l'exécutable du processus `LeagueClientUx.exe`), pour lire son `lockfile`. Ne pas coder `C:\Riot Games` en dur.
- `apps/berth/src-tauri/src/lol_http.rs` : le client HTTP. Il n'accepte que des chemins et construit lui-même l'URL sur `127.0.0.1`. Il accepte le certificat auto-signé ; ce relâchement ne vaut que pour ce client, qui ne peut pas joindre un autre hôte. (Choix du rédacteur ; épingler le certificat racine de Riot est l'alternative si le constructeur la trouve aussi simple.)
- `apps/berth/src-tauri/src/sources/lol.rs` : la source, mince. Boucle, cache disque, images.
- `packages/widgets/src/lol/` : `manifest.ts`, `parse.ts`, le composant et un sous-composant par état, les tests.

### La vue publiée

Une valeur JSON, un état d'affichage et pas un journal :

- `state` : `unset` | `profile` | `queue` | `inGame` | `ended` ;
- `player` : nom Riot affiché ;
- `seenAt` : date du dernier relevé du profil, et `live` : vrai si le client répond en ce moment ;
- `queues` : pour chacune des deux files, `solo` et `flex` :
  - `rank` : palier, division, LP, ou « non classé » / placements en cours ;
  - `recent` : sur les 20 dernières parties de cette file, nombre de victoires et de défaites, KDA moyen, sbires par minute, et les résultats dans l'ordre ;
  - `games` : les 5 dernières parties de cette file (champion, durée, K/D/A, sbires par minute, résultat) ;
- selon l'état : `queue` (file, temps écoulé, attente estimée, rôles), `inGame` (champion, file, temps de jeu, K/D/A, sbires, niveau, vision, les deux équipes avec leur total de kills), `ended` (résultat, différence de LP, rang après, champion, K/D/A, durée, sbires, vision, objets).

Les images n'y figurent que par leur identifiant (`champion:103`, `item:3089`, `emblem:PLATINUM`, `splash:103`).

### Choix de la file

Un réglage `lol.queue` (`solo` ou `flex`, `solo` par défaut) dans `settings.json`, sur le modèle des réglages `aircraft` : un champ du schéma avec sa migration (version 7 → 8 : `origin/main` était déjà en version 7 quand cette spec a été écrite, qui comptait 6 → 7), une commande réservée à la fenêtre des réglages, et le réglage dans `snapshot.settings`. La page des réglages porte un groupe avec une ligne « File classée » et un sélecteur à deux segments, deux vrais `<button>` avec `aria-pressed`. La source publie les deux files ; la tuile lit le réglage dans le snapshot et montre la file choisie, donc un changement de file s'affiche sans attendre le client.

Choix du rédacteur : la file choisie commande tout le profil, le rang comme le taux de victoire et la liste des parties, pour que les chiffres voisins parlent de la même chose. Les parties normales et ARAM n'apparaissent donc pas dans le profil d'une file où le joueur a des parties. Repli, validé par le propriétaire : sans aucune partie dans la file choisie, la tuile affiche « Non classé » et les dernières parties toutes files confondues, avec le nom de la file sur chaque ligne ; la vue publie donc aussi ce relevé toutes files (`all`). Il faut assez d'historique pour 20 parties d'une file : demander plus de 20 parties au client (plafond à vérifier) et montrer ce qu'on a, avec le vrai nombre (« sur 12 »). Les états de file d'attente, de partie et de fin de partie montrent la partie réelle, quelle que soit la file choisie ; la différence de LP n'apparaît que pour une partie classée.

La sélection des champions s'affiche comme la file d'attente, avec le libellé « Sélection des champions ». Une partie regardée en spectateur ou en rediffusion (pas de joueur actif) laisse la tuile sur le profil.

### Cadence

Rien tant qu'aucune tuile `lol` n'existe. Ensuite :

- client introuvable : chercher le processus toutes les 5 s ;
- client ouvert : phase toutes les 5 s ; rang et historique à l'ouverture, à chaque sortie de partie, puis toutes les 5 minutes ;
- en partie : `allgamedata` toutes les secondes (la limite de publication du contrat), et le temps de jeu vient de cette réponse, pas d'une horloge de la tuile ;
- fin de partie : l'état `ended` reste tant que le client est en phase de fin de partie, puis la tuile revient au profil.

L'état `ended` se construit avec ce qu'on a déjà (choix du rédacteur) : le dernier relevé du direct pour le champion, K/D/A, sbires, vision, objets et durée ; le résultat depuis la route de fin de partie du client si elle existe, sinon depuis l'historique dès qu'il contient la partie. Un champ que le client ne fournit pas est simplement absent de la tuile : cela ne bloque pas le lot. La différence de LP est affichée au mieux : elle apparaît quand le relevé de rang d'après la partie arrive pendant que l'état `ended` est encore affiché, sinon jamais ; elle n'est pas reportée sur le profil.

La différence de LP est l'écart entre le relevé de rang d'avant la partie et celui d'après, pour la même file, le même palier et la même division.

### Cache disque

Dans `%LOCALAPPDATA%\Berth\lol\` (ou `Berth-dev`) : la dernière vue de profil publiée, et un dossier d'images. Au démarrage, la source publie la vue du cache avec `live` faux. Sans cache et sans client : état `unset`, « Ouvrir le client League of Legends une fois pour lier le profil. ». Le cache ne contient ni jeton ni identifiant de compte autre que le nom affiché.

### Images

Extension du contrat de widget, utile à d'autres widgets : `Source::action` renvoie une valeur JSON (`Result<serde_json::Value, String>`) et `send` devient `Promise<unknown>`. La tuile demande `send("image", { id })` et reçoit une URL `data:`, ou `null` si l'image n'est ni dans le cache ni disponible. Un hook `useSourceImage(id)` sur le modèle de `music/useArt.ts`. La source va chercher l'image au client à la première demande et l'écrit dans le cache.

Une image absente ne casse pas la disposition : pastille aux initiales pour un champion, rien pour l'emblème et les objets, fond uni pour l'illustration. `docs/widgets.md` et l'ADR 0010 sont mis à jour pour le retour de `send`.

### La tuile

Conforme à la maquette, en thème sombre et clair avec les jetons existants (`--at-ink`, `--at-ink2`, `--at-line2`, `--at-raise`, `--at-coral`, `--info`) :

- victoire : pastille pleine `--info` ; défaite : anneau `--at-coral`. La forme distingue les deux, pas seulement la couleur ;
- client fermé : mêmes tuiles de profil, la date du relevé (« Vu hier à 23:10 ») à la place du nom ;
- le texte posé sur l'illustration garde un contraste de 4,5:1 grâce au voile sombre de la maquette, dans les deux thèmes ;
- aucun bouton sur la tuile : elle ne fait qu'afficher.

### Lots

0. **Contrat.** `send` qui renvoie une valeur, avec l'ADR 0010 et `docs/widgets.md`, dans une PR à part et d'abord : `docs/widgets.md` demande un widget par PR. (Choix du rédacteur ; valider cette spec vaut accord pour changer le contrat.) Réalisé, branche `feat/widget-action-result`.
1. **Profil.** Source, cache, réglage et page de la file, images de champions et emblème, états `unset` et `profile`, les trois tailles. Livrable seul. Réalisé, branche `feat/lol-widget` ; la recette sur la machine du propriétaire est dans `docs/recette/lol-lot-1.md`. Écart avec la maquette : pas d'emblème de rang dans ce lot, car le client n'en sert aucun (voir le tableau « vérifié ») et la spec interdit l'accès à Internet. La tuile affiche déjà un emblème si la source en fournit un un jour ; la source n'en demande aucun.
2. **Direct.** États `queue`, `inGame`, `ended`, illustration et objets. Non commencé.

### Comportements décidés et limites du lot 1

- Une file avec un rang mais sans partie récente montre son rang et une liste vide (« Aucune partie récente »). Le repli sur toutes les files ne s'applique que si la file n'a ni rang ni partie.
- Un palier vide (ou `NONE`) se lit « Non classé », placements compris : le lot 1 n'affiche pas de placements en cours. La source publie alors `rank: null` ; la tuile traite aussi un palier vide comme « Non classé », pour un cache écrit par une version antérieure.
- La lecture du profil est tout ou rien : si une des routes échoue (statut HTTP d'erreur ou réponse qui ne se laisse pas analyser), toute la vue précédente reste affichée, nom et rang compris. Une route refusée est redemandée après 5, 15, 30 puis 60 s tant qu'elle refuse ; les 5 minutes ne reprennent qu'après une lecture complète. Un `lockfile` différent (client relancé, peut-être un autre compte) fait relire le profil aussitôt.
- Pas de relecture à la sortie d'une partie dans le lot 1 (la phase du client n'est pas suivie) : le rang et les LP peuvent avoir jusqu'à 5 minutes de retard après une partie.

### Tests et recette

- `berth-core` : analyse de chaque réponse à partir de fixtures enregistrées puis anonymisées (noms, `puuid`, identifiants remplacés), calculs, cadence, réponse mal formée.
- `packages/widgets` : `parse.ts`, un rendu par état et par taille, le contrat du registre (état vide sans erreur).
- Test Rust existant : `kind()` de la source égal au `kind` du manifest.
- Capture des fixtures : seule la machine du propriétaire a un client et un compte. Le constructeur les enregistre lui-même en lecture seule depuis WSL (`curl.exe` de Windows, jeton du `lockfile`), pendant que le propriétaire a le client dans l'état voulu. Le lot 1 commence par cette capture, client ouvert hors partie (joueur, rang, historique avec `participants[].stats`, chemins d'images) ; le lot 2 attend que le propriétaire passe par une file, une sélection, une partie et une fin de partie classée. Rien n'est écrit contre une forme de réponse devinée.
- Recette sur la machine du propriétaire : client fermé sans cache, client ouvert, file, partie sur le second écran, fin de partie classée, client fermé puis Berth redémarré. Rendus de chaque taille joints à la PR.

## Laissé au constructeur

- Le nom et la forme exacte des champs de la vue.
- Réduire ou non les images avant de les encoder (une icône fait 28 Ko en 128 px pour un affichage en 28 px).
- La façon de trouver le processus du client dans `berth-shell`, en réutilisant ce qui existe pour le dock si possible.
- L'éviction du cache d'images.
- Le libellé français de chaque file à partir de `queueId`.
