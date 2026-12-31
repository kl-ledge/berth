# Moteur plus léger, lot 1 : fenêtres partagées — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Toutes les fenêtres légères de Berth partagent un seul moteur d'affichage, qui se répare seul après une panne.

**Architecture:** Une page cachée `host.html` ouvre les pages des autres fenêtres par `window.open` ; `on_new_window` leur donne la fenêtre que Tauri a déjà faite dans le même environnement. Un automate pur, dans `berth-core`, compte les pannes et décide : recharger, recréer, ou revenir aux fenêtres séparées.

**Tech Stack:** Rust, Tauri 2.13, webview2-com 0.39, React.

**Spec:** `docs/superpowers/specs/2026-12-31-light-engine-design.md` (parties 1, 5, 6 et 7)

## Global Constraints

- Partagées : tuiles, barres, dock, menu, panneau, recherche, aperçu, pastille, poignée, infobulle, propriétaire caché des barres, `external-bar`. À part : `settings`, `gallery`, `whats-new`.
- Aucune option de ligne de commande du navigateur.
- Retour complet en moins de 5 s ; jamais la page d'erreur d'Edge.
- Trois pannes en 2 min, ou page cachée pas chargée en 10 s : fenêtres séparées jusqu'au prochain démarrage, une ligne au journal.
- Signe de vie chaque seconde ; 10 manqués valent une panne ; une veille du PC ne compte pas.
- `berth-core` sans Windows ni Tauri. Un fichier, un rôle, 300 lignes environ. Commits en anglais, sans portée.
- Le code de `spike/light-engine` se lit, il ne se copie pas tel quel.

## Review Focus

- Un écran débranché pendant une reprise : la fenêtre a disparu, la demande d'ouverture en attente doit être abandonnée, pas répétée sans fin.
- Le PC sort de veille : pas de fausse panne.
- Berth quitte pendant une reprise : aucune fenêtre n'est refaite.
- Un menu ouvert au moment de la panne : il se ferme, et le clic droit suivant en ouvre un nouveau.
- Réglages ouverts pendant la panne : ils ne sont pas touchés, et gardent ce qui y est tapé.

---

### Task 1: L'automate des pannes

**Files:** Create `crates/berth-core/src/renderer.rs` ; Modify `crates/berth-core/src/lib.rs`

**Interfaces (Produces):**
```rust
pub enum Sharing { Shared, Separate }
pub enum Repair { Nothing, Reload, Rebuild, Separate }
pub struct Renderer { /* … */ }
impl Renderer {
    pub fn new(now: Instant) -> Self;
    pub fn sharing(&self) -> Sharing;
    pub fn loaded(&mut self, now: Instant);                       // la page cachée est prête
    pub fn failed(&mut self, whole_browser: bool, now: Instant) -> Repair;
    pub fn answered(&mut self, now: Instant);                     // signe de vie
    pub fn tick(&mut self, now: Instant) -> Repair;               // chaque seconde
}
```

- [ ] **Tests d'abord** : `one_failure_reloads` (`Reload`) ; `a_dead_browser_rebuilds` (`Rebuild`) ; `the_same_failure_said_by_many_windows_counts_once` (18 appels en 1 s : un `Reload`, puis `Nothing`) ; `three_failures_in_two_minutes_separate` (à 0, 50 et 110 s : `Separate`, et `sharing()` y reste) ; `failures_far_apart_never_separate` (toutes les 61 s, dix fois) ; `a_host_that_never_loads_separates` (`tick` à 10 s sans `loaded`) ; `ten_silent_seconds_are_a_failure` ; `a_sleep_is_not_silence` (deux `tick` séparés de plus de 5 s : le compte repart de zéro).
- [ ] `cargo test -p berth-core renderer` échoue, puis écrire, puis passe.
- [ ] Commit `feat: decide how to repair the shared renderer`

### Task 2: Une seule façon de faire une fenêtre

**Files:** Create `apps/berth/src-tauri/src/share.rs`, `apps/berth/public/host.html` ; Modify `main.rs` et les 13 lieux qui appellent `WebviewWindowBuilder::new`

**Interfaces (Produces):**
```rust
pub fn start(app: &AppHandle);                                    // avant toute autre fenêtre
pub fn builder<'a>(app: &'a AppHandle, label: impl Into<String>, url: WebviewUrl)
    -> WebviewWindowBuilder<'a, Wry, AppHandle>;                  // partagée si possible
pub fn builder_apart<'a>(/* mêmes arguments */) -> /* même type */;
```
`builder` et `builder_apart` posent eux-mêmes `general_autofill_enabled(false)` et `NO_WEBRTC`, retirés des 13 lieux.

