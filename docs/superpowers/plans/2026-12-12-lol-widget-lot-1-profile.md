# Widget League of Legends, lots 0 et 1 (contrat, profil) — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** une tuile `lol` en trois tailles qui montre le rang et les dernières parties de la file choisie dans les réglages, lus sur le client League of Legends local, avec cache disque et images du jeu.

**Architecture:** le patron du widget `aircraft`. `berth-core::lol` (pur) analyse les réponses du client et construit la vue ; `berth-shell` trouve le dossier du client ; l'application porte le client HTTP (`127.0.0.1` seulement) et une source mince avec son cache ; `packages/widgets/src/lol` dessine. Avant le widget, une PR à part fait renvoyer une valeur à `send`, pour que la tuile reçoive ses images.

**Tech Stack:** celle d'`origin/main` v0.5.0 : Rust 2021, Tauri 2, `reqwest` 0.13 (rustls), `windows` 0.62, React 19, TypeScript strict, Vitest.

**Spec:** `docs/superpowers/specs/2026-12-12-lol-widget-design.md`. Maquette : <https://claude.ai/artifact/Aqh64C1ypvboobbU3Kqse9>, planches « Widget League of Legends, trois tailles » (ligne « Profil » et tuile « Autres moments » petite) et « Réglages ». Le lot 2 (file, partie, fin de partie) aura son propre plan, après capture de ces états.

## Global Constraints

- Partir d'`origin/main`, pas du `main` local (il a divergé). Deux branches, deux PR : `feat/widget-action-result` (partie A), puis `feat/lol-widget` (partie B) une fois A fusionnée.
- Aucune requête vers un autre hôte que `127.0.0.1` ; uniquement des `GET` vers le client.
- Le mot de passe du `lockfile` n'apparaît ni dans le journal, ni dans le snapshot, ni dans un message d'erreur, ni dans le cache.
- Aucun nom de joueur, `puuid` ou identifiant de compte réel, et aucune image Riot, dans le dépôt.
- Tout Win32 et `unsafe` dans `berth-shell` ; `berth-core` sans Windows ni Tauri ; rien sous `packages/widgets/src` n'importe `@tauri-apps/*` ni n'appelle `fetch`.
- Textes affichés en français ; code, identifiants et commentaires de documentation en anglais ; TSDoc sur chaque export, doc Rust sur chaque item public.
- Une réponse du client qui ne s'analyse pas ne fait jamais paniquer la source : la tuile garde le dernier relevé.
- Commits Conventional Commits en anglais, sans scope. Avant chaque commit, la commande la plus étroite qui couvre le changement ; `tools/check.sh` avant chaque PR.
- Rust : `tools/win/berth-win cargo …` (machine Windows du propriétaire). TypeScript : dans WSL.

## Review Focus

1. `lockfile` présent mais client mort (connexion refusée) : traité comme client fermé, la vue du cache reste, une seule ligne de journal par changement d'état. Test en Task 6.
2. Compte non classé, placements en cours, historique vide, partie à 0 mort ou de durée nulle : « Non classé », aucun `NaN`, aucune division par zéro. Tests en Task 3.
3. Identifiant d'image venu de la tuile et forgé (`champion:../../x`, `item:1`) : refusé, aucun fichier lu ni requête émise. Test en Task 3.
4. Maître, Grand Maître, Challenger : la division vaut `NA` ; la tuile montre le palier seul. Tests en Task 3 et Task 7.
5. Fichier de cache corrompu ou d'une ancienne forme : ignoré, état `unset`, pas d'erreur. Test en Task 3.

---

## Partie A — PR « send returns a value »

### Task 1: `Source::action` et `send` renvoient une valeur

