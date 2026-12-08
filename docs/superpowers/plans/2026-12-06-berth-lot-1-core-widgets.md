# Berth lot 1 — socle et widgets — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** une application Berth installable qui pose sur le bureau Windows, derrière les fenêtres, les widgets Horloge, Météo, Musique et Calendrier, en trois tailles, déplaçables sur une grille par écran, avec réglages, verrou et processus de garde.

**Architecture:** un processus Rust détient l'état (`berth-core`, pur) et parle à Windows (`berth-shell`, seul endroit avec `unsafe`). L'application Tauri ouvre une fenêtre web par widget posé, publie un instantané typé à chaque changement et reçoit des intentions par des commandes minces. Les vues React ne gardent aucune vérité.

**Tech Stack:** Rust (édition 2021), Tauri 2.12, crate `windows` 0.62, `serde` 1, `reqwest` 0.13 (rustls, blocking désactivé), `tauri-plugin-autostart` 2.7, `tauri-plugin-single-instance` 2 ; React 19, TypeScript strict, Vite 6, Vitest 4, `@testing-library/react` 16, ESLint + `eslint-plugin-tsdoc` ; pnpm 10.

**Spec:** `docs/superpowers/specs/2026-12-06-berth-shell-design.md`. Consignes de code : `CLAUDE.md`. Maquettes : `docs/mockups/berth-widget-sizes.dc.html` (les douze tuiles), `docs/mockups/berth-proto.dc.html` (réglages, lignes de menu `.mi`).

## Global Constraints

- Code, identifiants et commentaires de documentation en anglais ; textes affichés en français, vouvoiement absent (infinitifs et noms : « Retirer ce widget »).
- Tout `unsafe` et tout appel Win32 dans `crates/berth-shell`. `berth-core` ne dépend ni de `windows` ni de `tauri`.
- Une commande Tauri : valider, appeler le cœur, renvoyer. Pas de logique.
- Un fichier, un rôle ; au-delà d'environ 300 lignes il se découpe.
- `#![warn(missing_docs)]` dans chaque crate ; `//!` en tête de module ; TSDoc sur tout symbole exporté. Aucun commentaire qui paraphrase le code, aucun `TODO` sans ticket.
- Jamais de `SetWindowRgn`. Jamais de fenêtre enfant du bureau : fenêtre ordinaire tenue en bas de pile.
- Grille : module 142 × 150 px, gouttière 14, tuile rayon 20, marge intérieure 14, ombre `0 10px 22px -12px rgba(0,0,0,0.7)`.
- Palette Établi sombre : fond `#221f1b`, carte `#2c2924`, relief `#35312d`, encre `#f3eee6`, encre 2 `#a09a93`, corail `#f27a63`, filet `#f3eee62b`. Clair : `#fbf7f1`, `#fffefb`, `#e9e5df`, `#251e14`, `#70685c`, `#d6543d`. Police Geist, embarquée (pas de CDN).
- Avant tout commit : `tools/check.sh` (clippy `-D warnings`, `cargo fmt --check`, `cargo test`, `tsc --noEmit`, ESLint, Vitest).
- Tout comportement Windows d'une tâche a son scénario de banc (`tools/win-test/bt`) ; prévenir le propriétaire avant de le lancer, remettre ses fenêtres en état après.
- Rien n'est copié depuis `berth-trial` ou `quai-spike` ; on y lit seulement ce qui a été appris.
- Consulter la documentation à jour (Context7) de Tauri 2 et du crate `windows` avant d'utiliser une API.
- Commits en anglais, style conventionnel, terminés par `Co-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>`. Pas de push.

## Review Focus

1. **Écran débranché, au démarrage ou en cours de route** : ses widgets apparaissent sur l'écran principal, sans chevauchement, et retournent à leur case quand l'écran revient. Test : tâche 4 (`resolve_moves_orphans_to_primary`, `resolve_restores_when_monitor_returns`) et banc tâche 7.
2. **Fichier de réglages illisible, tronqué ou d'une version future** : Berth démarre avec les valeurs par défaut, garde une copie du fichier (`settings.json.bad-<horodatage>`), n'écrase rien d'une version future. Test : tâche 3.
3. **Météo sans réseau, ville introuvable, réponse inattendue** : la tuile garde la dernière donnée avec « Hors ligne », ou affiche « Météo indisponible » ; jamais de tuile vide ni de blocage. Test : tâche 10.
4. **Aucun lecteur en cours, lecteur sans pochette, titre très long** : « Aucune lecture en cours », carré de relief à la place de la pochette, titre coupé par des points de suspension. Test : tâche 11.
5. **Plus de place sur la grille** (petit écran, échelle 150 %, grille pleine, agrandissement d'une tuile coincée) : l'action est refusée sans rien déplacer et l'interface le dit (« Pas de place sur cet écran »). Test : tâches 2 et 12.

---

## Structure des fichiers

```
Cargo.toml                         espace de travail (members : crates/*, apps/berth/src-tauri)
package.json, pnpm-workspace.yaml  espace pnpm (apps/berth, packages/widgets)
tools/check.sh                     toutes les vérifications avant commit
tools/win/berth-win                copie l'arbre vers C:\Users\Desan\Workspace\berth et y lance cargo / pnpm / tauri
crates/berth-core/src/
  lib.rs
  layout/{mod.rs, grid.rs, place.rs, resolve.rs}   grille, placement, écrans manquants
  settings/{mod.rs, schema.rs, store.rs}           schéma v1, lecture, écriture, migration
  weather/{mod.rs, wmo.rs, parse.rs}               modèle météo, codes WMO, lecture des réponses Open-Meteo
  media.rs                                          modèle « lecture en cours »
  snapshot.rs                                       instantané publié aux vues
  core.rs                                           état + intentions
crates/berth-shell/src/
  lib.rs
  monitors.rs        écrans, zone de travail, échelle, identifiant stable
  events.rs          fenêtre d'écoute : changement d'écrans, premier plan
  desktop_layer.rs   tenir en bas de pile, passer devant quand le bureau est au premier plan
  drag.rs            suivre le curseur pendant un glisser
  media.rs           lecteur en cours de Windows (GSMTC)
  guard.rs           processus de garde
  paths.rs           dossiers %APPDATA%\Berth et %LOCALAPPDATA%\Berth
apps/berth/src-tauri/src/
  main.rs            point d'entrée, mode `--guard`
  app.rs             assemblage : cœur, coquille, fenêtres
  windows.rs         création et placement des fenêtres de widgets, menu, réglages
  commands.rs        commandes Tauri
  weather_http.rs    client Open-Meteo
  publish.rs         diffusion de l'instantané
apps/berth/src/
  main.tsx, App.tsx              choix de la vue selon `?view=`
  lib/{ipc.ts, snapshot.ts, useSnapshot.ts}
  styles/{tokens.css, berth.css, fonts/}
  views/widget/WidgetWindow.tsx
  views/menu/ContextMenu.tsx
  views/settings/{SettingsWindow.tsx, Sidebar.tsx, pages/{Appearance,Widgets,General,About}.tsx, controls/{Switch,Range,Group}.tsx}
packages/widgets/src/
  types.ts, registry.ts, Tile.tsx
  clock/, weather/, music/, calendar/    chacun : manifest.ts, <Nom>.tsx, *.test.tsx
docs/adr/                         décisions d'architecture
```

`packages/layout` cité dans `CLAUDE.md` n'est pas créé : la logique de placement vit dans `berth-core::layout` (règle 1, l'état est en Rust). La tâche 1 met `CLAUDE.md` à jour.

Rust ne s'exécute pas dans WSL (pas de toolchain) : toute commande `cargo` passe par `tools/win/berth-win`. Vitest, `tsc` et ESLint tournent dans WSL.

---

