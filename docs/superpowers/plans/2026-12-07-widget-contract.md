# Contrat de widget ouvert — plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ajouter un widget à Berth = un dossier (+ une source Rust s'il a des données), avec Système et Réseau livrés comme premiers widgets à source.

**Architecture:** Le registre TS devient la seule liste des sortes ; Rust ne voit plus qu'un identifiant (`WidgetKind(String)`). Les données de widget passent par un emplacement générique `snapshot.widgets[kind]`, rempli par des sources Rust (`apps/berth/src-tauri/src/sources/`) via un `Publisher`. Mesures Windows dans `berth-shell`, calculs purs dans `berth-core::meters`, rendu dans `packages/widgets`.

**Tech Stack:** Rust 2021 (crate `windows` 0.62, serde, serde_json), Tauri 2, React 19, TypeScript strict, Vitest 4, `node:test` pour l'outil de squelette.

**Spec:** `docs/superpowers/specs/2026-12-07-widget-contract-design.md` (lire en entier avant toute tâche).

## Global Constraints

- Identifiant de sorte valide : `^[a-z][a-z0-9-]{1,31}$` ; `widget_add` refuse le reste avec `Refusal::BadKind` (`"badKind"` côté TS).
- Le JSON des réglages ne change pas (`"clock"` reste `"clock"`) : pas de nouvelle version de schéma, pas de migration.
- Les identifiants relus des réglages ne sont pas revalidés.
- Donnée de widget : 64 Kio sérialisés au plus ; au-delà `set_widget_data` refuse et journalise.
- Une publication de snapshot au plus par seconde et par source, la dernière valeur gagne ; une donnée de widget ne resynchronise aucune fenêtre.
- `Source::run` : une fois, au démarrage, sur un thread OS à lui ; pas de `stop` ; dernière valeur gardée quand la dernière tuile part ; rien n'est persisté.
- Tout ce qui passe entre widget et source est du JSON simple.
- Système : `kind: "system"`, mesure toutes les 2 s, historique 60 valeurs ; Réseau : `kind: "network"`, chaque seconde, historique 60 valeurs. Les deux : `sizes: ["small", "wide"]`, ne mesurent que si `wanted()`.
- Ambre (`var(--warning)`) à 90 % ou plus (disque ou RAM) ; barres et courbe descendante en `var(--info)`, courbe montante en `var(--at-ink2)`.
- Débits : Ko/s sous 1 Mo/s, Mo/s au-delà, une décimale, virgule (`999 o/s` → `1,0 Ko/s` ; 1 Ko = 1 000 o, 1 Mo = 1 000 000 o ; une valeur qui s'arrondit à 1 000,0 Ko/s s'affiche `1,0 Mo/s`).
- Seules les cartes physiques en service comptent (`HardwareInterface`, `IfOperStatusUp`, pas de boucle locale) ; un compteur qui recule donne 0.
- Pas de ping, pas de fréquence CPU. Le lecteur système seul (`%SystemDrive%`).
- Code, identifiants, commentaires en anglais ; textes visibles en français. Rien sous `packages/widgets/src` n'importe `@tauri-apps/*`. Tout `unsafe` reste dans `berth-shell`.
- Porte avant chaque commit de tâche : les commandes de la tâche ; porte de fin de branche : `tools/check.sh`. Une seule suite lourde à la fois.

## Review Focus

1. **Snapshot d'une version plus ancienne ou plus récente** — une tuile `"notes"` inconnue dans `settings.json` : Berth démarre, la tuile montre « Widget indisponible », les autres vues fonctionnent (test dans la tâche 3).
2. **Donnée de source mal formée** — `widgets.system = { cpu: "x" }` : seule la tuile Système tombe en état vide, `isSnapshot` reste vrai (tests dans les tâches 2 et 7).
3. **Taille enregistrée non déclarée** — une tuile `system` en `large` (réglages édités, ancien widget) : rendue en `wide`, le menu ne propose que petite et large (tests dans la tâche 3).
4. **Compteur réseau qui recule ou carte qui apparaît entre deux mesures** — débit 0 pour cette carte, jamais un nombre énorme (tests dans la tâche 6).
5. **Retrait puis remise d'une tuile** — la dernière valeur réapparaît tout de suite ; la source cesse de mesurer entre-temps (test de `wanted` dans la tâche 5).