**Files:**
- Modify: `apps/berth/src-tauri/src/sources/mod.rs` (trait `Source`, test `the_default_action_is_refused`), et chaque source qui implémente `action`
- Modify: `apps/berth/src-tauri/src/commands/widgets.rs` (`widget_action`)
- Modify: `apps/berth/src/lib/ipc.ts` (`widgetAction`), `apps/berth/src/views/widget/WidgetWindow.tsx`, `apps/berth/src/views/widget/WidgetWindow.test.tsx`
- Modify: `packages/widgets/src/actions.ts`, les tests qui construisent un `WidgetActions` (`music/Music.test.tsx`, `weather/Weather.test.tsx`)
- Modify: `tools/new-widget/scaffold.mjs` et son test si le squelette écrit une `action`
- Modify: `docs/widgets.md` (« Actions from the widget to its source »), `docs/adr/0010-open-widget-contract.md`

**Interfaces:**
- Produces (Rust): `fn action(&self, tile: InstanceId, name: &str, payload: serde_json::Value) -> Result<serde_json::Value, String>` ; une action sans résultat renvoie `Ok(serde_json::Value::Null)`. `widget_action` renvoie `Result<serde_json::Value, String>`.
- Produces (TS): `send(name: string, payload?: unknown): Promise<unknown>` ; le contexte par défaut résout `null`.

- [ ] **Step 1: tests qui échouent.** Dans `WidgetWindow.test.tsx`, un test `send resolves with the source's answer` : `invoke` simulé renvoie `{ ok: 1 }` pour `widget_action`, et la promesse de `send("ping")` résout `{ ok: 1 }`. Dans `sources/mod.rs`, une source factice dont `action` renvoie `Ok(json!({"a": 1}))` et un test qui l'affirme.
- [ ] **Step 2:** `pnpm --filter @berth/app test` et `tools/win/berth-win cargo test -p berth sources` échouent (types).
- [ ] **Step 3:** changer les signatures ci-dessus et tous leurs appelants ; `ipc.widgetAction` devient `invoke<unknown>`.
- [ ] **Step 4:** mettre à jour `docs/widgets.md` (la promesse résout la valeur JSON de la source, `null` par défaut) et l'ADR 0010.
- [ ] **Step 5:** `tools/check.sh` passe. `pnpm exec typedoc` sans avertissement.
- [ ] **Step 6:** commit `feat: let a widget action return a value to its tile`, PR selon `.github/pull_request_template.md`.

---

## Partie B — PR « League of Legends widget »

### Task 2: capture et anonymisation des fixtures

Demande au propriétaire : client League ouvert, hors partie.

**Files:**
- Create: `crates/berth-core/tests/fixtures/lol/summoner.json`, `ranked.json`, `matches.json`, `champions.json`, `ranked-unranked.json`, `matches-empty.json`

- [ ] **Step 1:** depuis WSL, lire le `lockfile` (dossier du processus `LeagueClientUx.exe`, sur cette machine `C:\Riot Games\League of Legends`) et, avec `/mnt/c/Windows/System32/curl.exe -sk -u riot:<mot de passe>`, enregistrer hors du dépôt : `/lol-summoner/v1/current-summoner`, `/lol-ranked/v1/current-ranked-stats`, `/lol-match-history/v1/products/lol/current-summoner/matches?begIndex=0&endIndex=49`, `/lol-game-data/assets/v1/champion-summary.json`. Ne jamais afficher ni écrire le mot de passe.
- [ ] **Step 2:** noter dans la spec (tableau « vérifié ») ce que la capture établit : les champs de `participants[].stats` utilisés (`win`, `kills`, `deaths`, `assists`, `totalMinionsKilled`, `neutralMinionsKilled`), comment retrouver le joueur dans une partie (`participantIdentities[].player.puuid`), le nombre de parties réellement renvoyées pour `endIndex=49`, et le chemin de l'emblème de rang servi par le client (essayer `/lol-game-data/assets/v1/…` et `/lol-static-assets/…`). Si un champ n'existe pas sous ce nom, corriger Task 3 avant de l'écrire. Si aucun emblème n'est servi, la tuile n'en montre pas (la spec l'autorise).
- [ ] **Step 3:** anonymiser : `gameName` → `Joueur1`…, `tagLine` → `TEST`, `puuid` → `puuid-1`…, `summonerId`, `accountId`, `currentAccountId` → entiers 1, 2…, cohérents entre fichiers. Réduire `matches.json` à 25 parties mêlant solo (420), flex (440) et ARAM (450), `champions.json` aux champions de ces parties. `ranked-unranked.json` : la même forme, `tier` vide et 0 partie ; `matches-empty.json` : `games.games` vide.
- [ ] **Step 4:** vérifier : `grep -ri "<vrai gameName>" crates/berth-core/tests/fixtures/lol` ne trouve rien ; aucun `puuid` de 78 caractères.
- [ ] **Step 5:** commit `test: add anonymised League client fixtures`.