### Task 1: Ossature du dépôt et outils

**Files:**
- Create: `Cargo.toml`, `rust-toolchain.toml`, `.gitignore`, `package.json`, `pnpm-workspace.yaml`, `tsconfig.base.json`, `eslint.config.js`, `tools/check.sh`, `tools/win/berth-win`, `crates/berth-core/{Cargo.toml,src/lib.rs,README.md}`, `crates/berth-shell/{Cargo.toml,src/lib.rs,README.md}`, `apps/berth/{package.json,index.html,vite.config.ts,tsconfig.json,src/main.tsx,src/App.tsx}`, `apps/berth/src-tauri/{Cargo.toml,build.rs,tauri.conf.json,src/main.rs,icons/icon.ico}`, `packages/widgets/{package.json,tsconfig.json,src/registry.ts,README.md}`, `docs/adr/0001-state-in-rust-one-window-per-widget.md`
- Modify: `CLAUDE.md` (sections Architecture et Widgets)

**Interfaces:**
- Produces: `tools/win/berth-win sync | cargo <args…> | pnpm <args…> | tauri <args…> | run [args…] | stop` ; `tools/check.sh` (code de sortie 0 si tout passe).

- [ ] **Step 1: Écrire `tools/win/berth-win`**

Script bash. `sync` : `rsync -a --delete --exclude target --exclude node_modules --exclude .git --exclude dist ./ /mnt/c/Users/Desan/Workspace/berth/`. Les autres sous-commandes font `sync` puis lancent, depuis `/mnt/c/Users/Desan`, `/mnt/c/Windows/System32/WindowsPowerShell/v1.0/powershell.exe -NoProfile -Command` avec `Set-Location C:\Users\Desan\Workspace\berth` et `$env:CARGO_TARGET_DIR="C:\Users\Desan\AppData\Local\Temp\berth-target"`. `run` démarre `berth.exe` détaché (`Start-Process`) ; `stop` fait `taskkill /IM berth.exe /F`. La sortie est rendue sans `\r`, le code de sortie est propagé.

- [ ] **Step 2: Poser l'espace Cargo et pnpm**

`berth-core` : dépendances `serde` (derive), `serde_json`, `thiserror`. `berth-shell` : `windows` 0.62 sous `[target.'cfg(windows)'.dependencies]`, lib vide hors Windows. Application : `productName` « Berth », `identifier` `dev.berth.app`, version `0.1.0`, aucune fenêtre déclarée dans `tauri.conf.json` (elles sont créées par le code), bundle `nsis` en `currentUser`. Icône : générer `icon.ico` (16/20/24/32/48/256) depuis le logo de la spec (grille 16, marge 2, barre 12 × 5, deux tuiles 5 × 5, intervalle 2, rayon 1,5 ; redessins 20 px et 24 px de la spec ; corail `#f27a63` sur fond transparent).

- [ ] **Step 3: Écrire `tools/check.sh`**

Dans l'ordre : `tools/win/berth-win cargo fmt --all -- --check`, `… cargo clippy --workspace --all-targets -- -D warnings`, `… cargo test --workspace`, `pnpm -r exec tsc --noEmit`, `pnpm exec eslint .`, `pnpm -r test`. S'arrête au premier échec.

- [ ] **Step 4: Un test de fumée de chaque côté**

`crates/berth-core/src/lib.rs` : `pub const SETTINGS_VERSION: u32 = 1;` et un test `settings_version_is_one`. `packages/widgets/src/registry.ts` : `export const registry: readonly WidgetManifest[] = [];` avec un test `registry starts empty` (le type vient à la tâche 8 ; ici `readonly unknown[]`).

- [ ] **Step 5: Mettre `CLAUDE.md` à jour**

Architecture : retirer `packages/layout`, écrire que le placement vit dans `berth-core::layout`. Widgets : remplacer « mode édition » et « verrou par widget » par les décisions de la spec (instances multiples, trois tailles, glisser direct, verrou général, clic droit). Ajouter la ligne « Rust ne tourne que côté Windows : `tools/win/berth-win` ».

- [ ] **Step 6: Vérifier**

Run: `tools/check.sh`
Expected: tout passe, sortie 0.
Run: `tools/win/berth-win tauri build --debug` puis `tools/win/berth-win run` puis `tools/win-test/bt wins berth`
Expected: un processus `berth` vivant (aucune fenêtre visible à ce stade). Puis `tools/win/berth-win stop`.

- [ ] **Step 7: Commit** — `chore: scaffold workspace, Windows runner and checks`

---

### Task 2: Grille et placement (`berth-core::layout`)

**Files:**
- Create: `crates/berth-core/src/layout/{mod.rs,grid.rs,place.rs}`
- Test: tests unitaires dans chaque fichier (`#[cfg(test)]`)

**Interfaces:**
- Produces:
```rust
pub struct MonitorId(pub String);
pub struct InstanceId(pub u32);
pub enum WidgetKind { Clock, Weather, Music, Calendar }      // serde: "clock" | "weather" | "music" | "calendar"
pub enum Size { Small, Wide, Large }                          // serde: "small" | "wide" | "large"
impl Size { pub fn cells(self) -> (u16, u16) }                // (1,1) (2,1) (2,2)
pub struct Cell { pub col: u16, pub row: u16 }
pub struct Instance { pub id: InstanceId, pub kind: WidgetKind, pub size: Size, pub monitor: MonitorId, pub cell: Cell }
pub struct Rect { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }   // pixels physiques
pub struct Grid { pub origin: (i32, i32), pub pitch: (i32, i32), pub cols: u16, pub rows: u16, pub scale: f64 }
impl Grid {
    pub fn for_work_area(work: Rect, dpi_scale: f64, widget_pct: u16) -> Grid;
    pub fn tile_rect(&self, cell: Cell, size: Size) -> Rect;      // rectangle de la tuile
    pub fn window_rect(&self, cell: Cell, size: Size) -> Rect;    // tuile + marges d'ombre
    pub fn cell_at(&self, point: (i32, i32), size: Size) -> Cell; // case la plus proche du coin haut-gauche donné, bornée à la grille
}
pub const SHADOW_MARGIN: (i32, i32, i32, i32) = (10, 6, 10, 22);  // gauche, haut, droite, bas, px logiques
pub fn fits(grid: &Grid, cell: Cell, size: Size) -> bool;
pub fn is_free(instances: &[Instance], monitor: &MonitorId, cell: Cell, size: Size, ignore: Option<InstanceId>) -> bool;
pub fn nearest_free(instances: &[Instance], monitor: &MonitorId, grid: &Grid, wanted: Cell, size: Size, ignore: Option<InstanceId>) -> Option<Cell>;
pub fn first_free(instances: &[Instance], monitor: &MonitorId, grid: &Grid, size: Size) -> Option<Cell>;
```

Géométrie : `scale = dpi_scale * widget_pct / 100`. `pitch = (round(156·scale), round(164·scale))`. `origin = (work.x + round(24·scale), work.y + round(12·scale))`. `cols = floor((work.w − 2·round(24·scale) + round(14·scale)) / pitch.0)`, `rows` de même avec 12 et `pitch.1`. `tile_rect` : largeur `round((142·c + 14·(c−1))·scale)`, hauteur `round((150·r + 14·(r−1))·scale)`. `nearest_free` : parmi les cases où la taille tient et ne chevauche rien, la plus proche de `wanted` en distance de Manhattan ; à égalité, la plus haute puis la plus à gauche. `first_free` : parcours ligne par ligne.

- [ ] **Step 1: Tests de la grille**