---

### Task 1: `WidgetKind` devient un identifiant libre

**Files:**
- Modify: `crates/berth-core/src/layout/place.rs` (enum → struct), `crates/berth-core/src/core/mod.rs` (`Refusal::BadKind`), `crates/berth-core/src/settings/schema.rs` (`first_run`), tous les tests Rust qui copient `WidgetKind` (`.clone()` là où `Copy` servait)
- Modify: `apps/berth/src-tauri/src/commands/widgets.rs` (`widget_add`)
- Modify: `packages/widgets/src/snapshot.ts`, `packages/widgets/src/snapshotGuards.ts`, `apps/berth/src/lib/ipc.ts`
- Test: `crates/berth-core/src/layout/place.rs` (module `tests`), `packages/widgets/src/snapshotGuards.test.ts` (créer s'il n'existe pas)

**Interfaces:**
- Produces: `pub struct WidgetKind(String)` (`#[serde(transparent)]`, `Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord`), `WidgetKind::parse(s: &str) -> Option<WidgetKind>`, `WidgetKind::from_static(s: &'static str) -> WidgetKind` (panique si invalide, réservé aux constantes), `WidgetKind::as_str(&self) -> &str` ; `Refusal::BadKind` (`"badKind"`). TS : `type WidgetKind = string` ; `Refusal` gagne `"badKind"`.

- [ ] **Step 1: Tests qui échouent**

```rust
#[test]
fn kind_accepts_lowercase_ids_and_rejects_the_rest() {
    assert!(WidgetKind::parse("system").is_some());
    assert!(WidgetKind::parse("world-clock2").is_some());
    for bad in ["", "a", "System", "9lives", "-x", "a_b", &"a".repeat(33)] {
        assert!(WidgetKind::parse(bad).is_none(), "{bad}");
    }
}

#[test]
fn kind_json_is_the_bare_string() {
    let k = WidgetKind::from_static("clock");
    assert_eq!(serde_json::to_string(&k).unwrap(), "\"clock\"");
    let read: WidgetKind = serde_json::from_str("\"notes\"").unwrap(); // unknown kinds still load
    assert_eq!(read.as_str(), "notes");
}
```

```ts
test("a tile of a kind the registry does not know still passes the check", () => {
  const snap = structuredClone(fixture);
  snap.tiles[0].kind = "notes";
  expect(isSnapshot(snap)).toBe(true);
});
```

- [ ] **Step 2:** `tools/win/berth-win cargo test -p berth-core layout` et `pnpm --filter @berth/widgets test` → FAIL (`parse` absent ; garde rejette `"notes"`).
- [ ] **Step 3:** Implémenter. `widget_add(app, kind: String, size: Size)` : `WidgetKind::parse(&kind).ok_or(Refusal::BadKind)?` avant `core.add`. `first_run` utilise `WidgetKind::from_static`. `KINDS` disparaît ; `isTile` exige seulement une chaîne non vide.
- [ ] **Step 4:** `tools/win/berth-win cargo test --workspace` puis `pnpm -r exec tsc --noEmit && pnpm -r test` → PASS ; le fixture `snapshot.json` est inchangé.
- [ ] **Step 5:** Commit `refactor: widget kinds are free ids, the TS registry lists them`.

### Task 2: Emplacement générique `snapshot.widgets`

**Files:**
- Modify: `crates/berth-core/src/core/mod.rs` (champ `widget_data`, méthodes, `snapshot()`), `crates/berth-core/src/snapshot.rs` (`widgets`), `crates/berth-core/tests/fixtures/snapshot.json` (rebless : `"widgets": {}`)
- Modify: `packages/widgets/src/snapshot.ts`, `packages/widgets/src/snapshotGuards.ts`, `packages/widgets/src/types.ts`
- Test: `crates/berth-core/src/core/tests.rs`, `packages/widgets/src/snapshotGuards.test.ts`