- [ ] Test : `no_window_is_made_elsewhere` lit les sources de `src/` et n'accepte `WebviewWindowBuilder::new` que dans `share.rs`.
- [ ] La demande d'ouverture attend que Tauri connaisse la fenêtre : essais toutes les 50 ms, 5 s au plus, abandon si l'étiquette est refermée entre-temps. Le lien se fait par une étiquette dans l'adresse ; `on_new_window` refuse toute étiquette inconnue ou déjà servie.
- [ ] `settings`, `gallery` et `whats-new` passent par `builder_apart`.
- [ ] `berth-win cargo test -p berth` passe ; lancer Berth-dev : une seule ligne `--type=renderer` sans Réglages, deux avec.
- [ ] Commit `feat: share one renderer between the light windows`

### Task 3: La reprise

**Files:** Create `apps/berth/src-tauri/src/share/repair.rs` ; Modify `share.rs`, `crates/berth-shell/src/webview_failure.rs`

**Interfaces:** Consumes `Renderer`. Produces `on_page_gone(controller, impl Fn(Gone))` avec `enum Gone { Page, Browser }`, et `hide_error_page(controller)` (`IsBuiltInErrorPageEnabled = false`), posé sur toutes les fenêtres.

- [ ] `Reload` : 200 ms après la panne, fermer menu, panneau, recherche, aperçu, pastille, poignée et infobulle ; recharger la page cachée ; à son `on_page_load`, recharger les autres. Le prototype a montré que recharger garde un seul moteur et les fenêtres en place.
- [ ] `Rebuild` : détruire toutes les fenêtres, puis refaire la page cachée et resynchroniser barres, dock et tuiles par le chemin du démarrage.
- [ ] `Separate` : comme `Rebuild`, sans page cachée ; `builder` rend alors une fenêtre ordinaire.
- [ ] Une fenêtre à part dont la page meurt se recharge seule.
- [ ] Rien ne se répare si `lifecycle::is_quitting()`.
- [ ] Commit `feat: bring the windows back when their renderer ends`

### Task 4: Le signe de vie

**Files:** Modify `apps/berth/public/host.html` (son script dans `public/host.js`, la politique refuse un script écrit dans la page), `share.rs`, `build.rs` ; Create `capabilities/share-host.json` (la seule commande `share_alive`)

- [ ] Berth demande chaque seconde, la page répond par `share_alive`. `tick` tourne sur le fil principal.
- [ ] Une page partagée figée ne se tue pas par `reload` : finir d'abord le processus du moteur, comme `external/stop.rs` le fait pour un cadre.
- [ ] Commit `feat: notice a frozen shared renderer`

### Task 5: La mémoire qui monte

Mesuré au lot 0 : le moteur partagé passe de 131 à 346 Mo en 17 min sans qu'on y touche, puis redescend à 271.

**Files:** selon la cause ; le résultat s'écrit dans le protocole.

- [ ] Sur Berth-dev, deux relevés du tas JavaScript à 1 et 10 min (`HeapProfiler`, `Performance.getMetrics` par le port de débogage), et la mémoire du processus à côté. Dire si la montée est du JavaScript vivant, du JavaScript à ramasser, ou le navigateur.
- [ ] Une seule chose changée à la fois, 10 min chacune : état publié à toutes les fenêtres moins souvent, courbes de Système, animations.
- [ ] Du vivant qui s'accumule est une fuite : test qui la montre, puis correction. Du JavaScript à ramasser : réduire ce qui est produit, ou `MemoryUsageTargetLevel = Low` quand le bureau est caché. Ne pas forcer de ramassage par une option du navigateur.
- [ ] Commit `fix: keep the memory of the windows steady`

### Task 6: Prouver

**Files:** Modify `tools/win-test/external-trial.ps1` et `tools/win-test/trial/` ; Create `tools/win-test/memory.ps1`, `docs/adr/0025-shared-renderer.md` ; Modify `AGENTS.md`, `docs/recette/2026-12-31-light-engine-protocol.md`

- [ ] L'essai GitHub existant reste vert. Il gagne `share-one` (un seul moteur), `share-back` (moteur tué : toutes les tuiles redessinées en moins de 5 s), `share-apart` (trois morts : fenêtres séparées et dessinées) et `share-frozen` (page figée : revenue en moins de 15 s).
- [ ] `memory.ps1` : la mesure du prototype, rangée. M3 à M7, V2, V6, S7 et S8 mesurés sur un vrai PC, avec l'accord de son propriétaire, et écrits dans le protocole.
- [ ] Commit `test: prove that the shared renderer comes back`

La publication est une étape à part, sur accord du propriétaire.