```rust
#[test] fn grid_matches_measured_trial_at_125_percent() {
    let g = Grid::for_work_area(Rect { x: 0, y: 40, w: 3840, h: 2025 }, 1.25, 100);
    assert_eq!(g.pitch, (195, 205));
    assert_eq!(g.origin, (30, 55));
    assert_eq!(g.tile_rect(Cell { col: 0, row: 0 }, Size::Wide).w, 373);
    assert_eq!(g.tile_rect(Cell { col: 1, row: 0 }, Size::Small).x, 225);
}
#[test] fn window_rect_adds_shadow_margins() { /* tuile (30,55) 178×188 → fenêtre x=17 (30−13), y=47 (55−8), w=178+13+13, h=188+8+28 */ }
#[test] fn cell_at_clamps_to_grid() { /* point très négatif → (0,0) ; point au-delà → dernière case où la taille tient */ }
#[test] fn widget_percent_scales_pitch() { /* 150 % à dpi 1.0 → pitch (234, 246) */ }
```

- [ ] **Step 2: Lancer, voir échouer** — `tools/win/berth-win cargo test -p berth-core layout::grid` → FAIL (types absents).
- [ ] **Step 3: Implémenter `grid.rs`.**
- [ ] **Step 4: Relancer** → PASS.

- [ ] **Step 5: Tests du placement**

```rust
#[test] fn nearest_free_returns_wanted_when_free();
#[test] fn nearest_free_skips_cells_covered_by_a_wide_tile();   // musique large en (0,2) ; petite voulue en (1,2) → (2,2)
#[test] fn nearest_free_ignores_the_moving_instance();
#[test] fn nearest_free_ties_break_top_then_left();
#[test] fn large_tile_needs_two_rows_and_two_columns();         // refusée sur la dernière ligne et la dernière colonne
#[test] fn nearest_free_is_none_when_grid_is_full();            // Review Focus 5
#[test] fn first_free_scans_rows_then_columns();
#[test] fn instances_on_other_monitors_do_not_block();
```

- [ ] **Step 6: Voir échouer, implémenter `place.rs`, relancer** → PASS.
- [ ] **Step 7: Commit** — `feat(core): widget grid geometry and placement`

---

### Task 3: Réglages (`berth-core::settings`)

**Files:**
- Create: `crates/berth-core/src/settings/{mod.rs,schema.rs,store.rs}`

**Interfaces:**
- Consumes: `Instance`, `WidgetKind`, `Size`, `Cell`, `MonitorId` (tâche 2).
- Produces:
```rust
pub enum Surface { Opaque, Translucent, Liquid }               // serde: "opaque" | "translucent" | "liquid"
pub struct Place { pub name: String, pub region: String, pub latitude: f64, pub longitude: f64 }
pub struct Settings {
    pub version: u32,                 // 1
    pub surface: Surface,             // Opaque
    pub widget_pct: u16,              // 100, borné 75..=150
    pub locked: bool,                 // false
    pub autostart: bool,              // true
    pub place: Option<Place>,         // None
    pub instances: Vec<Instance>,
    pub next_id: u32,
}
impl Settings { pub fn first_run(primary: &MonitorId) -> Settings }
pub enum LoadOutcome { Loaded(Settings), FirstRun, Recovered { backup: PathBuf }, Newer { found: u32 } }
pub fn load(path: &Path) -> Result<LoadOutcome, SettingsError>;
pub fn save(path: &Path, settings: &Settings) -> Result<(), SettingsError>;   // écrit dans un fichier temporaire puis renomme
```

Disposition du premier lancement, sur l'écran principal : horloge petite (0,0), calendrier petit (1,0), météo large (0,1), musique large (0,2), calendrier large (0,3). JSON en `camelCase`. Champ absent → valeur par défaut. `widget_pct` hors bornes → ramené dans 75..=150.

- [ ] **Step 1: Tests**

```rust
#[test] fn first_run_has_five_tiles_on_primary();
#[test] fn save_then_load_round_trips();
#[test] fn missing_file_is_first_run();
#[test] fn missing_fields_take_defaults();          // {"version":1} → Loaded, surface Opaque, widget_pct 100
#[test] fn widget_pct_is_clamped();                 // 20 → 75, 400 → 150
#[test] fn garbage_is_backed_up_and_recovered();    // "{{{" → Recovered, fichier settings.json.bad-* créé, original intact sous ce nom
#[test] fn truncated_file_is_recovered();           // Review Focus 2
#[test] fn newer_version_is_reported_not_rewritten(); // {"version":99} → Newer{found:99} ; le fichier n'est pas modifié
#[test] fn save_is_atomic();                        // aucun fichier .tmp ne reste
```

- [ ] **Step 2: Voir échouer, implémenter, relancer** → PASS. `migrate(value: serde_json::Value, from: u32) -> Result<Settings, SettingsError>` existe dès maintenant avec le seul cas `1`.
- [ ] **Step 3: Commit** — `feat(core): versioned settings store`

---

### Task 4: État, intentions et instantané (`berth-core::core`)

**Files:**
- Create: `crates/berth-core/src/{core.rs,snapshot.rs,media.rs,layout/resolve.rs}`, `crates/berth-core/tests/snapshot_fixture.rs`, `crates/berth-core/tests/fixtures/snapshot.json`

**Interfaces:**
- Consumes: tâches 2 et 3.
- Produces:
```rust
pub struct MonitorInfo { pub id: MonitorId, pub work: Rect, pub dpi_scale: f64, pub primary: bool }
pub struct Placed { pub instance: Instance, pub shown_on: MonitorId, pub cell: Cell, pub window: Rect, pub scale: f64 }
pub fn resolve(instances: &[Instance], monitors: &[MonitorInfo], widget_pct: u16) -> Vec<Placed>;

pub struct MediaState { pub title: String, pub artist: String, pub playing: bool, pub position_ms: u64, pub duration_ms: u64, pub art_data_url: Option<String> }
pub struct Snapshot { pub settings: SettingsView, pub tiles: Vec<TileView>, pub weather: WeatherView, pub media: Option<MediaState>, pub app_version: String }
pub struct SettingsView { pub surface: Surface, pub widget_pct: u16, pub locked: bool, pub autostart: bool, pub place: Option<Place> }
pub struct TileView { pub id: InstanceId, pub kind: WidgetKind, pub size: Size, pub can_grow: Vec<Size> }   // tailles possibles à cet endroit

pub enum Refusal { NoRoom, Locked, UnknownInstance }
pub struct Core { /* privé */ }
impl Core {
    pub fn new(settings: Settings, monitors: Vec<MonitorInfo>, app_version: &str) -> Core;
    pub fn snapshot(&self) -> Snapshot;
    pub fn placed(&self) -> Vec<Placed>;
    pub fn settings(&self) -> &Settings;
    pub fn set_monitors(&mut self, monitors: Vec<MonitorInfo>);
    pub fn add(&mut self, kind: WidgetKind, size: Size, near: Option<(MonitorId, Cell)>) -> Result<InstanceId, Refusal>;
    pub fn remove(&mut self, id: InstanceId) -> Result<(), Refusal>;
    pub fn resize(&mut self, id: InstanceId, size: Size) -> Result<(), Refusal>;
    pub fn drop_at(&mut self, id: InstanceId, monitor: &MonitorId, top_left: (i32, i32)) -> Result<Cell, Refusal>;
    pub fn set_locked(&mut self, locked: bool);
    pub fn set_surface(&mut self, surface: Surface);
    pub fn set_widget_pct(&mut self, pct: u16);
    pub fn set_autostart(&mut self, on: bool);
    pub fn set_place(&mut self, place: Option<Place>);
    pub fn set_weather(&mut self, weather: WeatherView);      // type défini tâche 10 ; ici `WeatherView::Unset` seulement
    pub fn set_media(&mut self, media: Option<MediaState>);
}
```