**Interfaces:**
- Produces: `Core::set_widget_data(&mut self, kind: &WidgetKind, value: serde_json::Value) -> Result<(), WidgetDataError>`, `Core::clear_widget_data(&mut self, kind: &WidgetKind)`, `Core::wants(&self, kind: &WidgetKind) -> bool` (une instance de cette sorte existe dans les réglages) ; `pub enum WidgetDataError { TooLarge { bytes: usize } }` ; `pub const WIDGET_DATA_MAX: usize = 64 * 1024` ; `Snapshot::widgets: BTreeMap<WidgetKind, serde_json::Value>`. TS : `Snapshot.widgets: Record<string, unknown>` ; `WidgetManifest` gagne `parse?(raw: unknown): D | null`.

- [ ] **Step 1: Tests qui échouent**

```rust
#[test]
fn widget_data_shows_in_the_snapshot_and_is_kept_by_kind() {
    let mut c = core_with(vec![monitor("a", 1920, 1000, 1.0, true)]);
    let k = WidgetKind::from_static("system");
    c.set_widget_data(&k, serde_json::json!({"cpu": 12})).unwrap();
    assert_eq!(c.snapshot().widgets[&k], serde_json::json!({"cpu": 12}));
    c.clear_widget_data(&k);
    assert!(c.snapshot().widgets.is_empty());
}

#[test]
fn widget_data_over_64_kib_is_refused_and_the_old_value_stays() {
    let mut c = core_with(vec![monitor("a", 1920, 1000, 1.0, true)]);
    let k = WidgetKind::from_static("system");
    c.set_widget_data(&k, serde_json::json!(1)).unwrap();
    let big = serde_json::json!("x".repeat(WIDGET_DATA_MAX));
    assert!(matches!(c.set_widget_data(&k, big), Err(WidgetDataError::TooLarge { .. })));
    assert_eq!(c.snapshot().widgets[&k], serde_json::json!(1));
}

#[test]
fn wants_follows_the_placed_instances() {
    let mut c = core_with(vec![monitor("a", 1920, 1000, 1.0, true)]);
    let k = WidgetKind::from_static("network");
    assert!(!c.wants(&k));
    let id = c.add(k.clone(), Size::Small, None).unwrap();
    assert!(c.wants(&k));
    c.remove(id).unwrap();
    assert!(!c.wants(&k));
}
```

```ts
test("widgets must be an object; what it holds is each widget's business", () => {
  expect(isSnapshot({ ...fixture, widgets: { system: { cpu: "x" } } })).toBe(true);
  expect(isSnapshot({ ...fixture, widgets: null })).toBe(false);
  expect(isSnapshot({ ...fixture, widgets: [] })).toBe(false);
});
```

- [ ] **Step 2:** Lancer les deux suites → FAIL.
- [ ] **Step 3:** Implémenter. La taille se mesure sur `serde_json::to_vec(&value)`. Rebless : `BERTH_BLESS=1 tools/win/berth-win cargo test -p berth-core --test snapshot_fixture`.
- [ ] **Step 4:** `tools/win/berth-win cargo test --workspace && pnpm -r test` → PASS.
- [ ] **Step 5:** Commit `feat(core): generic per-widget data in the snapshot`.

### Task 3: Tuile inconnue et tailles déclarées

**Files:**
- Create: `apps/berth/src/views/widget/Unavailable.tsx`, `packages/widgets/src/sizes.ts`
- Modify: `apps/berth/src/views/widget/WidgetWindow.tsx`, `apps/berth/src/views/menu/ContextMenu.tsx`, `packages/widgets/src/index.ts`
- Test: `apps/berth/src/views/widget/WidgetWindow.test.tsx`, `apps/berth/src/views/menu/ContextMenu.test.tsx`, `packages/widgets/src/sizes.test.ts`