### Task 3: `berth-core::lol`, analyse, vue et cache

**Files:**
- Create: `crates/berth-core/src/lol/mod.rs` (types, constantes), `client.rs` (analyse), `profile.rs` (construction de la vue), `lockfile.rs`, `images.rs`, `cache.rs`
- Modify: `crates/berth-core/src/lib.rs` (`pub mod lol;`)

**Interfaces (Produces), tout en `serde(rename_all = "camelCase")` :**

```rust
pub enum Queue { Solo, Flex }                       // serde "solo" | "flex", Default = Solo
pub struct LolSettings { pub queue: Queue }         // serde(default)
pub struct Rank { pub tier: String, pub division: Option<String>, pub lp: u32, pub provisional: bool }
pub struct Game { pub champion_id: u32, pub champion: String, pub queue_id: u32, pub duration_s: u32,
                  pub kills: u32, pub deaths: u32, pub assists: u32, pub cs_per_min: f32, pub win: bool }
pub struct Recent { pub wins: u32, pub losses: u32, pub kda: Option<f32>, pub cs_per_min: Option<f32>,
                    pub results: Vec<bool> }        // newest first, at most RECENT
pub struct QueueView { pub rank: Option<Rank>, pub recent: Recent, pub games: Vec<Game> }  // games: at most SHOWN
pub enum LolState { Unset, Profile }                // serde "unset" | "profile"
pub struct LolView { pub state: LolState, pub player: Option<String>, pub seen_at: Option<u64>,  // ms since epoch
                     pub live: bool, pub solo: QueueView, pub flex: QueueView, pub all: QueueView }
pub const RECENT: usize = 20; pub const SHOWN: usize = 5;
pub const SOLO_QUEUE_ID: u32 = 420; pub const FLEX_QUEUE_ID: u32 = 440;
pub const PROCESS_STEP: Duration = 5 s; pub const PHASE_STEP: Duration = 5 s; pub const PROFILE_STEP: Duration = 300 s;

// client.rs — paths and parsers; every parser returns Err(String) on a shape it does not know
pub const SUMMONER_PATH: &str; pub const RANKED_PATH: &str; pub const MATCHES_PATH: &str; pub const CHAMPIONS_PATH: &str;
pub struct Player { pub name: String, pub puuid: String }
pub struct Ranks { pub solo: Option<Rank>, pub flex: Option<Rank> }
pub fn parse_summoner(body: &str) -> Result<Player, String>;
pub fn parse_ranked(body: &str) -> Result<Ranks, String>;      // by each entry's `queueType`, never by map key
pub fn parse_matches(body: &str, puuid: &str, champions: &HashMap<u32, String>) -> Result<Vec<Game>, String>;
pub fn parse_champions(body: &str) -> Result<HashMap<u32, String>, String>;

// profile.rs
pub fn build(player: &Player, ranks: Ranks, games: &[Game], seen_at: u64) -> LolView;   // state Profile, live true
impl LolView { pub fn unset() -> LolView; pub fn stale(self) -> LolView; }              // stale: live = false

// lockfile.rs
pub struct Lockfile { pub port: u16, pub password: String }    // Debug prints the port only
pub fn parse_lockfile(text: &str) -> Option<Lockfile>;         // "name:pid:port:password:protocol"

// images.rs
pub fn image_path(id: &str) -> Option<String>;   // "champion:<digits>" | "emblem:<TIER uppercase letters>" -> client path
pub fn image_file(id: &str) -> Option<String>;   // same ids -> "champion-103.png", "emblem-PLATINUM.png"

// cache.rs
pub fn load(dir: &Path) -> Option<LolView>;      // dir/profile.json; None when missing or unreadable
pub fn save(dir: &Path, view: &LolView) -> std::io::Result<()>;   // creates dir; writes a temp file then renames
```