Règles : `locked` refuse `remove`, `resize`, `drop_at` avec `Refusal::Locked` (`add` reste permis). `resize` garde la case si la nouvelle taille y tient, sinon prend `nearest_free`, sinon `NoRoom` sans rien changer. `add` sans `near` : `first_free` sur l'écran principal. `resolve` : un widget dont l'écran est absent est montré sur l'écran principal à la `nearest_free` de sa case, calculée après les widgets propres à cet écran ; sa case enregistrée ne change pas. `set_widget_pct` : les cases ne changent pas ; une tuile qui ne tient plus est montrée à la `nearest_free`, ou omise de `placed()` s'il n'y a plus de place (elle reste dans les réglages).

- [ ] **Step 1: Tests de `resolve`**

```rust
#[test] fn resolve_gives_window_rects_per_monitor_scale();   // même case, écran 1.25 et écran 1.5 → tailles différentes
#[test] fn resolve_moves_orphans_to_primary();               // Review Focus 1 : aucun chevauchement avec les tuiles de l'écran principal
#[test] fn resolve_restores_when_monitor_returns();          // la case d'origine est inchangée dans Settings
#[test] fn resolve_omits_tiles_that_no_longer_fit();
```

- [ ] **Step 2: Tests des intentions**

```rust
#[test] fn add_places_at_first_free_cell_on_primary();
#[test] fn add_same_kind_twice_gives_two_ids();
#[test] fn add_is_refused_when_grid_full();
#[test] fn drop_at_snaps_and_avoids_occupied_cells();
#[test] fn drop_at_can_change_monitor();
#[test] fn resize_keeps_cell_when_it_fits();
#[test] fn resize_moves_to_nearest_free_cell_otherwise();
#[test] fn resize_without_room_is_refused_and_changes_nothing();
#[test] fn locked_refuses_move_resize_remove_but_not_add();
#[test] fn can_grow_lists_only_sizes_with_room();
```

- [ ] **Step 3: Voir échouer, implémenter, relancer** → PASS.

- [ ] **Step 4: Fixture de l'instantané**

`tests/snapshot_fixture.rs` construit un `Core` de premier lancement (un écran 3840 × 2025 à 1.25, version « 0.1.0 »), sérialise `snapshot()` en JSON indenté et le compare à `tests/fixtures/snapshot.json`. Avec la variable `BERTH_BLESS=1`, il réécrit le fichier. Cette fixture est relue par les tests TypeScript (tâche 8) : c'est le contrat entre Rust et les vues.

- [ ] **Step 5: Commit** — `feat(core): state, intents and published snapshot`

---

### Task 5: Écrans et événements Windows (`berth-shell`)

**Files:**
- Create: `crates/berth-shell/src/{monitors.rs,events.rs,paths.rs}`, `crates/berth-shell/examples/probe.rs`

**Interfaces:**
- Produces:
```rust
pub struct Monitor { pub id: String, pub device: String, pub bounds: (i32, i32, i32, i32), pub work: (i32, i32, i32, i32), pub dpi_scale: f64, pub primary: bool }
pub fn monitors() -> Vec<Monitor>;
pub enum ShellEvent { DisplaysChanged, ForegroundChanged { desktop: bool, own: bool, fullscreen_on: Option<String> }, ExplorerRestarted }
pub struct EventListener;                                   // arrêt à la destruction
impl EventListener { pub fn spawn(on_event: impl Fn(ShellEvent) + Send + 'static) -> std::io::Result<EventListener> }
pub fn settings_dir() -> PathBuf;                           // %APPDATA%\Berth
pub fn run_dir() -> PathBuf;                                // %LOCALAPPDATA%\Berth\run
```

`Monitor::id` : chemin d'interface du moniteur (`EnumDisplayDevicesW` avec `EDD_GET_DEVICE_INTERFACE_NAME`), repli sur le nom de périphérique (`\\.\DISPLAY2`). Le processus se déclare « per monitor v2 » au démarrage. `EventListener` : un fil avec une fenêtre de message cachée ; `WM_DISPLAYCHANGE` et `WM_SETTINGCHANGE` (zone de travail) → `DisplaysChanged`, regroupés sur 300 ms ; `SetWinEventHook(EVENT_SYSTEM_FOREGROUND)` → `ForegroundChanged` ; message enregistré `TaskbarCreated` → `ExplorerRestarted`. `desktop` vrai si la classe de la fenêtre au premier plan est `Progman` ou `WorkerW` ; `own` vrai si elle appartient à notre processus (fait établi par l'essai : sans ce filtre l'état oscille).

- [ ] **Step 1: Écrire `examples/probe.rs`** : affiche `monitors()` puis chaque `ShellEvent` pendant 20 s.
- [ ] **Step 2: Implémenter `monitors.rs`, `events.rs`, `paths.rs`** avec la section `# Safety` sur chaque bloc `unsafe` et la source Microsoft de chaque contrainte.
- [ ] **Step 3: Banc**

Run: `tools/win/berth-win cargo run -p berth-shell --example probe` et, pendant ce temps, `tools/win-test/bt key 5B 44` deux fois.
Expected: deux écrans listés (3840 × 2160 à 1.25 principal, 2160 × 3840 à 1.5), zone de travail du principal plus petite que ses bornes ; une ligne `ForegroundChanged { desktop: true, own: false, .. }` puis une avec `desktop: false`.

- [ ] **Step 4: `README.md` du crate, `cargo doc -p berth-shell` sans avertissement. Commit** — `feat(shell): monitors and system event listener`

---

### Task 6: Couche bureau et glisser (`berth-shell`)

**Files:**
- Create: `crates/berth-shell/src/{desktop_layer.rs,drag.rs}`

**Interfaces:**
- Produces:
```rust
pub struct WindowHandle(pub isize);
pub fn make_desktop_tile(window: WindowHandle);                        // outil, sans activation, hors Alt+Tab, hors barre des tâches
pub fn place(window: WindowHandle, rect: (i32, i32, i32, i32));        // sans activer, sans changer l'ordre
pub fn set_layer(windows: &[WindowHandle], above_everything: bool);    // vrai : au-dessus ; faux : pas au-dessus et tout en bas
pub fn follow_cursor(window: WindowHandle, on_drop: impl FnOnce((i32, i32)) + Send + 'static);
pub fn cursor_position() -> (i32, i32);
pub fn monitor_at(point: (i32, i32)) -> Option<String>;                // identifiant de l'écran sous le point
```

`follow_cursor` : un fil qui, tant que le bouton gauche est enfoncé (`GetAsyncKeyState(VK_LBUTTON)`), déplace la fenêtre de l'écart du curseur toutes les 8 ms, puis appelle `on_drop` avec le coin haut-gauche final. Pendant le glisser la fenêtre passe au-dessus des autres tuiles.

- [ ] **Step 1: Implémenter les deux modules.**
- [ ] **Step 2: Étendre `examples/probe.rs`** : option `--tile` qui crée une fenêtre Win32 pleine de 200 × 200, en fait une tuile de bureau, applique `set_layer` selon `ForegroundChanged` et lance `follow_cursor` au clic gauche.
- [ ] **Step 3: Banc**

Run: `probe --tile`, puis `bt wins probe`, `bt key 5B 44`, `bt wins probe`, `bt drag <centre> <ailleurs>`, `bt wins probe`, `bt key 5B 44`.
Expected: `top=False` avant, `top=True` et `vis=True` après Win+D, rectangle déplacé après le glisser, `top=False` au retour des fenêtres ; la fenêtre n'apparaît ni dans Alt+Tab ni dans la barre des tâches.

- [ ] **Step 4: Commit** — `feat(shell): desktop layer and cursor-following drag`

---

### Task 7: Assemblage de l'application