**Interfaces:**
- Produces: `renderSize(declared: readonly WidgetSize[], actual: WidgetSize): WidgetSize` (la plus grande taille déclarée qui ne dépasse pas `actual`, dans l'ordre small < wide < large ; la plus petite déclarée si aucune) ; `UnavailableTile({ id, kind, locked }: { id: number; kind: string; locked: boolean })`.

- [ ] **Step 1: Tests qui échouent**

```ts
test("renderSize keeps a declared size and falls back to the largest that fits", () => {
  expect(renderSize(["small", "wide"], "wide")).toBe("wide");
  expect(renderSize(["small", "wide"], "large")).toBe("wide");
  expect(renderSize(["wide", "large"], "small")).toBe("wide");
});
```

WidgetWindow (mock d'`intents`) : une tuile `kind: "notes"` affiche « Widget indisponible » et « notes » ; « Retirer » appelle `intents.remove(id)` ; avec `settings.locked` le bouton a `aria-disabled="true"` et n'appelle rien. Une tuile d'un manifest `sizes: ["small","wide"]` en `large` rend le composant avec `size="wide"`.

ContextMenu : pour une tuile `system`, le segment ne contient que « Petite » et « Large » (`queryByText("Grande")` est `null`) ; pour une sorte inconnue, seule la taille courante est affichée.

- [ ] **Step 2:** `pnpm --filter @berth/app test` et `pnpm --filter @berth/widgets test` → FAIL.
- [ ] **Step 3:** Implémenter. La tuile indisponible est un `Tile` à la taille enregistrée, texte en `var(--at-ink2)`, bouton `<button>` « Retirer ». Le menu filtre `SIZES` par `manifestFor(tile.kind)?.sizes ?? [tile.size]` avant le test de place.
- [ ] **Step 4:** Les deux suites → PASS.
- [ ] **Step 5:** Commit `feat(views): unknown tiles can be removed, menus offer declared sizes only`.

### Task 4: Actions propres à un widget

**Files:**
- Create: `apps/berth/src-tauri/src/sources/mod.rs` (trait, registre vide, routage)
- Modify: `apps/berth/src-tauri/src/commands/widgets.rs` (`widget_action`), `apps/berth/src-tauri/src/main.rs` (enregistrer la commande, `mod sources`), `apps/berth/src-tauri/Cargo.toml` (`serde_json = "1"` en dépendance normale), `packages/widgets/src/actions.ts`, `apps/berth/src/lib/ipc.ts`, `apps/berth/src/views/widget/WidgetWindow.tsx`
- Test: `apps/berth/src-tauri/src/sources/mod.rs` (module `tests`), `apps/berth/src/views/widget/WidgetWindow.test.tsx`

**Interfaces:**
- Produces: le trait `Source` du § 5 de la spec, avec `run(self: Arc<Self>, publisher: Publisher)` et `action(&self, tile: InstanceId, name: &str, payload: serde_json::Value) -> Result<(), String>` ; `pub fn all() -> Vec<Arc<dyn Source>>` (vide ici, marqueurs `// new-widget: modules` et `// new-widget: sources` pour la tâche 8) ; `pub fn find<'a>(sources: &'a [Arc<dyn Source>], kind: &str) -> Option<&'a Arc<dyn Source>>` ; état Tauri `Sources(Vec<Arc<dyn Source>>)` ; commande `widget_action(app, kind: String, tile: InstanceId, name: String, payload: serde_json::Value) -> Result<(), String>` (appel sur `spawn_blocking`) ; TS `WidgetActions.send(name: string, payload?: unknown): Promise<void>`, `intents.widgetAction(kind, tile, name, payload)`. `Publisher` est déclaré ici (struct vide de comportement) et rempli à la tâche 5.

- [ ] **Step 1: Tests qui échouent** — Rust : `find` trouve une source factice par sa sorte, rend `None` pour une sorte inconnue ; l'action par défaut rend `Err("no actions")`. TS : dans une tuile `id: 7, kind: "clock"`, un composant de test qui appelle `useContext(WidgetActionsContext).send("ping", { a: 1 })` provoque `intents.widgetAction("clock", 7, "ping", { a: 1 })`.
- [ ] **Step 2:** `tools/win/berth-win cargo test -p berth sources` et `pnpm --filter @berth/app test` → FAIL.
- [ ] **Step 3:** Implémenter. Une sorte sans source rend `Err("no source for <kind>")` ; la vue journalise l'erreur (`console.error("widget_action failed", …)`). Le contexte sans fournisseur garde un `send` qui ne fait rien.
- [ ] **Step 4:** Les deux suites → PASS.
- [ ] **Step 5:** Commit `feat: widgets send their own actions to their source`.

### Task 5: `Publisher` et lancement des sources

**Files:**
- Create: `apps/berth/src-tauri/src/sources/publisher.rs`, `crates/berth-core/src/publish_gate.rs` (porte de débit pure)
- Modify: `apps/berth/src-tauri/src/sources/mod.rs`, `apps/berth/src-tauri/src/app.rs` (`publish_snapshot_later`, lancement après `search::start`), `crates/berth-core/src/lib.rs`
- Test: `crates/berth-core/src/publish_gate.rs` (module `tests`)

**Interfaces:**
- Consumes: `Core::set_widget_data`, `Core::wants` (tâche 2).
- Produces: `PublishGate::new(min_gap: Duration)`, `PublishGate::offer(&mut self, now: Instant) -> Gate` avec `enum Gate { Now, After(Duration), AlreadyPending }`, `PublishGate::fired(&mut self, now: Instant)` ; `Publisher::publish(&self, value: serde_json::Value)`, `Publisher::wanted(&self) -> bool`, `Publisher::wait_wanted(&self)` (dort par pas d'une seconde jusqu'à `wanted()`) ; `pub(crate) fn publish_snapshot_later(app: &AppHandle)` dans `app.rs` (lit `core.snapshot()` sur le fil principal et appelle `publish`, sans `windows::sync`, barre, dock ni recherche) ; `sources::start(app: &AppHandle)` qui gère l'état `Sources` et lance chaque `run` sur `std::thread::Builder::new().name(format!("berth-source-{kind}"))`, une panique étant attrapée (`catch_unwind`) et journalisée.

- [ ] **Step 1: Tests qui échouent**

```rust
#[test]
fn first_offer_goes_now_then_waits_out_the_second() {
    let t0 = Instant::now();
    let mut g = PublishGate::new(Duration::from_secs(1));
    assert_eq!(g.offer(t0), Gate::Now);
    g.fired(t0);
    assert_eq!(g.offer(t0 + Duration::from_millis(300)), Gate::After(Duration::from_millis(700)));
    assert_eq!(g.offer(t0 + Duration::from_millis(500)), Gate::AlreadyPending);
    g.fired(t0 + Duration::from_secs(1));
    assert_eq!(g.offer(t0 + Duration::from_millis(2100)), Gate::Now);
}
```

- [ ] **Step 2:** `tools/win/berth-win cargo test -p berth-core publish_gate` → FAIL.
- [ ] **Step 3:** Implémenter. `publish` écrit toujours la valeur dans le cœur (la dernière gagne), puis selon `offer` : `Now` → `publish_snapshot_later` ; `After(d)` → un `std::thread` qui dort `d`, puis publie et appelle `fired` ; `AlreadyPending` → rien. Un refus `TooLarge` est journalisé (`source <kind>: data too large (<n> bytes)`) et ne publie rien.
- [ ] **Step 4:** `tools/win/berth-win cargo test --workspace` et `tools/win/berth-win cargo clippy --workspace --all-targets -- -D warnings` → PASS.
- [ ] **Step 5:** Commit `feat(app): sources publish widget data at most once a second`.

### Task 6: Mesures Windows et calculs purs

**Files:**
- Create: `crates/berth-core/src/meters.rs`, `crates/berth-shell/src/meters.rs`
- Modify: `crates/berth-core/src/lib.rs`, `crates/berth-shell/src/lib.rs` (`#[cfg(windows)] mod meters; pub use meters::{…}`), `crates/berth-shell/Cargo.toml` (features `Win32_System_SystemInformation`, `Win32_NetworkManagement_IpHelper`, et `Win32_NetworkManagement_Ndis` si les types l'exigent), `crates/berth-core/src/core/mod.rs` (`Core::network(&self) -> NetworkView`)
- Test: `crates/berth-core/src/meters.rs` (module `tests`), `crates/berth-shell/src/meters.rs` (un test de fumée Windows : chaque lecture rend `Some` / une liste)

**Interfaces:**
- Produces (core, pur) : `CpuTimes { idle: u64, kernel: u64, user: u64 }` (kernel inclut idle, comme `GetSystemTimes`) ; `cpu_percent(prev: CpuTimes, now: CpuTimes) -> Option<u8>` (`None` si aucun temps n'a passé) ; `IfSample { luid: u64, rx: u64, tx: u64 }` ; `rates(prev: &[IfSample], now: &[IfSample], elapsed: Duration) -> (u64, u64)` (octets/s descendant, montant ; une carte absente de `prev` ou un compteur qui recule compte 0) ; `History::new(cap: usize)`, `History::push(&mut self, v: f64)`, `History::to_vec(&self) -> Vec<f64>` ; `SystemData { cpu: Option<u8>, cpu_history: Vec<f64>, mem_used: u64, mem_total: u64, disk: Option<DiskData { root: String, free: u64, total: u64 }> }` et `NetworkData { link: Link, name: Option<String>, down: u64, up: u64, down_history: Vec<f64>, up_history: Vec<f64> }`, `enum Link { Wifi, Wired, Offline, Unknown }`, tous `Serialize` en camelCase (`cpu: null` avant la deuxième mesure). Produces (shell) : `cpu_times() -> Option<(u64, u64, u64)>`, `memory() -> Option<(u64, u64)>` (utilisé, total), `system_disk() -> Option<(String, u64, u64)>` (racine `"C:"`, libre, total), `if_counters() -> Vec<(u64, u64, u64)>` (luid, rx, tx des cartes physiques en service), `connection_name() -> Option<String>` (`ConnectionProfile::ProfileName`).

- [ ] **Step 1: Tests qui échouent** (core)

```rust
#[test]
fn cpu_percent_is_busy_time_over_total_time() {
    let a = CpuTimes { idle: 100, kernel: 150, user: 50 };
    let b = CpuTimes { idle: 160, kernel: 230, user: 70 }; // total +100, idle +60
    assert_eq!(cpu_percent(a, b), Some(40));
    assert_eq!(cpu_percent(a, a), None);
}

#[test]
fn rates_ignore_new_cards_and_counters_that_went_back() {
    let prev = [IfSample { luid: 1, rx: 1_000, tx: 500 }, IfSample { luid: 2, rx: 9_000, tx: 9_000 }];
    let now = [
        IfSample { luid: 1, rx: 3_000, tx: 700 },
        IfSample { luid: 2, rx: 10, tx: 10 },          // reset
        IfSample { luid: 3, rx: 5_000_000, tx: 1 },    // new card
    ];
    assert_eq!(rates(&prev, &now, Duration::from_secs(2)), (1_000, 100));
}

#[test]
fn history_keeps_the_last_cap_values() {
    let mut h = History::new(3);
    for v in [1.0, 2.0, 3.0, 4.0] { h.push(v); }
    assert_eq!(h.to_vec(), vec![2.0, 3.0, 4.0]);
}

#[test]
fn system_data_json_matches_the_spec() {
    let d = SystemData { cpu: None, cpu_history: vec![], mem_used: 1, mem_total: 2, disk: None };
    assert_eq!(serde_json::to_value(&d).unwrap(),
        serde_json::json!({"cpu": null, "cpuHistory": [], "memUsed": 1, "memTotal": 2, "disk": null}));
}
```

- [ ] **Step 2:** `tools/win/berth-win cargo test -p berth-core meters` → FAIL.
- [ ] **Step 3:** Implémenter le module pur, puis les lectures Win32 (`GetSystemTimes`, `GlobalMemoryStatusEx`, `GetDiskFreeSpaceExW` sur `%SystemDrive%\`, `GetIfTable2` + `FreeMibTable`, filtre `InterfaceAndOperStatusFlags.HardwareInterface` et `OperStatus == IfOperStatusUp`). Chaque `unsafe` a son commentaire `// SAFETY:`.
- [ ] **Step 4:** `tools/win/berth-win cargo test --workspace && tools/win/berth-win cargo clippy --workspace --all-targets -- -D warnings` → PASS.
- [ ] **Step 5:** Commit `feat: system and network meters`.

### Task 7: Widgets Système et Réseau

**Files:**
- Create: `apps/berth/src-tauri/src/sources/system.rs`, `apps/berth/src-tauri/src/sources/network.rs` ; `packages/widgets/src/Sparkline.tsx` ; `packages/widgets/src/system/{manifest.ts,System.tsx,parse.ts,System.test.tsx,parse.test.ts}` ; `packages/widgets/src/network/{manifest.ts,Network.tsx,parse.ts,format.ts,Network.test.tsx,format.test.ts}`
- Modify: `apps/berth/src-tauri/src/sources/mod.rs` (deux lignes), `packages/widgets/src/registry.ts` (deux lignes)
- Test: les fichiers `*.test.*` ci-dessus

**Interfaces:**
- Consumes: `Source`, `Publisher` (tâches 4–5), `meters` (tâche 6), `Core::network` (tâche 6), `renderSize` (tâche 3).
- Produces: `SystemSource`, `NetworkSource` ; `systemManifest: WidgetManifest<SystemData | null>`, `networkManifest: WidgetManifest<NetworkData | null>` (types TS miroirs du JSON de la tâche 6) ; `parseSystem(raw: unknown): SystemData | null`, `parseNetwork(raw: unknown): NetworkData | null` ; `formatRate(bytesPerSec: number): string` ; `isHot(used: number, total: number): boolean` (≥ 90 %) ; `Sparkline({ values, max?, color, width, height })` (SVG `aria-hidden`).

Textes : galerie Système « Processeur, mémoire et disque système, toutes les 2 s. », Réseau « Débit descendant et montant de la connexion, chaque seconde. » ; titres de tuile « Système », et le nom du réseau (à défaut « Wi-Fi », « Ethernet », « Réseau ») ; « Hors ligne » ; « … » avant la deuxième mesure ; état vide (donnée `null`) : le titre et « … ».

- [ ] **Step 1: Tests qui échouent**

```ts
test("formatRate", () => {
  expect(formatRate(0)).toBe("0,0 Ko/s");
  expect(formatRate(999)).toBe("1,0 Ko/s");
  expect(formatRate(999_999)).toBe("1,0 Mo/s"); // rounds to 1 000 Ko/s: shown in Mo/s
  expect(formatRate(12_400_000)).toBe("12,4 Mo/s");
});
test("isHot from 90 %", () => {
  expect(isHot(89, 100)).toBe(false);
  expect(isHot(90, 100)).toBe(true);
});
test("parseSystem refuses a wrong shape", () => {
  expect(parseSystem({ cpu: "x" })).toBeNull();
  expect(parseSystem(undefined)).toBeNull();
});
```

Composants (jsdom), par taille déclarée : Système petite montre « CPU », « RAM » et « C: » avec leurs pourcentages ; un disque à 91 % porte la couleur `var(--warning)` ; `cpu: null` affiche « … ». Réseau petite montre « ↓ 12,4 » et « ↑ 1,1 » et « Mo/s » ; `link: "offline"` affiche « Hors ligne » et des débits à 0 ; large montre deux courbes.

Rust : `SystemSource::kind() == "system"`, `NetworkSource::kind() == "network"`.

- [ ] **Step 2:** `pnpm --filter @berth/widgets test` → FAIL.
- [ ] **Step 3:** Implémenter. Chaque `run` : `wait_wanted()`, puis boucle mesure → calcul → `publish(serde_json::to_value(data))`, pas de 2 s (Système) ou 1 s (Réseau), retour à `wait_wanted()` dès que `wanted()` est faux (l'historique repart de zéro au retour ; la dernière valeur publiée reste affichée). Le formatage d'un `formatRate` utilise `Intl.NumberFormat("fr-FR", { minimumFractionDigits: 1, maximumFractionDigits: 1 })`. Rendu fidèle à la planche « Autres widgets proposés » de la toile https://claude.ai/artifact/UWUo6LEoV2kQKV1yEGdn4F.
- [ ] **Step 4:** `pnpm -r test && tools/win/berth-win cargo test --workspace` → PASS. Puis un essai réel : `tools/win/berth-win run`, ajouter Système et Réseau depuis la galerie, vérifier que les chiffres bougent, qu'un téléchargement fait monter ↓, et que le menu ne propose pas « Grande ».
- [ ] **Step 5:** Commit `feat(widgets): System and Network widgets`.

### Task 8: Outils et guide du contributeur

**Files:**
- Create: `tools/new-widget/scaffold.mjs`, `tools/new-widget/new-widget.mjs`, `tools/new-widget/scaffold.test.mjs`, `docs/widgets.md`, `docs/adr/0010-open-widget-contract.md`
- Modify: `package.json` (racine : `"scripts": { "new-widget": "node tools/new-widget/new-widget.mjs" }`), `tools/check.sh` (ajouter `node --test tools/new-widget`), `packages/widgets/src/registry.test.ts`, `packages/widgets/README.md`, `packages/widgets/AGENTS.md`, `AGENTS.md` (carte du dépôt : `sources/`, `tools/new-widget`), `docs/superpowers/specs/2026-12-06-berth-shell-design.md` (hors périmètre : « widgets de tiers » → « widgets installés sans recompiler Berth »)

**Interfaces:**
- Consumes: marqueurs `// new-widget: modules` / `// new-widget: sources` (tâche 4), `entry(...)` du registre.
- Produces: `scaffold(id: string, opts: { source: boolean }, files: Record<string, string>): Record<string, string>` (pure : prend le contenu actuel de `registry.ts` et `sources/mod.rs`, rend les fichiers à écrire, lève une `Error` pour un identifiant invalide ou déjà pris) ; CLI `pnpm new-widget <id> [--source]`.

- [ ] **Step 1: Tests qui échouent**

```js
test("scaffold adds the folder and one registry line", () => {
  const out = scaffold("world-clock", { source: false }, { "packages/widgets/src/registry.ts": REGISTRY });
  assert.ok(out["packages/widgets/src/world-clock/manifest.ts"].includes('kind: "world-clock"'));
  assert.ok(out["packages/widgets/src/registry.ts"].includes("entry(worldClockManifest),"));
  assert.equal(Object.keys(out).some((p) => p.includes("src-tauri")), false);
});
test("--source also adds the Rust source and its registration", () => { /* sources/world_clock.rs + both markers filled */ });
test("refuses a bad or taken id", () => {
  assert.throws(() => scaffold("Bad", { source: false }, FILES), /invalid/);
  assert.throws(() => scaffold("clock", { source: false }, FILES), /already/);
});
```

Registre (vitest), en boucle sur `registry` : identifiant valide et unique, `sizes` non vide, sous-ensemble de `small|wide|large`, sans doublon ; le composant rend sans erreur dans chaque taille déclarée avec `data = manifest.select(fixture)` (le fixture a `widgets: {}` : les widgets à données rendent leur état vide). Les tests par widget existants restent.

- [ ] **Step 2:** `node --test tools/new-widget` et `pnpm --filter @berth/widgets test` → FAIL.
- [ ] **Step 3:** Implémenter le squelette (manifest français à compléter, composant `Tile` minimal, test de rendu des tailles ; avec `--source` : `sources/<id_underscore>.rs` qui publie `{}` une fois). Écrire `docs/widgets.md` (anglais) : anatomie, exemple sans données (horloge), exemple avec source (Système), contrat de grille et de tailles, règles (pas de réseau ni de Tauri dans le paquet, `now` pour l'heure, vrais `<button>`, 64 Kio, une publication par seconde), tester, faire un rendu, proposer une PR. ADR 0010 : contexte, décision, conséquences (option B toujours possible, JSON à la frontière).
- [ ] **Step 4:** `node --test tools/new-widget && pnpm -r test` → PASS ; essai à la main : `pnpm new-widget demo-x --source`, `tools/check.sh` passe, puis supprimer `demo-x`.
- [ ] **Step 5:** Commit `docs: contributor guide and new-widget scaffold`.

### Fin de branche

- [ ] `tools/check.sh` en entier → PASS.
- [ ] Revue de la branche entière, puis superpowers:finishing-a-development-branch. Ni push ni fusion sans le feu vert du propriétaire.