Règles que les signatures ne disent pas :

- `Rank` : `tier` en majuscules tel que le client le donne ; `division` vaut `None` quand le client donne `NA` ou vide ; `rank` vaut `None` quand `tier` est vide ou `NONE` et que le joueur n'est pas en placements.
- `Recent.kda` = (kills + assists) / max(deaths, 1) sur l'ensemble ; `None` sans partie. `cs_per_min` = sbires / minutes, 0 pour une durée nulle. Une valeur non finie n'est jamais produite.
- `solo` et `flex` ne retiennent que les parties de `queue_id` 420 et 440 ; `all` retient tout. Les parties sont triées de la plus récente à la plus ancienne.
- Le joueur d'une partie est le participant dont l'identité porte `puuid` ; une partie où il est introuvable est ignorée, pas une erreur.

- [ ] **Step 1: tests qui échouent**, un module de test par fichier, sur les fixtures de Task 2 (`include_str!`) :
  - `parse_summoner_reads_name_and_puuid` : `Joueur1`, `puuid-1`.
  - `parse_ranked_finds_queues_by_queue_type` : `solo` et `flex` trouvés bien que les clés de `queueMap` ne soient pas `RANKED_SOLO_5x5` ; valeurs de la fixture.
  - `parse_ranked_unranked_gives_none` sur `ranked-unranked.json`.
  - `apex_tiers_have_no_division` : entrée `MASTER` / `NA` → `division == None`.
  - `parse_matches_keeps_the_players_line` : K/D/A, durée, `win`, nom de champion de la première partie de la fixture.
  - `a_game_without_the_player_is_skipped`.
  - `a_body_that_is_not_the_expected_json_is_an_error` : `"[]"`, `"{}"`, `"<html>"` pour chaque analyseur, sans panique.
  - `build_splits_games_by_queue` : `solo.games` tous en 420, `flex.games` tous en 440, `all.games.len() == SHOWN`, `results.len() <= RECENT`.
  - `build_on_no_games_has_no_averages` : `kda == None`, `cs_per_min == None`, `wins + losses == 0`.
  - `zero_deaths_and_zero_duration_stay_finite`.
  - `parse_lockfile_reads_port_and_password` sur `"LeagueClient:1234:51234:secret:https"` ; `None` pour `""`, `"a:b"`, un port non numérique.
  - `lockfile_debug_hides_the_password` : `format!("{lock:?}")` ne contient pas `secret`.
  - `image_ids` : `champion:103` → chemin `/lol-game-data/assets/v1/champion-icons/103.png` et fichier `champion-103.png` ; `None` pour `champion:../../x`, `champion:`, `item:1`, `emblem:plat/../x`, `""`.
  - `cache_round_trips` (avec `tempfile`), `cache_ignores_a_corrupt_file` (fichier `{"state":` tronqué → `None`), `cache_missing_dir_is_none`.
- [ ] **Step 2:** `tools/win/berth-win cargo test -p berth-core lol` échoue à la compilation.
- [ ] **Step 3:** écrire le module selon les interfaces et les règles ci-dessus. Le chemin de l'emblème dans `image_path` est celui trouvé en Task 2 ; s'il n'y en a pas, `emblem:*` renvoie `None`.
- [ ] **Step 4:** les tests passent ; `tools/win/berth-win cargo clippy -p berth-core --all-targets -- -D warnings`.
- [ ] **Step 5:** commit `feat: parse the League client and build the lol profile view`.

### Task 4: le réglage de file et sa page