**Files:**
- Create: `apps/berth/src-tauri/src/{app.rs,windows.rs,commands.rs,publish.rs}`
- Modify: `apps/berth/src-tauri/src/main.rs`, `apps/berth/src-tauri/Cargo.toml`, `apps/berth/src-tauri/capabilities/default.json`, `apps/berth/src/App.tsx`

**Interfaces:**
- Consumes: `Core` (tâche 4), `berth_shell::*` (tâches 5, 6).
- Produces — commandes Tauri (arguments en `camelCase`) et événement :
```
get_snapshot() -> Snapshot
widget_grab(id: u32)
widget_add(kind, size, near?: u32) -> Result<u32, "noRoom">
widget_remove(id) -> Result<(), "locked" | "unknownInstance">
widget_resize(id, size) -> Result<(), "noRoom" | "locked" | "unknownInstance">
set_locked(locked: bool) · set_surface(surface) · set_widget_pct(pct: u16) · set_autostart(on: bool)
open_settings(page?: "appearance" | "widgets" | "general" | "about") · quit()
événement "berth://snapshot" (charge : Snapshot), émis à toutes les fenêtres après chaque changement
```
- Fenêtres : une par tuile, étiquette `tile-<id>`, URL `index.html?view=widget&id=<id>`, transparente, sans décor, sans ombre système, non redimensionnable, hors barre des tâches.

