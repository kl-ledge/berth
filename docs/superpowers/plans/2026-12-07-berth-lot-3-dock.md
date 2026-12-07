# Berth lot 3 — le dock — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** un dock en pilule, flottant à 10 px du bas de l'écran principal, qui réserve sa hauteur. Il montre les applications épinglées puis, après un séparateur automatique, les applications ouvertes non épinglées. On y trouve les vraies icônes, la loupe, le nom au survol, le trait de l'application active, le point des applications ouvertes et des séparateurs posés par l'utilisateur. Un clic lance ou active l'application. Le dock a une page de réglages (taille, espacement, loupe) et s'efface devant le plein écran.

**Architecture:** le patron des lots 1 et 2 continue. `berth-core` (pur) garde les entrées épinglées dans les réglages (schéma 3), compose la vue du dock à partir des épinglées, des applications ouvertes et de l'application active, et calcule la géométrie (bande réservée, fenêtre au repos, fenêtre survolée). `berth-shell` porte le Win32 : app bar sur le bord bas, liste des fenêtres que la barre des tâches montrerait, identité d'application, icônes en grand, lancement. L'application ouvre une fenêtre web `dock`, la place et la tient synchronisée comme les barres. La vue React rend l'instantané et renvoie des intentions.

**Tech Stack:** celle du lot 2 (Rust 2021, Tauri 2.12, `windows` 0.62, React 19, TypeScript strict, Vitest 4). Fonctions du crate `windows` ajoutées au besoin : `Win32_UI_Shell_PropertiesSystem` (identifiant AUMID d'une fenêtre), `Win32_Graphics_Dwm` (déjà là pour le verre : `DWMWA_CLOAKED`).

**Spec:** `docs/superpowers/specs/2026-12-06-berth-shell-design.md` : « Dock (validé) », « Réglages » (page Dock), « Tailles en pourcentage », « Fenêtres » (plein écran, fenêtre agrandie), « Surfaces », « Faits techniques », « Ouvert » (point 5). Consignes : `CLAUDE.md`. Maquettes : `docs/mockups/berth-proto.dc.html` (sombre) et `berth-proto-clair.dc.html` (clair) : coque `.dk`, `.sp`, `.tip`, `.dot`, menu du dock, page « Dock ». Plan précédent : `docs/superpowers/plans/2026-12-06-berth-lot-2-top-bar-tray.md`.

## Décisions du propriétaire

Point ouvert 5 de la spec, posé le 2026-12-07 (tâche Ledge `t1575e6`). Le propriétaire a donné carte blanche (relayé par Nova le 2026-12-06 à 23:29) : les quatre recommandations A sont retenues.

1. Réordonner les icônes du dock par glisser. **Recommandé A :** oui, le long du dock ; glisser une application ouverte non épinglée dans la partie épinglée l'épingle à cet endroit ; glisser hors du dock ne retire rien.
2. Réordonner les icônes de la zone de notification. **Recommandé A :** pas au lot 3.
3. Clic droit sur une icône. **Recommandé A :** en-tête au nom de l'application, ses fenêtres ouvertes (une ligne par fenêtre), « Nouvelle fenêtre », « Ajouter un séparateur après » ou « Retirer le séparateur », « Garder dans le dock » ou « Désépingler du dock », « Fermer » si elle a des fenêtres. Clic droit sur le fond du dock : « Réglages du dock… ».
4. Écrans. **Recommandé A :** un seul dock, sur l'écran principal.

## Mes choix (points mineurs tranchés par le rédacteur)

- **Identité d'une application** (`AppKey`) : `exe:` suivi du chemin de l'exécutable en minuscules. Pour une fenêtre hébergée par `ApplicationFrameHost.exe` (application du Store), on prend `aumid:` suivi de l'AUMID de la fenêtre en minuscules ; sans AUMID lisible, la fenêtre n'apparaît pas dans le dock.
- **Cible de lancement** d'une épinglée : le chemin de l'exécutable (casse d'origine), ou `shell:AppsFolder\<AUMID>`. Elle est enregistrée avec le nom affiché au moment de l'épinglage.
- **Premier lancement et migration 2 → 3** : le dock contient l'Explorateur de fichiers seul (`C:\Windows\explorer.exe`, nom « Explorateur de fichiers »). Les épingles de la barre native ne sont pas importées.
- **Clic sur une icône :**
  - sans fenêtre : lance la cible ;
  - avec des fenêtres mais pas au premier plan : active la plus haute dans l'ordre Z, en la restaurant si elle est réduite ;
  - application active : réduit la fenêtre au premier plan, comme la barre de Windows.
  - Clic du milieu, ou Maj+clic : lance une nouvelle instance.
- **Géométrie,** en px logiques, multipliés par l'échelle de l'écran :
  - icône `round(32 × dock_pct / 100)` ;
  - coque `icône + 26` de haut, marge intérieure 0 16 13 ;
  - séparateur 9 de large ;
  - flottement 10.
  - La bande réservée fait `flottement + coque` : 68 à 100 %, soit 85 px physiques sur l'écran à 125 %. Elle prend toute la largeur de l'écran principal, en bas de ses bornes (pas de sa zone de travail).
- **Fenêtre du dock :**
  - au repos : la hauteur de la bande, la largeur de la coque plus `round(1,1 × icône)` de chaque côté pour la loupe, centrée ;
  - survolée : elle monte de `round(0,62 × icône) + 44` (64 à 100 %) pour la loupe et le nom. Elle redescend quand le pointeur quitte la coque.
  - Une fenêtre web transparente prend les clics même sur ses pixels transparents. C'est pourquoi la barre ne grandit que menu ouvert, et le dock que survolé.
- **Surfaces :** le dock suit le réglage (spec « Surfaces », relevé par Nova le 2026-12-07). Choix du propriétaire le 2026-12-07 : une plaque de verre. Sous translucide et verre liquide, une seconde fenêtre native, de la taille exacte de la coque, porte l'acrylique de DWM derrière la fenêtre du dock. La coque passe alors au rayon 8 des coins DWM, et la loupe déborde toujours au-dessus. En opaque, rien ne change. Voir la tâche 11b.
- **Plein écran :** le réglage du lot 2 `fullscreen_hides_bar` couvre aussi le dock (dock masqué si l'écran principal est en plein écran). Son libellé devient celui de la maquette : « Masquer la barre et le dock en plein écran ». Pas de nouveau champ.
- **Ordre des applications ouvertes non épinglées :** celui de leur première apparition pendant la session.
- **Icônes :** 128 px physiques (une icône de 52 px logiques × 150 % × 150 % fait 117 px), lues par `IShellItemImageFactory` sur la cible. Elles sont servies à la vue par identifiant (`dock_icon`), comme les images de la zone de notification.
- **Clavier :** le dock est une `toolbar`. ← → déplacent le focus, Entrée ou Espace font le clic, Maj+F10 ou la touche Menu ouvrent le menu, Alt+← → déplacent une épinglée.

## Dépendances

La branche `feat/lot-3` part de `feat/lot-2` (3b752a8). Elle sera rebasée sur `main` quand le lot 2 y sera fusionné. Interfaces du lot 2 consommées :

| Interface | Où | Usage |
|---|---|---|
| `Settings`, `migrate`, `SETTINGS_VERSION` (2) | `berth-core::settings`, `lib.rs` | schéma 3 |
| `Core::bar_layout`, `BarPlacement`, `Fullscreen` | `berth-core::core::bar` | modèle de `dock_layout`, plein écran |
| `Snapshot`, `SettingsView`, fixture `crates/berth-core/tests/fixtures/snapshot.json`, miroir `packages/widgets/src/snapshot.ts` | | champ `dock` |
| `AppBar`, `AppBarNotice` | `berth-shell::appbar` | bord bas |
| `app_info`, `AppInfo`, `image_path`, `encode_png` | `berth-shell` | nom, exécutable, PNG |
| `act`, `activate`, `app_windows`, `WindowAction` | `berth-shell::window_actions` | clic, menu |
| `EventListener`, `ShellEvent`, `win_events::Hooks` | `berth-shell::events` | `WindowsChanged` |
| `bar::{sync_bars, later, set_panel}`, `bar::changes` | `apps/berth/src-tauri/src/bar*` | modèle de `dock.rs` |
| `taskbar::bar_windows_now`, `bar::session::{handles, reregister_all, close_all}` | | le dock dans le marqueur de garde, après l'Explorateur, à la sortie |
| `menu.rs`, `MenuWindow`, `ContextMenu`, `.berth-mi` | | menu du dock |
| `png::{png_id, png_data_url}`, `tray::image` | | cache d'icônes |
| `Range`, `Switch`, `Group`, `Page`, `Sidebar`, `SettingsPage` | vues de réglages | page Dock |
| `tools/render/bar.cjs`, `tools/win-test/bt` | | rendus, banc |

## Global Constraints

- Code, identifiants et commentaires de documentation en anglais. Textes affichés en français, sans vouvoiement.
- Tout `unsafe` et tout appel Win32 dans `crates/berth-shell`. `berth-core` ne dépend ni de `windows` ni de `tauri`.
- Une commande Tauri valide, appelle le cœur ou la coquille, renvoie ; pas de logique. Un fichier, un rôle, environ 300 lignes au plus.
- `#![warn(missing_docs)]`, `//!` en tête de module, `///` et TSDoc sur tout symbole public. Contraintes de Windows commentées avec leur source. Aucun `TODO` sans ticket.
- Jamais de `SetWindowRgn`.
- Pixels physiques côté Rust. Dock de 75 à 150 %, par pas de 5 ; espacement de 4 à 24 px (défaut 12) ; loupe activée par défaut. 100 % vaut des icônes de 32 px.
- Dock, d'après la maquette :
  - coque pleine en pilule : carte opaque, liseré 1 px `--at-line2`, rayon 22, ombre `0 14px 34px -12px rgba(0,0,0,0.75)` ;
  - icônes de 32 px, écart 12 ;
  - loupe : taille `round(base × (1 + 0,62 × sin(f × π/2)))`, avec `f = max(0, 1 − d/2,6)` et `d = |i + 0,5 − pointeur|`, en rangs ;
  - nom : pastille au-dessus, à −34 px, rayon 8, 12 px, poids 500 ;
  - application active : trait corail de 12 × 3 ; autres ouvertes : point de 4 px `#a09a93`, à 9 px sous l'icône ;
  - séparateur : 9 × 30, filet de 1 px, corail au survol.
- « Mouvement réduit » : aucune transition (`prefers-reduced-motion`).
- **Windows ne reste jamais sans barre des tâches.** Le dock est une app bar : sa fenêtre entre dans le marqueur de garde (`RemoveAppBars`), donc sa réservation est rendue au plantage.
- Verrou du cœur : jamais tenu pendant un appel vers une autre application ni pendant une lecture de fichier. Les icônes et l'AUMID se lisent hors verrou, hors fil principal.
- Avant tout commit : `tools/check.sh`. Commits conventionnels en anglais, terminés par `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Pas de push.
- Banc :
  - le banc est partagé avec le lot 2 (même identité de debug) : ne lancer `berth.exe` qu'après le feu vert de Nova ;
  - arrêt : `berth-win stop`, puis `<target>\debug\berth.exe --restore` ;
  - ne jamais toucher au Berth installé, aux fenêtres du propriétaire ni à son Notepad ; essais sur une fenêtre de l'Explorateur ouverte sur `%TEMP%\berth-lot3-test` ;
  - état de référence à remettre : `bt mon` et `bt taskbars`, voir la mission.

## Review Focus

1. **Bande réservée en double ou perdue.** La barre (haut) et le dock (bas) sont deux app bars sur l'écran principal. Berth tué ou fermé : les deux réservations sont rendues, une fenêtre agrandie reprend tout l'écran. Tests : tâche 6 (`dock_window_is_in_the_marker`), banc de la tâche 13.
2. **Boucle d'écrans.** Réserver la bande change la zone de travail, ce qui produit `DisplaysChanged`, ce qui replace le dock. La géométrie part des bornes, et la réservation ne se refait que si son rectangle a changé. Tests : tâche 3 (`dock_reserve_ignores_the_work_area`), tâche 6 (`reserve_only_when_the_band_changes`).
3. **Applications qui naissent et meurent en rafale** (navigateur qui ouvre des fenêtres, installeur). La liste reste ordonnée et sans doublon. Une application fermée disparaît ; une épinglée fermée reste, sans point. Les événements sont regroupés. Tests : tâche 2 (`running_apps_keep_their_first_seen_order`, `a_closed_pinned_app_stays_without_a_dot`), tâche 5 (`burst_is_coalesced`).
4. **Application figée ou protégée.** Une application qui ne répond plus ne gèle ni le dock ni l'écouteur : aucun message vers ses fenêtres n'attend sans délai. Un processus dont l'exécutable est illisible n'apparaît pas, sans erreur. Tests : tâche 5 (`unreadable_process_is_skipped`), tâche 7 (clic par `activate`/`act`, déjà asynchrones).
5. **Séparateurs incohérents** après un désépinglage ou un déplacement : jamais de séparateur en tête, en queue ni doublé. Tests : tâche 2 (`separators_are_normalized`).

---

## Structure des fichiers

```
crates/berth-core/src/
  settings/schema.rs, settings/migrate.rs    schéma 3 : dock_pct, dock_gap, dock_magnify, dock ; migration 2 → 3
  dock/mod.rs                                 types publics : AppKey, DockEntry, RunningApp, DockItemView, DockView
  dock/entries.rs                             épingler, désépingler, séparateurs, déplacer, normaliser (pur)
  dock/view.rs                                compose la vue (épinglées, séparateur auto, ouvertes)
  dock/geometry.rs                            tailles, bande réservée, fenêtre au repos et survolée
  core/dock.rs, core/dock_tests.rs            intentions et dock_layout de Core
  snapshot.rs                                 champ `dock`, réglages du dock
crates/berth-shell/src/
  appbar.rs (+ appbar/edge.rs)                bord haut ou bas ; réserver sans déplacer la fenêtre
  task_windows.rs (+ tests)                   fenêtres que la barre montrerait, identité d'application
  launch.rs                                   ShellExecuteExW sur une cible
  shell_icon.rs                               icône d'une cible à une taille, en PNG
  events/win_events.rs, events.rs             ShellEvent::WindowsChanged, regroupé
apps/berth/src-tauri/src/
  dock.rs, dock/{changes.rs, window.rs}       fenêtre `dock` : création, app bar, survol, plein écran
  dock/running.rs (+ tests)                   fenêtres → applications ouvertes → cœur ; icônes par id
  commands/dock.rs                            commandes du dock
  menu.rs, menu/opening.rs                    cible de menu : tuile ou icône du dock
apps/berth/src/
  views/dock/{DockWindow.tsx, DockItem.tsx, magnify.ts, useDockDrag.ts, dock.css}
  views/menu/{MenuWindow.tsx, DockMenu.tsx}
  views/settings/pages/Dock.tsx
tools/render/dock.cjs, tools/win-test/bt.ps1
docs/adr/0007-dock-window.md, docs/recette/lot-3.md
```

---

### Task 1: Réglages, schéma 3

**Files:**
- Create: `crates/berth-core/src/dock/mod.rs` (seulement `AppKey` et `DockEntry`)
- Modify: `crates/berth-core/src/settings/{schema.rs,migrate.rs}`, `crates/berth-core/src/lib.rs`

**Interfaces:**
- Produces:
```rust
pub const SETTINGS_VERSION: u32 = 3;
pub const DOCK_PCT_MIN: u16 = 75;  pub const DOCK_PCT_MAX: u16 = 150;
pub const DOCK_GAP_MIN: u16 = 4;   pub const DOCK_GAP_MAX: u16 = 24;
#[serde(transparent)] pub struct AppKey(pub String);
impl AppKey { pub fn exe(path: &str) -> AppKey; pub fn aumid(id: &str) -> AppKey }   // "exe:<minuscules>", "aumid:<minuscules>"
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DockEntry { App { key: AppKey, name: String, target: String }, Separator }
pub struct Settings { /* champs du lot 2 */ pub dock_pct: u16 /*100*/, pub dock_gap: u16 /*12*/, pub dock_magnify: bool /*true*/, pub dock: Vec<DockEntry> }
pub fn default_dock() -> Vec<DockEntry>;   // [App { exe:c:\windows\explorer.exe, "Explorateur de fichiers", "C:\\Windows\\explorer.exe" }]
```
`clamped()` borne aussi `dock_pct` et `dock_gap`. Migration : les documents v1 et v2 prennent les défauts du dock, `version` passe à 3. JSON : `dockPct`, `dockGap`, `dockMagnify`, `dock`.

- [ ] **Step 1: Tests**
```rust
#[test] fn settings_version_is_three();
#[test] fn defaults_have_a_dock_with_file_explorer();      // dock_pct 100, dock_gap 12, magnify, dock == default_dock()
#[test] fn dock_pct_and_gap_are_clamped();                 // 20 → 75, 400 → 150 ; gap 0 → 4, 99 → 24
#[test] fn v2_document_migrates_with_dock_defaults();      // {"version":2,"barPct":120} → version 3, bar_pct 120, dock == default_dock()
#[test] fn version_4_is_newer();
#[test] fn wire_format_names_dock_fields_in_camel_case();  // dock[0] == {"kind":"app","key":"exe:c:\\windows\\explorer.exe",…}, {"kind":"separator"}
#[test] fn app_key_is_lowercase();                         // AppKey::exe("C:\\X\\A.exe").0 == "exe:c:\\x\\a.exe"
```
Mettre à jour les tests v1/v2 existants (`settings_version_is_two`, `v1_file_loads_as_v2…` → v3).
- [ ] **Step 2: Voir échouer** — `tools/win/berth-win cargo test -p berth-core settings` → FAIL.
- [ ] **Step 3: Implémenter.**
- [ ] **Step 4: Relancer** → PASS.
- [ ] **Step 5: Commit** — `feat(core): settings schema 3 with dock fields and migration`

---

### Task 2: Modèle du dock (pur)

**Files:**
- Create: `crates/berth-core/src/dock/{entries.rs,view.rs}`, `crates/berth-core/src/core/{dock.rs,dock_tests.rs}`
- Modify: `crates/berth-core/src/dock/mod.rs`, `core/mod.rs`, `snapshot.rs`, `tests/fixtures/snapshot.json`, `packages/widgets/src/snapshot.ts`, `apps/berth/src/lib/snapshot.test.ts`

**Interfaces:**
- Consumes: tâche 1.
- Produces:
```rust
// dock (berth-core::dock)
pub struct RunningApp { pub key: AppKey, pub name: String, pub target: String, pub icon_id: Option<String>, pub windows: u32 }
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DockItemView {
    App { key: AppKey, name: String, icon_id: Option<String>, pinned: bool, running: bool, active: bool, separator_after: bool },
    Separator { removable: bool, after: Option<AppKey> },   // removable false : le séparateur automatique
}
pub struct DockView { pub items: Vec<DockItemView>, pub pct: u16, pub gap: u16, pub magnify: bool }
pub fn normalize(entries: Vec<DockEntry>) -> Vec<DockEntry>;   // pas de séparateur en tête, en queue, ni deux de suite ; pas de clé en double (la première reste)
pub fn dock_view(entries: &[DockEntry], running: &[RunningApp], active: Option<&AppKey>, icons: &dyn Fn(&AppKey) -> Option<String>) -> Vec<DockItemView>;
//   épinglées dans l'ordre (séparateurs utilisateur inclus), puis Separator{removable:false} si des ouvertes non épinglées suivent, puis ces ouvertes dans l'ordre de `running`
// Core
impl Core {
    pub fn set_running(&mut self, apps: Vec<RunningApp>);         // garde l'ordre de première apparition : une clé déjà connue garde sa place, une nouvelle va à la fin
    pub fn set_active_key(&mut self, key: Option<AppKey>);
    pub fn set_pinned_icon(&mut self, key: AppKey, icon_id: Option<String>);   // icône d'une épinglée qui ne tourne pas
    pub fn dock_pin(&mut self, key: &AppKey, pinned: bool) -> Result<(), Refusal>;   // épingler : il faut qu'elle tourne (nom, cible) ; ajoutée en fin
    pub fn dock_separator(&mut self, after: &AppKey, on: bool) -> Result<(), Refusal>;
    pub fn dock_move(&mut self, key: &AppKey, to: usize) -> Result<(), Refusal>;   // `to` : rang parmi les applications épinglées après retrait ; une ouverte non épinglée est épinglée à ce rang ; le séparateur après elle la suit
    pub fn dock_target(&self, key: &AppKey) -> Option<String>;
    pub fn set_dock_pct(&mut self, pct: u16);    // pas de 5 (arrondi au plus proche, moitié vers le haut), borné
    pub fn set_dock_gap(&mut self, gap: u16);    // borné 4..=24
    pub fn set_dock_magnify(&mut self, on: bool);
}
pub enum Refusal { /* lot 2 */ UnknownApp }   // serde "unknownApp"
// snapshot
pub struct SettingsView { /* … */ pub dock_pct: u16, pub dock_gap: u16, pub dock_magnify: bool }
pub struct Snapshot { /* … */ pub dock: DockView }
```
Les icônes : pour une application ouverte, celle de `RunningApp` ; pour une épinglée fermée, celle de `set_pinned_icon`. Le cœur garde ces dernières dans une table `AppKey → id`, hors réglages.

TS : `AppKey = string`, `DockItemView` (union `kind: "app" | "separator"`), `DockView`, nouveaux champs de `SettingsView` et `Snapshot.dock`. `Refusal` gagne `"unknownApp"` dans `lib/ipc.ts`.

- [ ] **Step 1: Tests (`dock/entries.rs`, `dock/view.rs`, `core/dock_tests.rs`)**
```rust
#[test] fn separators_are_normalized();                 // [Sep, A, Sep, Sep, B, Sep] → [A, Sep, B]
#[test] fn duplicate_keys_keep_the_first();
#[test] fn pinned_then_auto_separator_then_running();   // épinglées [A, Sep, B], ouvertes [B, C] → A, Sep(removable), B, Sep(auto), C
#[test] fn no_auto_separator_without_unpinned_running();
#[test] fn active_and_running_flags();                  // active C → C.active, B.running ; A ni l'un ni l'autre
#[test] fn a_closed_pinned_app_stays_without_a_dot();   // Review Focus 3
#[test] fn running_apps_keep_their_first_seen_order(); // set_running([C, D]) puis ([D, E, C]) → C, D, E ; puis ([E]) → E
#[test] fn pinning_a_running_app_appends_it();
#[test] fn pinning_an_unknown_app_is_refused();         // Refusal::UnknownApp
#[test] fn unpinning_removes_the_separator_after_it(); // [A, Sep, B] − A → [B]
#[test] fn move_reorders_and_carries_the_separator();  // [A, Sep, B, C], A → 2 → [B, C, A, Sep]… puis normalisé → [B, C, A]
#[test] fn moving_a_running_app_pins_it_there();
#[test] fn dock_pct_snaps_to_5_and_gap_is_clamped();   // 102 → 100, 103 → 105, 200 → 150 ; gap 2 → 4
#[test] fn pinned_icon_shows_while_closed();
```
Mettre à jour la fixture : un dock à deux épinglées, un séparateur, une ouverte non épinglée active ; le test `snapshot_fixture` et `lib/snapshot.test.ts` la lisent.
- [ ] **Step 2: Voir échouer** — `tools/win/berth-win cargo test -p berth-core dock` → FAIL.
- [ ] **Step 3: Implémenter.**
- [ ] **Step 4: Relancer** → PASS, ainsi que `pnpm -r test` (miroir TS).
- [ ] **Step 5: Commit** — `feat(core): dock entries, running apps and dock view`

---

### Task 3: Géométrie du dock (pur)

**Files:**
- Create: `crates/berth-core/src/dock/geometry.rs`
- Modify: `crates/berth-core/src/core/dock.rs`, `dock/mod.rs`

**Interfaces:**
- Produces:
```rust
pub const DOCK_ICON: f64 = 32.0; pub const DOCK_FLOAT: f64 = 10.0; pub const SHELL_EXTRA: f64 = 26.0;
pub const SHELL_PAD_X: f64 = 16.0; pub const SEPARATOR_W: f64 = 9.0;
pub fn icon_logical(dock_pct: u16) -> f64;                                  // 32 × pct / 100
pub fn shell_width(items: &[DockItemView], dock_pct: u16, gap: u16) -> f64; // 2×16 + Σ (icône | 9) + gap × (n − 1), logique
pub fn dock_reserve(monitor: &MonitorInfo, dock_pct: u16) -> Rect;          // bas des bornes, toute largeur, h = round((10 + icône + 26) × dpi)
pub fn dock_rect(monitor: &MonitorInfo, shell_w: f64, dock_pct: u16) -> Rect;   // centrée ; w = round((shell_w + 2 × round(1,1 × icône)) × dpi) ; h = réserve
pub fn hover_rect(monitor: &MonitorInfo, shell_w: f64, dock_pct: u16) -> Rect;  // dock_rect monté de round((0,62 × icône + 44) × dpi), même bas
pub struct DockPlacement { pub monitor: MonitorId, pub reserve: Rect, pub rect: Rect, pub hover_rect: Rect, pub visible: bool }
impl Core { pub fn dock_layout(&self) -> DockPlacement }   // écran principal ; visible = !(fullscreen_hides_bar && plein écran du principal)
```

- [ ] **Step 1: Tests**
```rust
#[test] fn reserve_is_85_px_at_125_percent();            // principal (0,0,3840,2160) → (0,2075,3840,85)
#[test] fn reserve_on_portrait_primary_at_150();          // (-2160,0,2160,3840), 1.5 → h 102, y 3738
#[test] fn dock_pct_scales_the_reserve();                 // 150 % : (10+48+26)×1,25 = 105 ; 75 % : (10+24+26)×1,25 = 75
#[test] fn dock_reserve_ignores_the_work_area();          // Review Focus 2
#[test] fn shell_width_counts_icons_separators_and_gaps(); // 3 icônes + 1 séparateur, gap 12, 100 % → 32 + 96 + 9 + 36 = 173
#[test] fn dock_rect_is_centred_with_magnify_room();      // 173 + 2×35 = 243 → ×1,25 = 304 ; x = (3840 − 304) / 2
#[test] fn hover_rect_rises_and_keeps_the_bottom();       // 100 % : +64 logiques → +80 px
#[test] fn fullscreen_primary_hides_the_dock();
```
- [ ] **Step 2: Voir échouer** → FAIL. **Step 3: Implémenter. Step 4: Relancer** → PASS.
- [ ] **Step 5: Commit** — `feat(core): dock geometry and placement`

---

### Task 4: App bar sur le bord bas

**Files:**
- Modify: `crates/berth-shell/src/appbar.rs`, `appbar/message.rs`, `appbar/tests.rs`, `crates/berth-shell/src/lib.rs`, `apps/berth/src-tauri/src/bar.rs` (appel de `register`), `crates/berth-shell/examples/probe/appbar.rs`

**Interfaces:**
- Produces:
```rust
pub enum Edge { Top, Bottom }   // ABE_TOP, ABE_BOTTOM
impl AppBar {
    pub fn register(window: WindowHandle, edge: Edge, on_notice: impl Fn(AppBarNotice) + 'static) -> io::Result<AppBar>;
    pub fn reserve(&self, rect: (i32,i32,i32,i32)) -> (i32,i32,i32,i32);   // QUERYPOS + SETPOS, ne déplace pas la fenêtre
    pub fn set_rect(&self, rect: …) -> …;                                   // reserve puis place la fenêtre (comportement du lot 2)
}
fn keep_thickness(rc: RECT, thickness: i32, edge: Edge) -> RECT;   // haut : bottom = top + t ; bas : top = bottom − t
```
Le module passe de « Top-edge app bars » à « app bars » ; la doc de `set_rect` reste. Source : <https://learn.microsoft.com/windows/win32/shell/application-desktop-toolbars#setting-the-appbar-size-and-position>.

- [ ] **Step 1: Tests** (`appbar/tests.rs`, purs) :
```rust
#[test] fn top_edge_keeps_the_top();
#[test] fn bottom_edge_keeps_the_bottom();  // QUERYPOS rend (0,2000,3840,2160), épaisseur 85 → (0,2075,3840,2160)
```
- [ ] **Step 2: FAIL. Step 3: Implémenter**, la barre passe `Edge::Top`. **Step 4:** `berth-win cargo test -p berth-shell appbar` → PASS ; `berth-win cargo build` → OK.
- [ ] **Step 5: Banc de la sonde** (sans lancer Berth) : `cargo run -p berth-shell --example probe -- appbar bottom 85` réserve 85 px en bas du principal ; `bt mon` donne la zone de travail [0,0 3840x2015] avec la barre native visible (60 px), puis l'état de référence après la sortie de la sonde. Consigner la mesure dans le compte rendu.
- [ ] **Step 6: Commit** — `feat(shell): app bars on the bottom edge, reserve without moving`

---

### Task 5: Fenêtres ouvertes, identité, icônes, lancement (coquille)

**Files:**
- Create: `crates/berth-shell/src/{task_windows.rs, task_windows/tests.rs, launch.rs, shell_icon.rs}`
- Modify: `crates/berth-shell/src/{events.rs, events/win_events.rs, image.rs, lib.rs}`, `Cargo.toml`, `examples/probe/main.rs` (+ `probe/dock.rs`)

**Interfaces:**
- Produces:
```rust
pub enum AppIdentity { Exe(String), Aumid(String) }   // chemin de l'exécutable (casse d'origine), ou AUMID
pub struct TaskWindow { pub window: WindowHandle, pub pid: u32, pub app: AppIdentity }
pub fn task_windows() -> Vec<TaskWindow>;   // ordre Z, du haut ; sans les fenêtres de ce processus
pub fn shows_in_taskbar(s: WindowTraits) -> bool;   // pur
pub struct WindowTraits { pub visible: bool, pub cloaked: bool, pub owned: bool, pub tool: bool, pub app_window: bool, pub no_activate: bool, pub titled: bool }
//   visible && !cloaked && titled && (app_window || (!owned && !tool && !no_activate))
pub fn launch(target: &str) -> io::Result<()>;          // ShellExecuteExW "open", SEE_MASK_NOASYNC absent, n'attend pas le processus
pub fn target_icon_png(target: &str, px: u32) -> Option<Vec<u8>>;   // IShellItemImageFactory::GetImage(SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK)
pub const DOCK_ICON_PX: u32 = 128;
// events
ShellEvent::WindowsChanged   // création, affichage, masquage, voilage, destruction d'une fenêtre de premier niveau ; regroupé : un événement 150 ms après le dernier
```
- L'AUMID se lit par `SHGetPropertyStoreForWindow` + `PKEY_AppUserModel_ID`. Pour `ApplicationFrameHost.exe`, la fenêtre cadre porte l'AUMID de l'application hébergée. Sans AUMID, la fenêtre est omise. Source : <https://learn.microsoft.com/windows/win32/api/shellapi/nf-shellapi-shgetpropertystoreforwindow>.
- Voilage : `DwmGetWindowAttribute(DWMWA_CLOAKED)`. Les fenêtres UWP suspendues et celles des autres bureaux virtuels sont voilées. Source : <https://learn.microsoft.com/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute>.
- `GetImage` rend un HBITMAP 32 bits ; vérifier sur la machine s'il est prémultiplié. `image.rs` gagne `bitmap_png(HBITMAP) -> Option<Vec<u8>>` en réutilisant `pixels`/`encode_png`.
- Les crochets WinEvent ajoutés : `EVENT_OBJECT_SHOW`, `EVENT_OBJECT_HIDE`, `EVENT_OBJECT_UNCLOAKED` (`EVENT_OBJECT_DESTROY` et `EVENT_OBJECT_CLOAKED` existent), filtrés sur `OBJID_WINDOW` / `CHILDID_SELF`. Le regroupement est un minuteur du fil de l'écouteur, comme `DisplaysChanged`.
- COM : comme `app_info`, rejoindre le MTA le temps de l'appel.

- [ ] **Step 1: Tests purs**
```rust
#[test] fn plain_top_level_window_shows();
#[test] fn tool_window_is_hidden_unless_app_window();
#[test] fn owned_dialog_is_hidden();
#[test] fn cloaked_or_untitled_window_is_hidden();
#[test] fn burst_is_coalesced();          // logique de regroupement extraite en fonction pure (comme `status/coalesce.rs`) : 5 notifications en 100 ms → 1 émission
#[test] fn unreadable_process_is_skipped();   // fonction pure qui assemble TaskWindow depuis (pid, Option<chemin>, Option<aumid>) : chemin absent → None ; frame host sans aumid → None
```
- [ ] **Step 2: FAIL. Step 3: Implémenter. Step 4:** `berth-win cargo test -p berth-shell` → PASS.
- [ ] **Step 5: Sonde** `probe dock` : liste `task_windows()` (pid, identité, titre). Elle écrit l'icône de l'Explorateur en PNG 128 px sous `%TEMP%\berth-lot3-test`, l'ouvre en image pour l'examiner, puis compare la liste à ce que montrait la barre native. Le compte rendu cite la sortie.
- [ ] **Step 6: Commit** — `feat(shell): taskbar windows, app identity, target icons and launch`

---

### Task 6: Fenêtre du dock (app)

**Files:**
- Create: `apps/berth/src-tauri/src/dock.rs`, `dock/{changes.rs, window.rs}`, `apps/berth/src-tauri/capabilities/dock.json`
- Modify: `app.rs` (`sync_and_publish_later` synchronise aussi le dock ; `observe` compare aussi `dock_layout`), `bar/session.rs` (`handles`, `reregister_all`, `close_all` incluent le dock), `main.rs`, `apps/berth/src/App.tsx` (vue `dock`, vide à cette tâche)

**Interfaces:**
- Consumes: `Core::dock_layout`, `DockPlacement` (tâche 3), `AppBar::register(…, Edge::Bottom, …)`, `AppBar::reserve` (tâche 4).
- Produces:
```rust
pub fn sync_dock(app: &AppHandle, placement: &DockPlacement);   // fil principal
pub fn set_hover(open: bool);                                   // fenêtre → hover_rect ou rect
pub fn handle() -> Option<WindowHandle>;                         // pour le marqueur et la session
// dock/changes.rs (pur)
pub enum DockChange { Create, Reserve(Rect), Place(Rect), Show, Hide }
pub fn dock_changes(previous: Option<&DockPlacement>, now: &DockPlacement, hovered: bool) -> Vec<DockChange>;
```
- La fenêtre : label `dock`, `index.html?view=dock`, possédée par la fenêtre cachée `owner` des barres. Elle est transparente, sans cadre ni ombre, toujours au-dessus, sans bouton de barre des tâches, avec `WS_EX_NOACTIVATE`, comme `bar/window.rs`. Fermer (Alt+F4) ne fait rien.
- Avis d'app bar : `PosChanged` → réserver de nouveau ; `FullscreenApp` → `observe_foreground`.
- Marqueur : `bar_windows_now` reçoit les barres et le dock.
- Explorateur redémarré : réenregistrer le dock avec les barres.

- [ ] **Step 1: Tests purs (`dock/changes.rs`)**
```rust
#[test] fn first_sync_creates_reserves_places_and_shows();
#[test] fn reserve_only_when_the_band_changes();     // Review Focus 2 : même réserve, largeur changée → Place seul
#[test] fn hidden_dock_keeps_its_reservation();      // visible → caché : Hide seul
#[test] fn hovered_dock_is_placed_on_the_hover_rect();
#[test] fn dock_window_is_in_the_marker();           // taskbar::marker_actions avec barres + dock → RemoveAppBars { windows: [bar…, dock] }
```
- [ ] **Step 2: FAIL. Step 3: Implémenter. Step 4:** `berth-win cargo test -p berth` → PASS ; `tools/check.sh` → OK.
- [ ] **Step 5: Banc** (feu vert de Nova). `berth-win run` :
  - `bt wins berth` montre `dock` au bas du principal, 85 px de haut ;
  - `bt mon` donne une zone de travail de [0,40 3840x2035] ;
  - agrandir la fenêtre de test de l'Explorateur : elle s'arrête au-dessus du dock ;
  - `berth-win stop` : la garde rend les deux réservations (`bt mon`), puis `--restore`, état de référence.
- [ ] **Step 6: Commit** — `feat(app): dock window as a bottom app bar`

---

### Task 7: Applications ouvertes, icônes et commandes du dock (app)

**Files:**
- Create: `apps/berth/src-tauri/src/dock/{running.rs, running/tests.rs}`, `apps/berth/src-tauri/src/commands/dock.rs`
- Modify: `app.rs` (`on_event` : `WindowsChanged` et `ForegroundChanged` → `running::refresh`), `commands/mod.rs`, `main.rs`, `apps/berth/src/lib/ipc.ts`

**Interfaces:**
- Consumes: `task_windows`, `app_info`, `target_icon_png`, `launch`, `activate`, `act` (tâche 5, lot 2) ; `Core::{set_running, set_active_key, set_pinned_icon, dock_*}` (tâche 2).
- Produces (commandes ; TS dans `intents`) :
```
dock_click(key, newInstance: bool)                 → lance, active ou réduit (Mes choix) ; Refusal::UnknownApp
dock_icon(id) -> Option<String>                     → data URL tant que l'id sert
dock_hover(open: bool)                              → dock::set_hover
dock_pin(key, pinned), dock_separator(key, on), dock_move(key, to)
dock_windows(key) -> Vec<AppWindowItem>             → ids frais, comme app_windows du lot 2
dock_activate_window(id)                            → ActivateRefusal::StaleWindow
dock_close(key)                                     → WM_CLOSE posté à chaque fenêtre de l'application
```
- `running::refresh(app)` tourne sur le fil de l'écouteur :
  1. lire `task_windows()` et grouper par `AppKey` ;
  2. pour une clé nouvelle seulement, lire `app_info` (nom) et l'icône de la cible, hors verrou ;
  3. donner au cœur `set_running` et `set_active_key`, la clé de la fenêtre au premier plan si elle est dans la liste ;
  4. publier si quelque chose a changé.
- Le cache d'icônes vit dans `running.rs` (id → data URL), comme `tray.rs`. Les icônes des épinglées fermées sont lues au démarrage et à l'épinglage.
- Une commande qui peut bloquer (lancement, activation) tourne hors du fil principal (`tauri::async_runtime::spawn_blocking`).

- [ ] **Step 1: Tests purs (`running/tests.rs`)**
```rust
#[test] fn windows_group_by_app_key();            // deux fenêtres de chrome.exe → une RunningApp, windows 2
#[test] fn exe_and_aumid_make_distinct_keys();
#[test] fn known_keys_are_not_read_again();       // une clé déjà connue ne redemande ni nom ni icône
#[test] fn click_decision();                      // pas de fenêtre → Launch ; fenêtres, pas active → Activate(plus haute) ; active → Minimize(premier plan) ; new_instance → Launch
```
- [ ] **Step 2: FAIL. Step 3: Implémenter. Step 4:** `berth-win cargo test` → PASS ; `tools/check.sh` → OK.
- [ ] **Step 5: Commit** — `feat(app): running apps, dock icons and dock commands`

---

### Task 8: Vue du dock

**Files:**
- Create: `apps/berth/src/views/dock/{DockWindow.tsx, DockItem.tsx, magnify.ts, magnify.test.ts, DockWindow.test.tsx, dock.css}`, `tools/render/dock.cjs`
- Modify: `apps/berth/src/App.tsx`, `apps/berth/src/views/dock/testing.tsx` (aide de test, sur le modèle de `views/bar/testing.tsx`)

**Interfaces:**
- Consumes: `Snapshot.dock`, `intents.dock*` (tâches 2, 7).
- Produces:
```ts
/** Icon size in logical px for item `index`, the pointer at `pointer` (in items), or the base size. */
export function magnifiedSize(index: number, pointer: number | null, base: number, magnify: boolean): number;
```
- Structure :
  - `<div role="toolbar" aria-label="Dock">` ancré en bas au centre, `padding-bottom: 10px` ;
  - la coque ;
  - un `button` par application : `aria-label` au nom, sans les mots « ouverte » ou « active » ; l'état va dans `aria-describedby`, avec « ouverte » ou « au premier plan » ;
  - un `button.sp` par séparateur retirable (`aria-label="Séparateur : cliquer pour le retirer"`) ; le séparateur automatique est un `span aria-hidden`.
- Survol :
  - `pointerenter` sur la coque appelle `dockHover(true)` ;
  - `pointermove` met à jour le pointeur en rangs, `(x − gauche) / largeur × n` comme la maquette ;
  - `pointerleave` remet la taille de base, puis appelle `dockHover(false)`.
- Clics :
  - gauche : `dockClick(key, shiftKey)` ;
  - milieu (`auxclick`, bouton 1) : `dockClick(key, true)` ;
  - droit : `openDockMenu` (tâche 9 ; à cette tâche, rien).
- Icône : `dockIcon(id)`, mémorisée par id. Sans icône : une tuile relief avec l'initiale.
- Clavier : comme dans « Mes choix ». Alt+← → arrive à la tâche 10.

- [ ] **Step 1: Tests**
```ts
test("magnifiedSize is the base size without a pointer or with magnify off");
test("the item under the pointer reaches 52 px at 100 %");      // magnifiedSize(2, 2.5, 32, true) === 52
test("neighbours fall off over 2.6 ranks");                      // index 5, pointer 2.5 → 32
test("renders pinned, the auto separator, then running apps");   // fixture
test("active app has the coral mark, running ones a dot");       // data-on, .dot
test("click sends dock_click; shift-click asks a new instance");
test("arrow keys move the focus along the toolbar");
test("a removable separator removes itself on click");
```
- [ ] **Step 2: FAIL** — `pnpm --filter berth test dock`. **Step 3: Implémenter** `dock.css` d'après la maquette (Global Constraints), `@media (prefers-reduced-motion: reduce)` sans transition, couleurs par jetons (sombre et clair).
- [ ] **Step 4: PASS**, puis `node tools/render/dock.cjs <dossier>` en sombre et en clair :
  - à 75, 100 et 150 % ;
  - survolé au milieu ;
  - avec un séparateur.
  Examiner chaque PNG et le comparer à la maquette.
- [ ] **Step 5: Banc** (feu vert de Nova) :
  - ouvrir l'Explorateur de test : son icône porte le trait corail ;
  - mettre une autre fenêtre devant : un point gris ;
  - cliquer l'icône (`bt click`) : la fenêtre revient ; recliquer : elle se réduit ;
  - survoler (`bt move`), puis `bt shot` de la loupe et du nom ;
  - remettre l'état de référence.
- [ ] **Step 6: Commit** — `feat(dock): dock view with magnification, marks and separators`

---

### Task 9: Menu du dock (dépend de la décision 3)

**Files:**
- Create: `apps/berth/src/views/menu/DockMenu.tsx`, `DockMenu.test.tsx`
- Modify: `apps/berth-tauri` `menu.rs`, `menu/opening.rs` (la cible devient `MenuTarget`), `commands/widgets.rs` → les commandes de menu passent dans `commands/menu.rs`, `views/menu/MenuWindow.tsx`, `lib/ipc.ts`, `views/dock/DockWindow.tsx`

**Interfaces:**
- Produces:
```rust
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum MenuTarget { Tile { id: InstanceId }, DockApp { key: AppKey }, DockBackground }
pub fn open(app: &AppHandle, target: MenuTarget);   // remplace open(app, id) ; show(app, drawn: MenuTarget)
```
TS : `openMenu(target: MenuTarget)`, `showMenu(target)` ; `MENU_EVENT` porte une `MenuTarget`. Le menu des tuiles ne change pas.

`DockMenu` (recommandation A), de haut en bas :
1. en-tête : nom de l'application ;
2. ses fenêtres (`dockWindows`), la courante marquée ;
3. « Nouvelle fenêtre » ;
4. « Ajouter un séparateur après » ou « Retirer le séparateur » ;
5. « Garder dans le dock » ou « Désépingler du dock » ;
6. « Fermer » si elle a des fenêtres.

Sur le fond : « Réglages du dock… » → `openSettings("dock")`. Si le propriétaire choisit B ou C, retirer les lignes en trop ; la structure reste.

- [ ] **Step 1: Tests**
```ts
test("dock menu lists the app's windows and its actions");
test("a running unpinned app offers Garder dans le dock, a pinned one Désépingler du dock");
test("Fermer only when the app has windows");
test("the background menu opens the Dock settings page");
test("tile menu still shows its six rows");     // non-régression
```
Rust : `menu_target_round_trips_in_json`.
- [ ] **Step 2: FAIL. Step 3: Implémenter. Step 4: PASS**, `tools/check.sh` ; rendu du menu ouvert.
- [ ] **Step 5: Banc** : `bt rclick` sur l'icône de l'Explorateur de test, capture ; « Ajouter un séparateur après » ; le séparateur apparaît ; un clic le retire.
- [ ] **Step 6: Commit** — `feat(dock): context menu for dock icons`

---

### Task 10: Réordonner par glisser (dépend de la décision 1)

**Files:**
- Create: `apps/berth/src/views/dock/useDockDrag.ts`, `useDockDrag.test.ts`
- Modify: `DockWindow.tsx`, `DockItem.tsx`, `dock.css`

**Interfaces:**
- Consumes: `intents.dockMove(key, to)` (tâche 7).
- Produces: `useDockDrag(items) → { dragging: AppKey | null, slot: number | null, handlers }`.
  - Un glisser commence après 4 px de mouvement, bouton gauche tenu ; en dessous, c'est un clic.
  - Les voisines s'écartent d'une place (transition 150 ms, aucune en mouvement réduit). La loupe est suspendue pendant le geste.
  - Le lâcher appelle `dockMove(key, slot)`. Échap ou la perte du pointeur annule.
  - Une ouverte non épinglée lâchée parmi les épinglées est épinglée.
  - Alt+← → déplace l'icône ciblée d'un rang.

- [ ] **Step 1: Tests**
```ts
test("a move under 4 px is a click");
test("dragging past a neighbour opens the slot before or after it");
test("dropping sends dock_move with the slot among pinned apps");
test("Escape cancels and sends nothing");
test("Alt+ArrowLeft moves the focused pinned app one rank");
```
- [ ] **Step 2: FAIL. Step 3: Implémenter. Step 4: PASS**, rendu mi-geste.
- [ ] **Step 5: Banc** : `bt dragshot` d'une épinglée vers l'autre bout ; l'ordre est enregistré (relire `settings.json` du banc, `%APPDATA%\Berth-dev`).
- [ ] **Step 6: Commit** — `feat(dock): reorder icons by drag`

---

### Task 11: Page « Dock » des réglages

**Files:**
- Create: `apps/berth/src/views/settings/pages/Dock.tsx`, `Dock.test.tsx`
- Modify: `Sidebar.tsx` (entrée « Dock », icône `M3 5h18v14H3zM7 15h10`, après « Barre du haut »), `SettingsWindow.tsx`, `lib/ipc.ts` (`SettingsPage` gagne `"dock"`), `pages/Windows.tsx` (libellé « Masquer la barre et le dock en plein écran »), `pages/Appearance.tsx` (une ligne : « Le dock reste opaque pour l'instant. »), `apps/berth/src-tauri/src/windows.rs` (`SettingsPage::Dock`), `commands/dock.rs` (`set_dock_pct`, `set_dock_gap`, `set_dock_magnify`), `tools/render/settings.cjs`

**Interfaces:**
- Consumes: `Core::set_dock_*` (tâche 2).
- Page :
  - titre « Dock », sous-titre « Taille, espacement et loupe. » ;
  - groupe 1 : `Range` « Taille », 75–150 pas de 5, en % ; `Range` « Espacement », 4–24, en px ;
  - groupe 2 : `Switch` « Loupe au survol », « Les icônes grossissent sous le pointeur. ».

- [ ] **Step 1: Tests**
```ts
test("Dock page shows size, spacing and magnification from the snapshot");
test("committing a range sends set_dock_pct / set_dock_gap");
test("the magnification switch sends set_dock_magnify");
test("sidebar lists Dock after Barre du haut");
test("Windows page names the bar and the dock");
```
- [ ] **Step 2: FAIL. Step 3: Implémenter. Step 4: PASS**, `tools/check.sh` ; rendu de la page en sombre et en clair.
- [ ] **Step 5: Commit** — `feat(settings): dock page`

---

### Task 11b: Surfaces du dock (plaque de verre)

**Files:**
- Create: `crates/berth-shell/src/plate.rs` (fenêtre native vide : popup possédée, `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT`, sans clic ni focus), `apps/berth/src-tauri/src/dock/glass.rs`, `apps/berth/src/views/dock/useShellRect.ts`, tests
- Modify: `dock.rs`, `dock/changes.rs` (la plaque suit Show/Hide/Place), `commands/dock.rs` (`dock_shell(rect)`), `capabilities/dock.json`, `lib/ipc.ts`, `views/dock/{DockWindow.tsx, dock.css}`, `tools/render/dock.cjs`, ADR 0007

**Interfaces:**
- Consumes: `surface::wear(handle, Some(Corners::Round), theme)` and `glass_change` (lot 2, `bar/glass.rs`) ; `useRootSurface`, `glassRadius` et les classes de `lib/surface.ts` ; `Snapshot.surface`.
- Produces: `dock_shell(rect: {x, y, width, height})`, en px logiques dans la fenêtre du dock. La vue l'envoie à chaque changement de la coque : repos, loupe, glisser. Au plus un envoi par image (`requestAnimationFrame`), rien quand le rectangle ne change pas.
- La plaque :
  - n'existe que sous translucide ou verre liquide ;
  - se place juste sous la fenêtre du dock dans l'ordre Z, au rectangle physique de la coque ;
  - se cache et se montre avec le dock (plein écran) ;
  - est retirée au passage en opaque et à la sortie.
- Sous verre, la coque :
  - a un fond transparent, avec la teinte, le reflet et le liseré des jetons de la barre (R19, R20 du lot 2) ;
  - a un rayon de 8 px logiques, égal aux coins DWM ;
  - garde la pilule de rayon 22 et l'ombre seulement en opaque.
  L'acrylique n'est mis que quand DWM l'accepte (même règle que `BarWindow::dress`) ; sinon la coque reste opaque.

- [ ] **Step 1: Tests**
  - Rust (purs) :
    - `plate_follows_the_surface` : opaque → aucune plaque ; translucide → plaque ;
    - `plate_hides_and_shows_with_the_dock` ;
    - `shell_rect_maps_to_physical_px` : logique × échelle + origine de la fenêtre du dock.
  - TS :
    - `the shell reports its rect once per frame and only on change` ;
    - `glass surfaces give the shell radius 8 and no pill shadow` ;
    - `opaque keeps the 22 px pill`.
- [ ] **Step 2: FAIL. Step 3: Implémenter. Step 4: PASS**, `tools/check.sh`. Rendus : 3 surfaces × sombre/clair, au repos et survolé ; vérifier le contraste du texte du nom (4,5:1).
- [ ] **Step 5: Banc** (créneau du propriétaire), 125 % et 150 % :
  - la plaque colle à la coque au repos, pendant la loupe et pendant un glisser ;
  - aucun clic n'est pris par la plaque ;
  - plein écran : la plaque se cache avec le dock ;
  - passer d'une surface à l'autre à chaud.
- [ ] **Step 6: Commit** — `feat(dock): glass plate behind the dock under glass surfaces`

---

### Task 12: ADR, README, spec

**Files:**
- Create: `docs/adr/0007-dock-window.md`
- Modify: `crates/berth-core/README.md`, `crates/berth-shell/README.md`, `apps/berth/README.md`, `docs/superpowers/specs/2026-12-06-berth-shell-design.md` (point ouvert 5 tranché, « Faits techniques » du lot 3 après la recette)

L'ADR 0007 :
- contexte : une fenêtre transparente prend les clics sur ses pixels transparents ;
- décision :
  - une fenêtre `dock` sur l'écran principal, plus étroite que la bande réservée ;
  - elle monte au survol ;
  - le dock est une app bar du bas, inscrite au marqueur ;
  - le dock suit Surfaces avec une plaque de verre (décision du propriétaire, 2026-12-07) ;
- conséquences : la loupe dépend de l'aller-retour `dock_hover` ; le banc mesure la plaque (tâche 13).

- [ ] **Step 1:** écrire. **Step 2:** `cargo doc` et TypeDoc sans avertissement (`berth-win cargo doc --no-deps`). **Step 3: Commit** — `docs: dock ADR and READMEs`

---

### Task 13: Recette du lot 3

**Files:**
- Create: `docs/recette/lot-3.md`, `docs/recette/captures/lot-3/*`
- Modify: `tools/win-test/bt.ps1` (au besoin : `minimize <hwnd>`, `explorer <dossier>` qui ouvre une fenêtre de test et rend son handle)

Avant : feu vert de Nova, prévenir le propriétaire (souris et clavier bougent seuls). Le format est celui de `docs/recette/lot-1.md` : scénario, attendu, observé, capture. Il dit aussi ce qui n'a pas été mesuré.

| # | Scénario | Attendu |
|---|---|---|
| 1 | Démarrage | dock centré à 10 px du bas, 85 px réservés ; `bt mon` : principal work [0,40 3840x2035], portrait inchangé hors barre |
| 2 | Agrandir la fenêtre de test | elle s'arrête au-dessus du dock |
| 3 | Ouvrir, mettre derrière, fermer la fenêtre de test | icône avec trait, puis point, puis disparition (ou reste sans point si épinglée) |
| 4 | Clic, clic sur l'active, Maj+clic | activation, réduction, nouvelle fenêtre |
| 5 | Survol | loupe à ~52 px × échelle, nom au-dessus, fenêtre remontée puis redescendue (`bt wins`) |
| 6 | Menu, séparateur, épingler / désépingler | conformes à la décision 3 |
| 7 | Glisser | ordre enregistré |
| 8 | Réglages : 75 / 150 %, espacement 4 / 24, loupe coupée | dock et réserve suivent |
| 9 | F11 dans la fenêtre de test | dock masqué, revient à la sortie |
| 10 | Win+D | le dock reste au-dessus |
| 11 | Processus tué (`taskkill`) | la garde rend les deux réservations et la barre native ; `--restore` ; état de référence |
| 12 | Mode clair, mouvement réduit | rendu clair ; pas de transition (si le réglage Windows n'est pas changé, dire « non mesuré » : c'est un réglage du propriétaire) |

Non mesuré sans accord : redémarrage de l'Explorateur (demander par `ledge task`), changement d'échelle.

- [ ] **Step 1:** exécuter chaque scénario, capturer, remettre l'état de référence.
- [ ] **Step 2:** écrire la recette et la section « Faits techniques » de la spec.
- [ ] **Step 3: Commit** — `docs(recette): lot 3 dock`
- [ ] **Step 4:** prévenir Nova (SendMessage « Nova ») que le lot 3 est prêt pour la relecture. Ni push ni merge.