**Files:**
- Modify: `crates/berth-core/src/settings/schema.rs` (champ `lol: LolSettings`), `settings/migrate.rs` (6 → 7 à l'écriture du plan ; réalisé en 7 → 8, `origin/main` étant déjà en version 7), `crates/berth-core/src/core/` (un `set_lol_queue`, sur le modèle de `core/aircraft.rs`), `crates/berth-core/src/snapshot.rs` (`settings.lol`)
- Modify: `packages/widgets/src/snapshot.ts`, `snapshotGuards.ts`, la fixture de snapshot et leurs tests
- Create: `apps/berth/src-tauri/src/commands/lol.rs` ; Modify: `commands/mod.rs`, `main.rs`, `commands/allow_list.rs`, `capabilities/settings.json`
- Create: `apps/berth/src/views/settings/pages/Lol.tsx`, `Lol.test.tsx` ; Modify: `SettingsWindow.tsx` (`PAGES`), `Sidebar.tsx` (entrée `sub: true` après « Avions »), `lib/ipc.ts` (`SettingsPage`, `intents.setLolQueue`)

**Interfaces:**
- Consumes: `Queue`, `LolSettings` (Task 3).
- Produces: `Core::set_lol_queue(&mut self, queue: Queue)` ; commande `set_lol_queue(queue: Queue) -> Result<(), Refusal>` réservée à la fenêtre des réglages ; `snapshot.settings.lol: { queue: "solo" | "flex" }` ; page `"lol"`.

- [ ] **Step 1: tests qui échouent.** `migrate.rs` : `v6_to_v7_adds_the_lol_settings` (queue `Solo`) et `an_unknown_queue_falls_back_to_solo` (`{"version":7,"lol":{"queue":"aram"}}`). Core : `set_lol_queue_is_saved_and_published`. `snapshotGuards.test.ts` : un snapshot sans `settings.lol` est refusé, `queue: "aram"` aussi. `Lol.test.tsx` : la page s'intitule « League of Legends », le segment « Solo » a `aria-pressed="true"` pour `queue: "solo"`, un clic sur « Flex » appelle `set_lol_queue` avec `{ queue: "flex" }`.
- [ ] **Step 2:** les voir échouer (`cargo test -p berth-core settings`, `pnpm --filter @berth/widgets test`, `pnpm --filter @berth/app test`).
- [ ] **Step 3:** implémenter. Textes exacts de la page : titre « League of Legends », sous-titre « Le rang et les dernières parties, lus sur le client du jeu. », ligne « File classée », légende « Le rang, le taux de victoire et les parties suivent cette file. », segments « Solo » et « Flex » (`role="group"`, `aria-label="File classée"`, classe `berth-seg` existante), note sous le groupe « Le profil vient du client League of Legends ouvert sur ce PC. Rien n’est envoyé sur Internet. ». Libellé de la barre latérale : « League of Legends ».
- [ ] **Step 4:** tests verts, `pnpm -r exec tsc --noEmit`, `pnpm exec eslint .`.
- [ ] **Step 5:** commit `feat: add the ranked queue setting of the lol widget`.

### Task 5: `berth-shell`, dossier du client et dossier de cache

**Files:**
- Modify: `crates/berth-shell/src/process.rs`, `crates/berth-shell/src/paths.rs`, `crates/berth-shell/src/lib.rs` (exports), `crates/berth-shell/README.md`, le pendant vide hors Windows s'il existe pour ces modules

**Interfaces (Produces):**
- `pub fn process_dir(exe_name: &str) -> Option<PathBuf>` : dossier de l'exécutable du premier processus dont le nom de fichier égale `exe_name` sans tenir compte de la casse (instantané Toolhelp32 puis `image_path`) ; `None` s'il n'y en a pas. Lecture seule.
- `pub fn cache_dir(name: &str) -> PathBuf` : `%LOCALAPPDATA%\Berth\<name>` (`Berth-dev` en build de développement).

- [ ] **Step 1: tests qui échouent** (Windows) : `process_dir_finds_the_running_test_binary` (nom de fichier de `std::env::current_exe()` → son dossier), `process_dir_of_an_unknown_name_is_none` (`"no-such-berth-process.exe"`), `cache_dir_is_under_this_builds_local_folder` (se termine par `Berth-dev\lol` en test, sous `LOCALAPPDATA`).
- [ ] **Step 2:** `tools/win/berth-win cargo test -p berth-shell process paths` échoue.
- [ ] **Step 3:** implémenter ; ajouter au `Cargo.toml` la fonctionnalité `windows` de Toolhelp si elle manque.
- [ ] **Step 4:** tests verts, clippy.
- [ ] **Step 5:** commit `feat: find a running process's folder by its executable name`.

### Task 6: le client HTTP et la source

**Files:**
- Create: `apps/berth/src-tauri/src/lol_http.rs`, `apps/berth/src-tauri/src/sources/lol.rs`
- Modify: `apps/berth/src-tauri/src/sources/mod.rs` (`mod lol;`, `Arc::new(lol::LolSource::new())`), `main.rs` si le client HTTP est un état géré

**Interfaces:**
- Consumes: tout Task 3 ; `process_dir`, `cache_dir` (Task 5) ; `Source` avec retour `Value` (Task 1) ; `crate::png::png_data_url`.
- Produces:
  - `LolHttp::new() -> LolHttp` ; `LolHttp::get(&self, lock: &Lockfile, path: &str) -> Result<Vec<u8>, String>`. L'URL est `https://127.0.0.1:{port}{path}` ; un `path` qui ne commence pas par `/` est refusé. Authentification basique `riot`. Délai 5 s. Le certificat auto-signé est accepté par ce client seulement. Le message d'erreur est le statut HTTP ou l'erreur `reqwest` sans son URL.
  - `LolSource` : `kind()` = `"lol"`. Action `image` avec `{ "id": string }` → `Value::String(data URL)` ou `Value::Null` ; toute autre action est refusée.
- Nom du processus du client : `LeagueClientUx.exe`. Dossier de cache : `cache_dir("lol")`, images dans son sous-dossier `images`.

Comportement de `run` :

1. Au premier `wanted()`, publier `cache::load` passé par `stale()`, sinon `LolView::unset()`.
2. Tant que `wanted()` : chercher le client toutes les `PROCESS_STEP`. Client trouvé et `lockfile` lu : charger une fois les champions, puis joueur, rang et historique à l'ouverture et toutes les `PROFILE_STEP` ; publier `build(…)` et l'écrire dans le cache.
3. Une requête qui échoue ou une réponse qui ne s'analyse pas : garder la vue courante ; si le client ne répond plus, la republier avec `stale()`. Une ligne de journal par changement d'état (ouvert, fermé, analyse refusée avec le nom de la route), jamais par tentative.

Pour tester sans client ni Tauri, extraire la décision dans une fonction pure du même fichier : `fn refresh(fetch: &dyn Fn(&str) -> Result<Vec<u8>, String>, champions: &mut Option<HashMap<u32, String>>, now_ms: u64) -> Result<LolView, String>`, et la lecture d'image dans `fn image(fetch: &dyn Fn(&str) -> Result<Vec<u8>, String>, dir: &Path, id: &str) -> Option<String>` (le cache d'abord, sinon le client, puis écriture dans le cache).