Comportement : `app.rs` charge les réglages (`LoadOutcome::Newer` → message natif « Ces réglages viennent d'une version plus récente de Berth. » puis sortie), lit les écrans, crée `Core`, puis `windows::sync(&core)` crée, déplace ou ferme les fenêtres pour qu'elles correspondent à `core.placed()`. Chaque intention : verrou sur `Core`, appel, `settings::save`, `windows::sync`, `publish`. `ShellEvent::DisplaysChanged` → `set_monitors` + sync. `ForegroundChanged` → `set_layer` (ignoré si `own`). `ExplorerRestarted` → `sync` complet et `set_layer(false)`. `widget_grab` : refusé si `locked`, sinon `follow_cursor` puis `core.drop_at(id, monitor_at(point), point + marge d'ombre)` ; si `Refusal`, la fenêtre revient à sa place. Instance unique : un second lancement appelle `open_settings` dans le premier. Aucune tuile posée au démarrage → `open_settings("widgets")`.

Dans cette tâche la vue de tuile est un simple carré de carte `#2c2924` rayon 20 affichant `kind` et `size` (remplacé à la tâche 8), avec `mousedown` bouton gauche → `widget_grab`.

- [ ] **Step 1: Écrire `windows.rs` (`sync`), `publish.rs`, `commands.rs`, `app.rs`.**
- [ ] **Step 2: Banc — affichage et Win+D**

Run: `tools/win/berth-win tauri build --debug && tools/win/berth-win run`, puis `bt wins berth`, `bt key 5B 44`, `bt wins berth`, `bt shot t7a 0 0 3840 2160 1600`, `bt key 5B 44`.
Expected: cinq fenêtres `tile-*` aux rectangles de la fixture (première à `[17,47 204x224]` si la zone de travail commence en y = 40 ; sinon décalée d'autant), `top=True` après Win+D et visibles sur la capture, `top=False` après.

- [ ] **Step 3: Banc — glisser, collision, autre écran, persistance**

Glisser la tuile (1,0) vers une zone libre, puis sur la tuile musique, puis vers l'écran portrait ; relever `bt wins berth` à chaque fois. `berth-win stop`, `berth-win run`.
Expected: alignement sur la grille ; sur une case prise, case libre la plus proche ; sur l'écran portrait, taille à 1.5 ; après relance, mêmes positions (lues dans `%APPDATA%\Berth\settings.json`).

- [ ] **Step 4: Banc — écran absent (Review Focus 1)**

Éditer `settings.json` à l'arrêt pour attribuer une tuile à l'écran `"missing"`, relancer.
Expected: la tuile est sur l'écran principal sans chevauchement ; le fichier garde `"missing"`.

- [ ] **Step 5: ADR `docs/adr/0002-desktop-layer-bottom-window.md` (faits de l'essai). Commit** — `feat(app): tile windows driven by the core snapshot`

---

### Task 8: Fondations des vues et widget Horloge

**Files:**
- Create: `apps/berth/src/lib/{ipc.ts,snapshot.ts,useSnapshot.ts}`, `apps/berth/src/styles/{tokens.css,berth.css,fonts/Geist-*.woff2}`, `apps/berth/src/views/widget/WidgetWindow.tsx`, `packages/widgets/src/{types.ts,Tile.tsx}`, `packages/widgets/src/clock/{manifest.ts,Clock.tsx,hands.ts,Clock.test.tsx,hands.test.ts}`
- Modify: `packages/widgets/src/registry.ts`, `apps/berth/src/App.tsx`
- Test: `apps/berth/src/lib/snapshot.test.ts`, `packages/widgets/src/registry.test.ts`

**Interfaces:**
- Consumes: fixture `crates/berth-core/tests/fixtures/snapshot.json`, commandes de la tâche 7.
- Produces:
```ts
// lib/snapshot.ts — miroir exact des types Rust sérialisés
export type WidgetKind = 'clock' | 'weather' | 'music' | 'calendar';
export type WidgetSize = 'small' | 'wide' | 'large';
export interface Snapshot { settings: SettingsView; tiles: TileView[]; weather: WeatherView; media: MediaState | null; appVersion: string }
export function isSnapshot(value: unknown): value is Snapshot;
// lib/ipc.ts
export const intents: { grab(id: number): Promise<void>; add(kind: WidgetKind, size: WidgetSize, near?: number): Promise<number>; /* … une fonction par commande */ };
// lib/useSnapshot.ts
export function useSnapshot(): Snapshot | null;
// packages/widgets/src/types.ts
export interface WidgetProps<D> { size: WidgetSize; data: D; now: Date }
export interface WidgetManifest<D = unknown> { kind: WidgetKind; name: string; description: string; sizes: readonly WidgetSize[]; select(snapshot: Snapshot): D; Component: React.ComponentType<WidgetProps<D>> }
// packages/widgets/src/Tile.tsx
export function Tile(props: { size: WidgetSize; padding?: string; children: React.ReactNode }): JSX.Element;
```

`tokens.css` : copié de `kl-ledge/design-system` (`tokens/tokens.css`, habillage Atelier, palette Établi) ; `berth.css` : la couche propre à Berth (module 142 × 150, gouttière 14, rayon de tuile 20, surfaces). `WidgetWindow` : lit `id` dans l'URL, trouve la tuile dans l'instantané, applique `zoom` = échelle des widgets, place `Tile` à (10, 6) (marges d'ombre), rend le composant du registre avec `now` rafraîchi à chaque minute pile (chaque seconde n'est pas nécessaire : pas de trotteuse). Le thème suit `prefers-color-scheme`.

Horloge, d'après `berth-widget-sizes.dc.html` : petite = cadran 110 px ; large = cadran 110 px + jour en corail (12 px, 600), heure `14:32` (44 px, 600, chiffres tabulaires), « 6 décembre » (12 px, encre 2) ; grande = cadran 196 px, heure 32 px, « dimanche 6 décembre ». Cadran : cercle rayon 46 trait 2 filet, quatre repères, aiguille des heures trait 4 longueur 24, minutes trait 2,5 longueur 34, pivot corail rayon 3,5. `aria-label` du cadran : « 14 h 32 ».

- [ ] **Step 1: Test du contrat**

```ts
test('the Rust fixture is a valid Snapshot', () => { expect(isSnapshot(fixture)).toBe(true); expect(fixture.tiles).toHaveLength(5); });
test('isSnapshot rejects a tile with an unknown size', () => { /* size: 'huge' → false */ });
```

- [ ] **Step 2: Tests de l'horloge**

```ts
test('hands at 14:32', () => { expect(handAngles(new Date(2026, 11, 6, 14, 32))).toEqual({ hour: 76, minute: 192 }); });
test('small shows only the dial', …);            // pas de texte "14:32"
test('wide shows time, weekday and date', …);    // "14:32", "Dimanche", "6 décembre"
test('large shows the full date', …);            // "dimanche 6 décembre"
test('dial is labelled for screen readers', …);  // getByRole('img', { name: '14 h 32' })
```

- [ ] **Step 3: Voir échouer, implémenter, relancer** → `pnpm -r test` PASS.
- [ ] **Step 4: Rendu réel** : capturer chaque taille à l'échelle 2 avec Playwright (`tools/render/shot.cjs`, à créer : ouvre `apps/berth/dist/index.html?view=widget&id=…` avec un instantané injecté) et comparer à l'œil avec la planche. Corriger tout écart.
- [ ] **Step 5: Banc** : relancer l'application ; `bt shot t8 0 0 900 1000` montre l'horloge réelle dans sa tuile, ombre non coupée.
- [ ] **Step 6: Commit** — `feat(widgets): view foundations, registry and clock`

---

### Task 9: Widget Calendrier

**Files:**
- Create: `packages/widgets/src/calendar/{manifest.ts,Calendar.tsx,month.ts,month.test.ts,Calendar.test.tsx}`
- Modify: `packages/widgets/src/registry.ts`

**Interfaces:**
- Produces: `monthGrid(date: Date): { cells: (number | null)[]; today: number }` (semaines du lundi au dimanche, cases vides avant le 1er) ; `isoWeek(date: Date): number`.

Tailles : petite = jour en capitales corail (12 px, 600, interlettrage 0,06 em), chiffre du jour 72 px, mois en encre 2 ; large = « Décembre » et « semaine 49 » à gauche (84 px), grille à droite, cases 17 px, texte 11 px ; grande = en-tête « Décembre » 18 px et « semaine 49 », grille à cases 36 px, texte 13 px. Jour courant : pastille corail, texte `#250e0a`, 600. Initiales `L M M J V S D` en encre 2.

- [ ] **Step 1: Tests**

```ts
test('December 2026 starts on a Tuesday', () => { const g = monthGrid(new Date(2026, 11, 6)); expect(g.cells.slice(0, 3)).toEqual([null, 1, 2]); expect(g.today).toBe(6); });
test('a month starting on Monday has no leading blanks', …);   // juin 2026
test('a month starting on Sunday has six leading blanks', …);  // novembre 2026
test('February of a leap year has 29 days', …);                // 2028
test('ISO week of 6 December 2026 is 49', …);
test('ISO week of 1 January 2027 is 53', …);
test('today carries aria-current="date"', …);
```

- [ ] **Step 2: Voir échouer, implémenter, relancer, rendu réel des trois tailles comme à la tâche 8.**
- [ ] **Step 3: Commit** — `feat(widgets): calendar`

---

### Task 10: Météo

**Files:**
- Create: `crates/berth-core/src/weather/{mod.rs,wmo.rs,parse.rs}`, `crates/berth-core/tests/fixtures/{openmeteo-forecast.json,openmeteo-search.json}`, `apps/berth/src-tauri/src/weather_http.rs`, `packages/widgets/src/weather/{manifest.ts,Weather.tsx,icons.tsx,Weather.test.tsx}`
- Modify: `crates/berth-core/src/{core.rs,snapshot.rs}`, `apps/berth/src-tauri/src/{app.rs,commands.rs}`, `packages/widgets/src/registry.ts`

**Interfaces:**
- Produces:
```rust
pub enum Sky { Clear, PartlyCloudy, Cloudy, Fog, Drizzle, Rain, Snow, Showers, Thunder }
pub fn sky_from_wmo(code: u16) -> Sky;
pub fn sky_label(sky: Sky) -> &'static str;        // « Ciel dégagé », « Éclaircies », « Couvert », « Brouillard », « Bruine », « Pluie », « Neige », « Averses », « Orage »
pub struct Day { pub weekday: u8, pub min: i16, pub max: i16, pub sky: Sky }       // 0 = lundi
pub struct Forecast { pub temperature: i16, pub sky: Sky, pub today_min: i16, pub today_max: i16, pub days: Vec<Day>, pub fetched_at_ms: u64 }
pub enum WeatherView { Unset, Loading { place: String }, Ready { place: String, forecast: Forecast, stale: bool }, Unavailable { place: String } }
pub fn parse_forecast(json: &str, now_ms: u64) -> Result<Forecast, WeatherError>;
pub fn parse_places(json: &str) -> Result<Vec<Place>, WeatherError>;
pub fn forecast_url(place: &Place) -> String;
pub fn search_url(query: &str) -> String;
```
- Commandes : `weather_search(query: String) -> Result<Vec<Place>, "offline">`, `weather_set_place(place: Place | null)`.

URL (Open-Meteo, sans clé ; vérifier les noms de paramètres dans leur documentation avant d'écrire) :
`https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}&current=temperature_2m,weather_code&daily=weather_code,temperature_2m_max,temperature_2m_min&timezone=auto&forecast_days=6` et `https://geocoding-api.open-meteo.com/v1/search?name={q}&count=5&language=fr&format=json`. Les fixtures sont de vraies réponses enregistrées une fois avec `curl`.

Règles : codes WMO 0 → Clear ; 1, 2 → PartlyCloudy ; 3 → Cloudy ; 45, 48 → Fog ; 51–57 → Drizzle ; 61–67 → Rain ; 71–77, 85, 86 → Snow ; 80–82 → Showers ; 95–99 → Thunder ; inconnu → Cloudy. Températures arrondies au degré. `days` = les cinq jours après aujourd'hui. Rafraîchissement : au démarrage, au changement de ville, puis toutes les 30 min ; délai de requête 10 s. Échec avec une prévision en mémoire → `Ready { stale: true }` ; sans prévision → `Unavailable`. Aucune ville → `Unset`. La dernière prévision n'est pas enregistrée sur disque.

Vue : petite = ville (12 px, encre 2, coupée), pictogramme 26 px, température 40 px, état 12 px ; large = ville, 48 px, état, pictogramme 40 px, trois jours (jour abrégé `lun.` et maximale) ; grande = ville, 56 px, état, « min. 7° · max. 13° », pictogramme 48 px, filet, cinq jours avec barre min–max (relief, portion corail) et les deux valeurs. `Unset` : bouton « Choisir une ville » → `open_settings('widgets')`. `stale` : « Hors ligne » à la place de la ville. `Unavailable` : « Météo indisponible ». `Loading` : nom de la ville et « … » à la place de la température. Pictogrammes : un tracé par `Sky`, trait 1,6, corail.

- [ ] **Step 1: Tests Rust**

```rust
#[test] fn parses_recorded_forecast();              // température, ciel, 5 jours, min/max du jour
#[test] fn parses_recorded_search_results();        // nom, région, latitude, longitude
#[test] fn search_with_no_results_is_empty();       // {"generationtime_ms":…} sans "results" → Ok(vec![])
#[test] fn unexpected_json_is_an_error_not_a_panic(); // "{}", "[]", "<html>" — Review Focus 3
#[test] fn every_wmo_code_maps_to_a_sky();          // 0..=99 sans panique ; 2 → PartlyCloudy ; 63 → Rain ; 96 → Thunder ; 42 → Cloudy
#[test] fn search_url_percent_encodes_the_query();  // "Saint-Étienne" 
#[test] fn failed_refresh_keeps_last_forecast_as_stale();   // sur Core
#[test] fn failed_first_refresh_is_unavailable();
#[test] fn clearing_the_place_is_unset();
```

- [ ] **Step 2: Tests de la vue**

```ts
test('unset invites to choose a city', …);                 // bouton « Choisir une ville »
test('stale says offline and keeps the temperature', …);   // « Hors ligne », « 12° »
test('unavailable has a message, no temperature', …);      // « Météo indisponible »
test('wide lists three days, large lists five', …);
test('icon is labelled with the sky', …);                  // getByRole('img', { name: 'Éclaircies' })
test('a very long city name does not overflow', …);        // classe de coupe présente, title = nom complet
```

- [ ] **Step 3: Voir échouer, implémenter cœur, `weather_http.rs` (reqwest asynchrone sur le runtime de Tauri), vues ; relancer** → PASS.
- [ ] **Step 4: Banc** : poser une ville par `weather_set_place` (console de la fenêtre de tuile en build debug), capture : température réelle. Couper le réseau n'est pas tenté sur la machine du propriétaire ; le cas hors ligne est couvert par les tests.
- [ ] **Step 5: Rendu réel des trois tailles et des quatre états. Commit** — `feat(widgets): weather from Open-Meteo`

---

### Task 11: Musique

**Files:**
- Create: `crates/berth-shell/src/media.rs`, `packages/widgets/src/music/{manifest.ts,Music.tsx,Music.test.tsx}`
- Modify: `apps/berth/src-tauri/src/{app.rs,commands.rs}`, `packages/widgets/src/registry.ts`

**Interfaces:**
- Consumes: `MediaState`, `Core::set_media` (tâche 4).
- Produces:
```rust
pub struct NowPlaying { pub title: String, pub artist: String, pub playing: bool, pub position_ms: u64, pub duration_ms: u64, pub art_png: Option<Vec<u8>> }
pub enum MediaAction { PlayPause, Next, Previous }
pub struct MediaWatcher;
impl MediaWatcher { pub fn spawn(on_change: impl Fn(Option<NowPlaying>) + Send + 'static) -> windows::core::Result<MediaWatcher>; pub fn send(&self, action: MediaAction); }
```
- Commande : `media_command(action: "playPause" | "next" | "previous")`.

Source : `Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager` (session courante, événements de changement de session, de propriétés et de lecture). Lire d'abord, pour référence seulement, comment Ledge lit le média en cours (`kl/main`, crate `ledge-native`). La pochette est réduite à 352 px de côté au plus et transmise en `data:image/png;base64,…` ; l'application ne renvoie la pochette que si elle a changé.

Vue : petite = pochette 64 px rayon 10, bouton lecture 34 px corail, titre (600) et artiste (12 px, encre 2) coupés ; large = pochette 120 px rayon 12, titre, artiste, barre de progression 3 px (relief, portion corail), précédent / lecture-pause / suivant (30 px) ; grande = pochette 176 px rayon 14 centrée, titre et artiste centrés, barre, boutons 34 px. La progression avance localement entre deux instantanés tant que `playing`. Sans session : « Aucune lecture en cours », boutons désactivés. Sans pochette : carré de relief avec filet. Libellés : « Piste précédente », « Lecture », « Pause », « Piste suivante ».

- [ ] **Step 1: Tests de la vue**

```ts
test('no session shows the empty message and disables controls', …);   // Review Focus 4
test('missing art shows the placeholder, no <img>', …);
test('long title is truncated and keeps its full text in title', …);
test('play button label follows the playing state', …);                 // « Pause » quand playing
test('buttons send playPause, next, previous', …);
test('progress width is position over duration, 0 when duration is 0', …);
test('small has one button, wide and large have three', …);
```

- [ ] **Step 2: Voir échouer, implémenter vue et `media.rs`, brancher.**
- [ ] **Step 3: Banc** : lancer une lecture dans un lecteur du propriétaire **avec son accord**, sinon vérifier seulement l'état vide ; `bt click` sur lecture-pause et relire l'instantané (journal). Dire dans le compte rendu ce qui a été vérifié.
- [ ] **Step 4: Rendu réel des trois tailles et de l'état vide. Commit** — `feat(widgets): music from the Windows media session`

---

### Task 12: Menu du clic droit

**Files:**
- Create: `apps/berth/src/views/menu/{ContextMenu.tsx,ContextMenu.test.tsx}`
- Modify: `apps/berth/src-tauri/src/{windows.rs,commands.rs}`, `apps/berth/src/views/widget/WidgetWindow.tsx`, `apps/berth/src/App.tsx`

**Interfaces:**
- Produces : commandes `open_menu(id: u32)` (fenêtre `menu`, URL `index.html?view=menu&id=<id>`, posée au curseur, ramenée dans l'écran, fermée dès qu'elle perd le premier plan) et `close_menu()`.

Contenu, 232 px de large, carte rayon 12, lignes de 30 px au style `.mi` de la maquette (`box-sizing: border-box`), séparateurs en filet :

```
Taille        [ Petite | Large | Grande ]     segment ; taille courante en corail 18 % ; une taille absente de `canGrow` est désactivée, title « Pas de place sur cet écran »
Ajouter un widget…                            → open_settings('widgets')
Retirer ce widget                             désactivé si verrouillé
──────────
Verrouiller la disposition   /  Déverrouiller la disposition
Réglages…
──────────
Quitter Berth
```

Clavier : flèches haut/bas entre les lignes, gauche/droite dans le segment, Entrée, Échap ferme. `role="menu"`, `role="menuitem"`, segment en `role="radiogroup"`.

- [ ] **Step 1: Tests**

```ts
test('current size is checked', …);
test('a size without room is disabled and says why', …);       // Review Focus 5
test('locked: remove is disabled, label is « Déverrouiller la disposition »', …);
test('choosing a size sends resize then closes', …);
test('arrow keys move focus, Escape closes', …);
test('remove sends widget_remove with the tile id', …);
```

- [ ] **Step 2: Voir échouer, implémenter, relancer.**
- [ ] **Step 3: Banc** : clic droit (ajouter `rclick x y` à `tools/win-test/bt.ps1`) sur une tuile, capture du menu ; choisir « Grande » : `bt wins berth` montre la tuile à deux modules de côté, voisines intactes ; « Retirer ce widget » : une fenêtre de moins ; « Verrouiller » puis `bt drag` : le rectangle ne change pas ; clic ailleurs : le menu se ferme.
- [ ] **Step 4: Commit** — `feat(app): tile context menu`

---

### Task 13: Fenêtre Réglages

**Files:**
- Create: `apps/berth/src/views/settings/{SettingsWindow.tsx,Sidebar.tsx}`, `…/pages/{Appearance.tsx,Widgets.tsx,General.tsx,About.tsx}`, `…/controls/{Switch.tsx,Range.tsx,Group.tsx}`, tests à côté de chaque page
- Modify: `apps/berth/src-tauri/src/windows.rs`, `apps/berth/src/App.tsx`

**Interfaces:**
- Consumes: toutes les commandes ; `registry` (tâche 8).

Fenêtre `settings` de 780 × 500, sans décor, rayon 16, déplaçable par l'en-tête, croix de fermeture (la fenêtre est cachée, pas détruite). Barre latérale de 208 px : logo et « Réglages », puis Apparence, Widgets, Général, À propos ; entrée courante en corail 18 %. Reprendre exactement les contrôles de `berth-proto.dc.html` (interrupteur 36 × 20, curseur fin `.rg`, groupes rayon 12 fond `#f3eee60a`).

| Page | Contenu |
|---|---|
| Apparence | « Surfaces » : trois cartes avec aperçu. Seules les valeurs listées par la constante `AVAILABLE_SURFACES` (`['opaque']` ici, étendue à la tâche 15) sont sélectionnables ; les autres portent « À l'essai sur cette machine » et sont désactivées. |
| Widgets | « Taille » 75–150 %, pas de 5 ; « Verrouiller la disposition » avec « Les widgets ne se déplacent plus à la souris. » ; « Ville de la météo » : champ, recherche après 300 ms sans frappe, liste de cinq résultats au plus (« Nom, région »), « Aucune ville trouvée », « Recherche impossible hors ligne », ville courante avec « Retirer » ; « Ajouter un widget » : une ligne par entrée du registre (nom, description) avec trois boutons Petite / Large / Grande, et « Pas de place sur l'écran principal » si refus. |
| Général | « Lancer Berth au démarrage de Windows » ; texte « Si Berth s'arrête, Windows reprend la main. » ; bouton « Quitter Berth ». |
| À propos | logo 48 px, « Berth », version de l'instantané. |

- [ ] **Step 1: Tests**

```ts
test('sidebar switches pages and marks the current one', …);          // aria-current="page"
test('widget scale sends set_widget_pct with the slider value', …);
test('city search debounces, lists results, sets the place', …);
test('no result and offline have their own messages', …);              // Review Focus 3
test('add buttons send widget_add; a refusal shows the no-room message', …);
test('unavailable surfaces are disabled', …);
test('autostart switch reflects the snapshot and sends set_autostart', …);
test('every control is reachable by keyboard and labelled', …);
```

- [ ] **Step 2: Voir échouer, implémenter, relancer.**
- [ ] **Step 3: Rendu réel** des quatre pages à l'échelle 2, sombre et clair, comparé à la maquette ; corriger les écarts.
- [ ] **Step 4: Banc** : `open_settings` par le menu ; changer la taille à 125 % : les rectangles de `bt wins berth` grandissent de 25 %, sans chevauchement ; ajouter une horloge : une fenêtre de plus ; retirer toutes les tuiles, relancer : la fenêtre Réglages s'ouvre sur Widgets.
- [ ] **Step 5: Commit** — `feat(app): settings window`

---

### Task 14: Processus de garde, démarrage automatique, sortie propre

**Files:**
- Create: `crates/berth-shell/src/guard.rs`, `docs/adr/0003-guard-process.md`
- Modify: `apps/berth/src-tauri/src/{main.rs,app.rs,commands.rs}`, `apps/berth/src-tauri/Cargo.toml`

**Interfaces:**
- Produces:
```rust
pub enum RestoreAction { /* vide au lot 1 ; le lot 2 ajoute ShowNativeTaskbar { … } */ }
pub fn write_marker(actions: &[RestoreAction]) -> std::io::Result<()>;     // run_dir()/guard.json
pub fn clear_marker() -> std::io::Result<()>;
pub fn pending_marker() -> Option<Vec<RestoreAction>>;
pub fn spawn_guard(parent_pid: u32) -> std::io::Result<()>;                // relance l'exécutable avec `--guard <pid>`, détaché
pub fn run_guard(parent_pid: u32) -> !;                                    // attend la fin du parent ; si le marqueur existe encore : applique les actions, journalise, l'efface
```

Cycle : au démarrage, `pending_marker()` non vide → appliquer puis effacer (démarrage après plantage) ; écrire le marqueur ; lancer le garde. Sortie propre (`quit`, fermeture de session Windows) : appliquer les actions, effacer le marqueur ; le garde voit qu'il n'y a plus rien à faire. Le garde ne relance jamais Berth. Journal : `run_dir()/berth.log`, une ligne par événement, borné à 1 Mo (l'ancien est renommé `.1`). Démarrage automatique : `tauri-plugin-autostart`, aligné sur `settings.autostart` au démarrage et à chaque changement.

- [ ] **Step 1: Tests (Windows)**

```rust
#[test] fn marker_round_trips();
#[test] fn clear_marker_is_idempotent();
#[test] fn unreadable_marker_counts_as_empty_and_is_removed();
```

- [ ] **Step 2: Voir échouer, implémenter, relancer.**
- [ ] **Step 3: Banc — processus tué**

Run: `berth-win run` ; relever les processus `berth` (deux : application et garde) ; `taskkill /F /PID <application seule>` ; attendre 2 s.
Expected: plus aucun processus `berth` ; `berth.log` contient `guard: parent exited, restored 0 action(s)` ; `guard.json` absent ; aucune fenêtre `tile-*`.

- [ ] **Step 4: Banc — sortie propre et démarrage automatique**

« Quitter Berth » par le menu → les deux processus disparaissent, journal `quit: clean exit`. Activer puis désactiver « Lancer Berth au démarrage » → la valeur `Berth` apparaît puis disparaît sous `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (`reg query`).

- [ ] **Step 5: Commit** — `feat(app): guard process, autostart and clean exit`

---

### Task 15: Mesure des surfaces translucide et verre liquide

**Files:**
- Create: `docs/adr/0004-translucent-surfaces.md`, captures dans `docs/screens/surfaces/`
- Modify: `apps/berth/src/styles/berth.css`, `apps/berth/src-tauri/src/windows.rs`, constante `AVAILABLE_SURFACES`

C'est une mesure, pas une livraison : les deux valeurs ne deviennent sélectionnables que si le propriétaire valide les captures.

- [ ] **Step 1:** Brancher, derrière la variable d'environnement `BERTH_SURFACE_TRIAL=acrylic|mica|blur`, le flou de Windows sur les fenêtres de tuiles (crate `window-vibrancy` 0.8 ; lire sa documentation à jour), avec les teintes de la spec (translucide : carte à 70 % ; verre liquide : teinte 26 % sombre / 10 % clair, dégradé à 135°, liseré).
- [ ] **Step 2:** Pour chaque valeur, capturer au banc une tuile petite et une grande à l'échelle réelle, sur le fond d'écran du propriétaire, en sombre et en clair, tuile au repos puis pendant un glisser. Regarder : les coins (le flou de Windows est rectangulaire, la tuile a un rayon de 20), le liseré, la traînée au déplacement.
- [ ] **Step 3:** Écrire l'ADR : ce qui a été essayé, les captures, la recommandation par valeur (proposer, proposer avec réserve, écarter). Montrer les captures au propriétaire et attendre sa décision.
- [ ] **Step 4:** Selon sa décision, étendre `AVAILABLE_SURFACES` et câbler `set_surface`, ou laisser `['opaque']` et retirer le code d'essai. Commit — `feat(app): translucent surfaces per measurement` ou `docs(adr): translucent surfaces deferred`.

---

### Task 16: Recette du lot et documentation

**Files:**
- Create: `docs/recette/lot-1.md`, `README.md`, `apps/berth/README.md`
- Modify: `docs/superpowers/specs/2026-12-06-berth-shell-design.md` (section « Faits techniques » : ce que le lot 1 a mesuré)

- [ ] **Step 1:** `tools/check.sh` passe ; `cargo doc --workspace --no-deps` et TypeDoc (`pnpm exec typedoc`) sans avertissement.
- [ ] **Step 2:** `tools/win/berth-win tauri build` ; copier l'installeur dans `C:\Users\Desan\Downloads` ; l'installer n'est lancé que par le propriétaire.
- [ ] **Step 3:** Rejouer au banc, sur le build de release, tous les scénarios des tâches 7, 12, 13 et 14, plus : redémarrage d'Explorer (`taskkill /F /IM explorer.exe` puis `start explorer`, **avec l'accord du propriétaire**) → les tuiles sont toujours là et repassent en bas de pile.
- [ ] **Step 4:** Écrire `docs/recette/lot-1.md` : un tableau scénario / attendu / observé / capture, et la liste franche de ce qui n'a pas été vérifié (jeu en plein écran exclusif, changement d'échelle à chaud, mise en veille).
- [ ] **Step 5:** Commit — `docs: lot 1 acceptance run`. Remettre au propriétaire : l'installeur, la recette, les captures.