- [ ] **Step 1: tests qui échouent** dans `sources/lol.rs`, avec un `fetch` factice qui sert les fixtures de Task 2 :
  - `refresh_builds_the_profile_from_the_four_routes` : `state == Profile`, `live`, `player == "Joueur1"`.
  - `refresh_fails_when_the_client_refuses` : `fetch` renvoie `Err("connection refused")` → `Err`, sans panique.
  - `refresh_fails_on_a_route_that_changed_shape` : `"{}"` pour le rang → `Err` qui nomme la route.
  - `image_refuses_a_forged_id` : `champion:../../x` → `None` et `fetch` jamais appelé.
  - `image_is_served_from_the_cache_without_the_client` : fichier présent, `fetch` en erreur → une URL `data:image/png;base64,…`.
  - `image_is_fetched_once_then_cached` : deux appels, `fetch` appelé une fois.
  - `lol_http_refuses_a_path_without_a_slash` : `get(&lock, "evil.example/x")` → `Err`, sans requête.
  - Le test existant `every source kind matches a manifest` échoue tant que Task 7 n'a pas créé le manifest : écrire Task 7 avant de lancer la suite complète.
- [ ] **Step 2:** `tools/win/berth-win cargo test -p berth lol` échoue.
- [ ] **Step 3:** implémenter `lol_http.rs`, puis la source.
- [ ] **Step 4:** tests verts, clippy `-D warnings`.
- [ ] **Step 5:** commit `feat: read the League client and publish the lol profile`.

### Task 7: la tuile

**Files:**
- Create: `packages/widgets/src/useSourceImage.ts`, `useSourceImage.test.tsx`
- Create: `packages/widgets/src/lol/manifest.ts`, `parse.ts`, `parse.test.ts`, `format.ts`, `format.test.ts`, `Lol.tsx`, `Lol.test.tsx`
- Modify: `packages/widgets/src/registry.ts` (`entry(lolManifest),`), `packages/widgets/src/index.ts`

**Interfaces:**
- Consumes: la vue JSON de Task 3 dans `snapshot.widgets.lol` ; `snapshot.settings.lol.queue` (Task 4) ; `send("image", { id })` (Task 1, Task 6).
- Produces:
  - `useSourceImage(id: string | null): string | null` : sur le modèle de `music/useArt.ts`, avec `send("image", { id })` ; ne garde que la réponse de l'identifiant courant ; une réponse qui n'est pas une chaîne `data:` donne `null`.
  - `parseLol(raw: unknown): LolView | null` ; `interface LolData { view: LolView | null; queue: "solo" | "flex" }`.
  - `lolManifest: WidgetManifest<LolData>` : `kind: "lol"`, `name: "League of Legends"`, `description: "Le rang et les dernières parties ; le détail des parties en grand."`, `sizes: ["small", "wide", "large"]`, `select: (s) => ({ view: parseLol(s.widgets.lol), queue: s.settings.lol.queue })`.
  - `format.ts` : `tierLabel(tier)` (IRON Fer, BRONZE Bronze, SILVER Argent, GOLD Or, PLATINUM Platine, EMERALD Émeraude, DIAMOND Diamant, MASTER Maître, GRANDMASTER Grand Maître, CHALLENGER Challenger ; inconnu → le texte reçu), `rankLabel(rank)` (« Platine II », « Maître », `null` → « Non classé »), `queueLabel(queueId)` (420 Solo, 440 Flex, 450 ARAM, 400, 430 et 490 Normale, autre → « Autre »), `seenLabel(seenAt, now)` (« Vu à 23:10 » le jour même, « Vu hier à 23:10 », sinon « Vu le 3 déc. »), `decimal(n)` à une décimale en `fr-FR`.

Disposition : celle de la maquette, ligne « Profil », avec les jetons CSS de Berth (pas les hexadécimaux de la maquette) : `--at-ink`, `--at-ink2`, `--at-line2`, `--at-raise`, `--info` (victoire, pastille pleine de 8 px), `--at-coral` (défaite, anneau de 8 px, trait de 2 px). Règles :

- Vue `null` ou `state: "unset"` : légende « League of Legends » et « Ouvrir le client League of Legends une fois pour lier le profil. ».
- La file montrée est `queue` ; si elle n'a aucune partie (`wins + losses == 0`) et pas de rang, la tuile montre « Non classé » et les données de `all`, avec `queueLabel` sur chaque ligne de la grande tuile.
- Légende de file : « Classé solo » ou « Classé flex ». Client fermé (`live` faux) : `seenLabel` à la place du nom du joueur (tuiles large et grande) ; la petite tuile ne change pas.
- Le nombre de parties affiché est le vrai : « sur 12 parties », « 12 dernières en solo ».
- Images par `useSourceImage` : `champion:<championId>` et `emblem:<tier>`. Sans image : pastille aux deux premières lettres du champion sur `--at-raise` ; pas d'emblème.
- Chaque groupe de pastilles porte `role="img"` et un `aria-label` (« Les cinq dernières : 3 victoires, 2 défaites »).

- [ ] **Step 1: tests qui échouent.**
  - `parse.test.ts` : la vue sérialisée d'une fixture Rust (copiée en constante) est acceptée ; `null`, `{}`, `state: "queue"`, un `rank.lp` en chaîne sont refusés (`null`).
  - `format.test.ts` : chaque libellé ci-dessus, dont `rankLabel({ tier: "MASTER", division: null, … }) === "Maître"` et `rankLabel(null) === "Non classé"` ; `seenLabel` pour le jour même, la veille, plus ancien.
  - `Lol.test.tsx` (jsdom), pour chaque taille : état `unset` (le texte exact) ; profil solo (« Platine II », « 64 », légende « Classé solo ») ; réglage `flex` montre le rang flex ; file sans partie → « Non classé » et les parties de `all` ; `live: false` → « Vu hier à 23:10 » en large ; grande tuile : 5 lignes, la pastille aux initiales quand `send` renvoie `null`, une `<img>` quand il renvoie une URL `data:`.
  - `useSourceImage.test.tsx` : résout l'URL ; ignore la réponse d'un identifiant qui n'est plus courant ; `null` pour une réponse non `data:`.
  - Le contrat `registry.test.tsx` couvre le rendu vide.
- [ ] **Step 2:** `pnpm --filter @berth/widgets test` échoue.
- [ ] **Step 3:** implémenter : un composant par taille dans `Lol.tsx`, découpé en fichiers voisins s'il dépasse la taille des autres widgets.
- [ ] **Step 4:** tests verts ; `pnpm -r exec tsc --noEmit`, `pnpm exec eslint .`, `pnpm exec typedoc` ; puis `tools/win/berth-win cargo test --workspace` (le test des `kind` passe maintenant).
- [ ] **Step 5:** commit `feat: add the League of Legends tile`.

### Task 8: documentation, recette et PR

**Files:**
- Modify: `README.md` (le widget dans la liste ; la mention : « Berth n'est ni approuvé ni sponsorisé par Riot Games et ne reflète pas les opinions de Riot Games. League of Legends et Riot Games sont des marques de Riot Games, Inc. », dans la langue du README), `docs/widgets.md` si un exemple gagne à citer `useSourceImage`, la spec (état des lots)
- Create: `docs/recette/` : le compte rendu, au format des recettes existantes

- [ ] **Step 1:** `tools/check.sh` passe en entier.
- [ ] **Step 2:** rendus : `pnpm --filter @berth/app build`, puis `node tools/render/shot.cjs <outDir> dark 100 lol` et `light` (état vide seulement, limite connue du script).
- [ ] **Step 3: recette sur la machine du propriétaire**, build de développement (`tools/win/berth-win tauri build --debug`, `run`), une tuile de chaque taille :
  1. client fermé, sans cache : le texte « Ouvrir le client… » ;
  2. client ouvert : rang, LP et parties conformes au client, icônes et emblème présents ;
  3. réglages → « League of Legends » → « Flex » : les tuiles changent sans attendre ;
  4. client fermé : « Vu à … » en large et grande, images toujours là ;
  5. Berth redémarré, client fermé : même affichage ;
  6. `%LOCALAPPDATA%\Berth-dev\run\` : le journal ne contient pas le mot de passe du `lockfile` ; `Berth-dev\lol\profile.json` non plus ;
  7. `berth-win stop`, puis `berth.exe --restore`.
- [ ] **Step 4:** commit `docs: record the lol widget and its bench`, PR avec ce qui a été lancé, ce qui ne l'a pas été, et un rendu de chaque taille.
