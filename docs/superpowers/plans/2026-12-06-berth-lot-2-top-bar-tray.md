# Berth lot 2 — barre du haut, zone de notification, barre native — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** une barre de 32 px en haut de chaque écran, qui réserve sa place à l'échelle de l'écran. À gauche, le menu Berth, l'application active et ses menus ; à droite, la zone de notification, le volume, le réseau, la batterie, la date et l'heure. La barre des tâches de Windows est masquée tant que Berth tourne et toujours rendue ensuite. La barre s'efface devant le plein écran.

**Architecture:** le patron du lot 1 continue. `berth-core` (pur) calcule la géométrie des barres, retient l'écran en plein écran, garde la zone de notification et l'état du système, et publie le tout dans l'instantané. `berth-shell` porte tout le Win32 : app bars (`SHAppBarMessage`), barre native, fenêtre espionne de classe `Shell_TrayWnd`, sources d'état, actions de fenêtre et de session. L'application ouvre une fenêtre web de barre par écran et branche les deux crates. Les vues React rendent l'instantané et renvoient des intentions.

**Tech Stack:** celle du lot 1 (Rust 2021, Tauri 2.12, `windows` 0.62, React 19, TypeScript strict, Vitest 4). Fonctions du crate `windows` ajoutées : `Win32_UI_Shell`, `Win32_System_DataExchange`, `Win32_Media_Audio`, `Win32_Media_Audio_Endpoints`, `Win32_System_Power`, `Win32_System_Shutdown`, `Win32_Security`, `Win32_Storage_FileSystem`, `Networking_Connectivity`.

**Spec:** `docs/superpowers/specs/2026-12-06-berth-shell-design.md` : « Barre du haut », « Zone de notification (validée) », « Fenêtres » (plein écran), « Tailles en pourcentage », « À éviter absolument », « Faits techniques », « Lots ». Consignes de code : `CLAUDE.md`. Maquettes validées : `docs/mockups/berth-proto.dc.html` (sombre) et `berth-proto-clair.dc.html` (clair). Elles contiennent la barre, la liste des icônes masquées, les menus Berth et Application, et les pages « Barre du haut » et « Fenêtres » des réglages. Plan précédent : `docs/superpowers/plans/2026-12-06-berth-lot-1-core-widgets.md`.

## Décisions du propriétaire

Quatre questions ont été posées au propriétaire. Le 2026-12-06, il a retenu chaque recommandation (« Tout comme recommandé ») et validé le plan.

1. **Redémarrage de l'Explorateur** (point ouvert 4 de la spec). A : reprise silencieuse. Berth remasque la nouvelle barre native, réenregistre ses app bars, reprend la fenêtre espionne et recueille de nouveau les icônes ; les tuiles restent. B : Berth rend la main (barre native visible) et s'arrête. C : comme A, plus une notification « L'Explorateur a redémarré ». **Décidé : A** (tâche 11).
2. **Le bouton « Fenêtre »**. Dans la maquette, il ouvre le même menu que le nom de l'application. A : garder ce double accès. B : le nom ouvre le menu maison de la spec (Réduire … Quitter), et « Fenêtre » liste les fenêtres ouvertes de l'application pour passer de l'une à l'autre, comme sur macOS. **Décidé : B** (tâches 7 et 13).
3. **Le bouton « Aide »**. Il est inerte dans la maquette, et la spec n'en dit rien. A : un menu d'une ligne, « Aide de <application> », qui envoie F1 à l'application. B : retirer « Aide ». C : le laisser inerte. **Décidé : A** (tâches 7 et 13).
4. **« Réglages… » et « Quitter Berth » dans le clic droit des tuiles**. La spec dit qu'ils y donnent accès « tant que la barre du haut n'existe pas ». A : les garder ; ils font partie des six entrées décidées par le propriétaire et figurent dans `CLAUDE.md`. B : les retirer, puisque le menu Berth les porte désormais. **Décidé : A** (tâche 15). Le menu des tuiles ne change pas ; « Quitter Berth » y rend maintenant aussi la barre native.

## Mes choix (points mineurs tranchés par le rédacteur)

- La barre est identique sur chaque écran : même application active (celle du premier plan, comme sur macOS) et même zone de notification. La liste des icônes s'ouvre sur l'écran du clic.
- Dans le menu Berth, « Rechercher » (lot 5) et « Changer de fenêtre » (sélecteur sans lot) restent absents tant que la fonction n'existe pas. On n'affiche pas d'entrée morte.
- Au lot 2, un clic sur le groupe volume / réseau / batterie ouvre les Paramètres rapides de Windows (Win+A). Si le banc montre qu'ils ne s'ouvrent pas quand la barre native est masquée (rien ne l'établit, tâche 12), le clic ouvre la page Son des Paramètres (`ms-settings:sound`). Le lot 4 remplace ce comportement par le centre de contrôle.
- La date et l'heure ne sont pas un bouton (c'est un `span` dans la maquette) : un clic ne fait rien.
- Sans batterie système (`BatteryFlag` 128, cas de la machine du propriétaire), le pictogramme de batterie est omis. Le réseau a trois dessins : câble (celui de la maquette), Wi-Fi à barres, hors ligne. Le volume a trois dessins : coupé, faible, fort. Une onde vient de la maquette de la barre, la seconde de celle du centre de contrôle.
- Une icône de notification nouvelle arrive masquée, comme sous Windows 11. Les épinglées gardent l'ordre de leur épinglage ; réordonner par glisser reste le point ouvert 5.
- Pendant un glisser, c'est la zone d'arrivée qui se cerne de pointillés corail : la barre quand on glisse depuis la liste, la liste et le chevron quand on glisse depuis la barre. La maquette cerne toujours la zone de la barre ; la spec dit « la zone cible ».
- Clavier dans la zone de notification : Entrée ou Espace transmet un clic gauche, Maj+F10 ou la touche Menu un clic droit. Alt+↑ épingle une ligne de la liste, Alt+↓ masque une icône de la barre. Sans cela, la zone ne serait utilisable qu'à la souris.
- Le réglage de plein écran va sur une page « Fenêtres », comme dans la maquette. Au lot 2, cette page ne porte que ce réglage. Libellé : « Masquer la barre en plein écran ». La maquette dit « la barre et le dock » ; le dock n'existe qu'au lot 3, qui rendra le libellé de la maquette.
- Les menus de la barre ne grandissent pas avec la taille de la barre. Seule leur position suit, comme dans la maquette (`panelTop = round(32 × pct / 100) + 6`).
- « Redémarrer… » et « Éteindre… » demandent une confirmation native avant d'agir. « Vider la Corbeille… » passe par la confirmation de Windows et se grise quand la Corbeille est vide.
- Une application UWP hébergée par `ApplicationFrameHost.exe` est nommée par le titre de sa fenêtre.
- Une icône de notification est identifiée par son `guidItem` quand elle en a un, sinon par le chemin de l'exécutable, en minuscules, suivi de son `uID`. C'est ce qui est enregistré pour l'épinglage.

## Dépendances

Le lot 2 démarre **après la fusion du lot 1** dans `main`, sur une branche `feat/lot-2` tirée de `main`. Interfaces du lot 1 consommées :

| Interface | Où | Usage au lot 2 |
|---|---|---|
| `Settings`, `migrate`, `load`/`save`, `SETTINGS_VERSION` | `berth-core::settings` (tâche 3) | passage au schéma 2 (tâche 1) |
| `Core`, `Refusal`, `MonitorInfo`, `resolve`, `primary_of` | `berth-core::core`, `layout` (tâche 4) | nouvelles intentions, champ `bounds` |
| `Snapshot`, `SettingsView`, fixture `tests/fixtures/snapshot.json`, miroir `packages/widgets/src/snapshot.ts` | tâches 4 et 8 | champs `bar` et réglages de barre |
| `Shared`, `intent`, `sync_and_publish_later`, règle du verrou | `apps/berth/src-tauri/src/app.rs` (tâche 7) | toutes les intentions de barre |
| `EventListener`, `ShellEvent`, `monitors()`, `Monitor`, `foreground_event`, `covers` | `berth-shell` (tâche 5) | premier plan, plein écran, Explorateur |
| `WindowHandle`, `place`, `set_layer`, `show` | `berth-shell::desktop_layer` (tâche 6) | placement des fenêtres de barre |
| encodage PNG par WIC | `berth-shell::media::art` (tâche 11) | images des icônes, sorti dans `image.rs` |
| fenêtre `menu`, `ContextMenu`, styles `.berth-mi` | tâche 12 (fait, 99f5b69) | style des menus de la barre ; menu des tuiles inchangé |
| `windows::open_settings`, `SettingsPage`, `SettingsWindow`, `Sidebar`, `controls/{Switch,Range,Group}` | tâche 13 | pages « Barre du haut » et « Fenêtres » |
| `guard.rs` : `RestoreAction`, `write_marker`, `clear_marker`, `pending_marker`, `spawn_guard`, `run_guard`, mode `--guard`, `berth.log` | tâche 14 | restauration de la barre native |
| `AVAILABLE_SURFACES`, classes de surface de `berth.css` | tâche 15 | la barre suit la surface choisie |
| `tools/render/shot.cjs`, recette `docs/recette/lot-1.md` | tâches 8 et 16 | rendus réels, recette du lot 2 |

Ce que je suppose des tâches 13 à 16, d'après le texte du plan du lot 1 (elles ne sont pas faites au moment d'écrire) :

- **13.** `SettingsPage` (Rust, `windows.rs`) et le type TS `SettingsPage` (`lib/ipc.ts`) énumèrent les pages. `Sidebar` les liste dans l'ordre d'un tableau. `Range` prend `min`, `max`, `step`, `value`, `onChange` et un libellé ; `Switch` prend `checked`, `onChange`, un libellé et une description.
- **14.** `RestoreAction` est un enum sérialisable vide, à compléter. `run_guard` applique les actions du marqueur dans l'ordre. La sortie propre (`quit`, fin de session) applique les actions puis efface le marqueur. Au démarrage, un marqueur trouvé est appliqué puis effacé, avant d'écrire le nouveau.
- **15.** Si le propriétaire n'a validé que l'opaque, `AVAILABLE_SURFACES = ['opaque']` ; la barre lit la même constante et les mêmes jetons.
- **16.** `docs/recette/lot-1.md` existe et sert de modèle au tableau scénario / attendu / observé / capture.

Si le code fusionné diffère de ces suppositions (noms, signatures), la tâche concernée suit le code fusionné et le compte rendu le dit.

## Global Constraints

- Code, identifiants et commentaires de documentation en anglais ; textes affichés en français, sans vouvoiement (infinitifs et noms : « Quitter Berth », « Vider la Corbeille… »).
- Tout `unsafe` et tout appel Win32 ou WinRT dans `crates/berth-shell`. `berth-core` ne dépend ni de `windows` ni de `tauri`.
- Une commande Tauri : valider, appeler le cœur ou la coquille, renvoyer. Pas de logique.
- Un fichier, un rôle ; au-delà d'environ 300 lignes il se découpe (`commands.rs` passe en dossier à la tâche 12).
- `#![warn(missing_docs)]`, `//!` en tête de module, `///` et TSDoc sur tout symbole public, sections `# Errors` / `# Panics` / `# Safety`. Chaque contrainte de Windows est commentée avec sa source. Aucun `TODO` sans ticket.
- Jamais de `SetWindowRgn`. Les fenêtres de tuiles restent des fenêtres ordinaires en bas de pile.
- Pixels physiques partout côté Rust : la barre fait `round(32 × échelle de l'écran × bar_pct / 100)` px de haut. Écran principal 3840 × 2160 à 125 % → 40 px ; écran portrait 2160 × 3840 à 150 %, à x = −2160 → 48 px.
- Taille de barre de 75 à 150 %, par pas de 5 ; l'espace réservé suit.
- **Windows ne reste jamais sans barre des tâches** : barre native rendue à la sortie, au plantage (processus de garde) et au démarrage suivant. Ce comportement n'est pas réglable.
- Verrou du cœur : aucun détenteur du verrou n'attend le thread principal ni un autre processus, et le verrou n'est jamais tenu pendant un `await`. Un appel vers une autre application (Explorateur, application d'une icône) n'attend jamais sans délai : `SendMessageTimeoutW` avec `SMTO_ABORTIFHUNG`, ou `SendNotifyMessageW` / `PostMessageW`.
- Une fenêtre web par élément et par écran : une fenêtre `bar-<n>` par écran.
- Barre, d'après la maquette : hauteur 32, marge 0 8, filet bas 1 px `--at-line2`, boutons `.bb` de 24 px de haut (marge 0 8, rayon 8, écart 6, survol relief), écart de 2 entre boutons. Panneaux : fond `panelBg`, rayon 12, marge 6 (menus) ou 4 (liste), ombre `0 20px 40px -12px rgba(0,0,0,0.7)`, lignes `.mi` de 30 px (28 dans la liste).
- Palette, police et jetons : ceux du lot 1 (`tokens.css`, `berth.css`), sombre et clair selon `prefers-color-scheme`.
- Avant tout commit : `tools/check.sh`.
- Tout comportement Windows a son scénario de banc (`tools/win-test/bt`). Prévenir le propriétaire avant de lancer un banc, puis remettre ses fenêtres dans leur état. Arrêt : `berth-win stop` puis `berth.exe --restore`. Redémarrer l'Explorateur demande l'accord du propriétaire. On ne déclenche jamais réellement le verrouillage, la veille, le redémarrage ni l'extinction.
- Consulter la documentation à jour (Context7, Microsoft Learn) de Tauri 2, du crate `windows` et de chaque API Win32 avant usage. Les projets cités (ManagedShell, YASB, Seelen UI, Zebar) se lisent pour la technique ; on n'en copie pas de code (licences, et règle 10 de `CLAUDE.md`).
- Commits en anglais, style conventionnel, terminés par `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Pas de push.

## Review Focus

1. **Berth tué, planté ou fermé pendant que la barre native est masquée** : la barre native revient avec l'état de masquage automatique que l'utilisateur avait, et l'espace des barres de Berth est libéré (une fenêtre agrandie remonte en haut). Tests : tâche 5 (`restore_actions_round_trip`), tâche 11 (banc du processus tué, puis démarrage suivant).
2. **Notre propre diffusion `TaskbarCreated` prise pour un redémarrage de l'Explorateur** : sans garde, Berth réenregistre, rediffuse et tourne en boucle. Un redémarrage n'est reconnu que si la fenêtre `Shell_TrayWnd` de l'Explorateur (pas la nôtre) a changé. Test : tâche 9 (`same_explorer_tray_is_not_a_restart`).
3. **Boucle d'écrans** : réserver l'espace change la zone de travail, ce qui produit `DisplaysChanged`, ce qui replace la barre. La géométrie dépend des bornes de l'écran, pas de sa zone de travail, et `ABM_SETPOS` n'est rappelé que si le rectangle voulu a changé. Tests : tâche 2 (`bar_rect_ignores_the_work_area`), tâche 10 (`appbar_is_set_only_when_the_rect_changes`).
4. **Application figée** : une application qui ne répond plus (icône de notification, premier plan) ne gèle ni la barre ni le fil de la fenêtre espionne. Aucun message vers elle n'attend sans délai, et l'icône d'application est lue sur l'exécutable, pas par `WM_GETICON`. Test : tâche 6 (`forward_never_waits_more_than_the_timeout`), tâche 7 (`app_info_reads_the_exe_not_the_window`).
5. **Plein écran sur un écran, focus sur l'autre** : la barre de l'écran en plein écran reste masquée, celle de l'autre écran reste visible. La barre revient quand la fenêtre sort du plein écran, se réduit ou se ferme. Test : tâche 2 (`fullscreen_survives_focus_on_another_monitor`, `closing_the_fullscreen_window_shows_the_bar`).

---

## Structure des fichiers

```
crates/berth-core/src/
  settings/schema.rs, settings/migrate.rs     schéma 2 (bar_pct, fullscreen_hides_bar, tray_pinned), migration 1 → 2
  layout/resolve.rs                           MonitorInfo gagne `bounds`
  bar/mod.rs                                   types publics de la barre
  bar/geometry.rs                              hauteur, rectangle réservé, rectangle avec panneau ouvert
  bar/fullscreen.rs                            quel écran est en plein écran
  bar/tray.rs                                  clé stable, icônes présentes, épinglées / masquées
  bar/status.rs                                volume, réseau, batterie (vues)
  core/bar.rs                                  intentions et vue de barre de Core
  snapshot.rs                                  champ `bar`, réglages de barre
crates/berth-shell/src/
  appbar.rs                                    SHAppBarMessage derrière une interface sûre, sous-classement de la fenêtre
  taskbar.rs                                   masquer / remasquer / rendre Shell_TrayWnd et Shell_SecondaryTrayWnd
  tray/{mod.rs, spy.rs, data.rs, click.rs}     fenêtre espionne, lecture de NOTIFYICONDATA, clics transmis
  image.rs                                     HICON → PNG ; encodage PNG commun (sorti de media/art.rs)
  app_info.rs                                  nom et icône de l'application d'une fenêtre
  window_actions.rs                            réduire, agrandir, plein écran, ancrer, fermer, quitter, fenêtres d'une application
  session.rs                                   Corbeille, verrouiller, veille, redémarrer, éteindre, confirmation
  status/{mod.rs, audio.rs, network.rs, power.rs}   sources d'état et leurs notifications
  fullscreen.rs                                observation d'une fenêtre (couvre-t-elle un écran ?), crochets
  explorer.rs                                  fenêtre Shell_TrayWnd de l'Explorateur, détection de redémarrage
  events.rs, foreground.rs                     ForegroundChanged porte la fenêtre ; nouveaux événements
apps/berth/src-tauri/src/
  bar.rs                                       fenêtres de barre : création, placement, app bar, panneau ouvert
  taskbar.rs                                   cycle de vie de la barre native et actions de garde
  tray.rs                                      icônes → cœur, images par identifiant, clics
  foreground.rs                                dernière fenêtre étrangère au premier plan, application active
  status.rs                                    sources d'état → cœur
  commands/{mod.rs, widgets.rs, bar.rs, tray.rs, session.rs}
apps/berth/src/
  views/bar/{BarWindow.tsx, LeftMenus.tsx, Status.tsx, Clock.tsx, icons.tsx, bar.css}
  views/bar/menus/{BerthMenu.tsx, AppMenu.tsx, WindowMenu.tsx, HelpMenu.tsx, Popup.tsx}
  views/bar/tray/{Tray.tsx, TrayList.tsx, useTrayDrag.ts, TrayIcon.tsx}
  views/settings/pages/{TopBar.tsx, Windows.tsx}
tools/win-test/bt.ps1                          commandes mon, taskbars, watchbar, maximize, close
docs/adr/0005-top-bar-appbars-and-native-taskbar.md, docs/adr/0006-tray-spy-window.md
```

---

### Task 1: Réglages, schéma 2

**Files:**
- Create: `crates/berth-core/src/settings/migrate.rs` (y déplacer `migrate`), `crates/berth-core/src/bar/{mod.rs,tray.rs}` (seulement `TrayKey`)
- Modify: `crates/berth-core/src/settings/{schema.rs,mod.rs,store.rs}`, `crates/berth-core/src/lib.rs`

**Interfaces:**
- Consumes: `Settings`, `migrate`, `load`, `save` (lot 1, tâche 3).
- Produces:
```rust
pub const SETTINGS_VERSION: u32 = 2;
pub const BAR_PCT_MIN: u16 = 75;
pub const BAR_PCT_MAX: u16 = 150;
pub struct Settings {
    /* champs du lot 1 inchangés */
    pub bar_pct: u16,                 // 100, borné 75..=150 par clamped()
    pub fullscreen_hides_bar: bool,   // true
    pub tray_pinned: Vec<TrayKey>,    // vide ; ordre = ordre dans la barre
}
pub fn migrate(value: serde_json::Value, from: u32) -> Result<Settings, SettingsError>;   // 1 et 2
```
Cette tâche crée `berth-core::bar::tray::TrayKey` comme `pub struct TrayKey(pub String)` transparent en serde ; la tâche 2 y ajoute son constructeur.

Migration 1 → 2 : le document v1 est lu tel quel ; les trois champs absents prennent leur défaut ; `version` passe à 2. `load` d'un fichier v1 rend `Loaded` avec `version == 2`, sans réécrire le fichier ; la prochaine intention l'enregistre en v2. JSON : `barPct`, `fullscreenHidesBar`, `trayPinned`.

- [ ] **Step 1: Tests**

```rust
#[test] fn settings_version_is_two();                      // remplace settings_version_is_one
#[test] fn defaults_have_bar_at_100_and_fullscreen_hiding();
#[test] fn bar_pct_is_clamped();                           // 20 → 75, 400 → 150
#[test] fn v1_document_migrates_with_bar_defaults();       // {"version":1,"widgetPct":120} → version 2, widget_pct 120, bar_pct 100, fullscreen_hides_bar true, tray_pinned []
#[test] fn v1_file_loads_as_v2_without_being_rewritten();  // contenu du fichier identique après load
#[test] fn version_3_is_newer();                           // {"version":3} → Newer { found: 3 }
#[test] fn wire_format_names_bar_fields_in_camel_case();   // barPct, fullscreenHidesBar, trayPinned
```

- [ ] **Step 2: Voir échouer** — `tools/win/berth-win cargo test -p berth-core settings` → FAIL.
- [ ] **Step 3: Implémenter** ; `Core::set_bar_pct` et les autres intentions arrivent à la tâche 3.
- [ ] **Step 4: Relancer** → PASS ; la fixture de l'instantané ne change pas encore (les réglages de barre y entrent à la tâche 3).
- [ ] **Step 5: Commit** — `feat(core): settings schema 2 with top bar fields and migration`

---

### Task 2: Géométrie de la barre, plein écran, zone de notification (purs)

**Files:**
- Create: `crates/berth-core/src/bar/{geometry.rs,fullscreen.rs,status.rs}`
- Modify: `crates/berth-core/src/bar/{mod.rs,tray.rs}` (tâche 1)
- Modify: `crates/berth-core/src/layout/resolve.rs` (`MonitorInfo.bounds`), tous les tests qui construisent un `MonitorInfo`, `crates/berth-core/src/lib.rs`

**Interfaces:**
- Produces:
```rust
// layout
pub struct MonitorInfo { pub id: MonitorId, pub bounds: Rect, pub work: Rect, pub dpi_scale: f64, pub primary: bool }

// bar::geometry
pub const BAR_HEIGHT: f64 = 32.0;          // px logiques à 100 %
pub const PANEL_HEIGHT: f64 = 480.0;       // px logiques ajoutés sous la barre quand un panneau est ouvert
pub fn bar_height(dpi_scale: f64, bar_pct: u16) -> i32;          // round(32 × dpi × pct / 100)
pub fn bar_rect(monitor: &MonitorInfo, bar_pct: u16) -> Rect;    // bord haut de `bounds`, toute la largeur
pub fn open_rect(monitor: &MonitorInfo, bar_pct: u16) -> Rect;   // bar_rect + round(480 × dpi) en hauteur

// bar::fullscreen
pub struct WindowId(pub isize);
pub struct Observation { pub window: WindowId, pub covers: Option<MonitorId> }   // None : ne couvre aucun écran, réduite ou détruite
#[derive(Default)] pub struct Fullscreen { /* écran → fenêtre */ }
impl Fullscreen {
    pub fn observe(&mut self, obs: Observation);
    pub fn forget_monitors_except(&mut self, present: &[MonitorId]);
    pub fn is_fullscreen(&self, monitor: &MonitorId) -> bool;
}

// bar::tray
pub struct TrayKey(pub String);
impl TrayKey { pub fn new(guid: Option<&str>, exe_path: &str, uid: u32) -> TrayKey }   // "guid:{…}" en minuscules, sinon "exe:<chemin en minuscules>#<uid>"
pub struct TrayIcon { pub key: TrayKey, pub tip: String, pub image_id: Option<String> }
pub struct TrayView { pub pinned: Vec<TrayIcon>, pub hidden: Vec<TrayIcon> }
pub fn tray_view(present: &[TrayIcon], pinned: &[TrayKey]) -> TrayView;   // épinglées dans l'ordre de `pinned`, masquées dans l'ordre d'arrivée

// bar::status
pub struct VolumeView { pub percent: u8, pub muted: bool }
pub enum NetworkView { Wired, Wifi { bars: u8 }, Offline, Unknown }   // serde tag "kind", camelCase
pub struct BatteryView { pub percent: u8, pub charging: bool }
pub struct StatusView { pub volume: Option<VolumeView>, pub network: NetworkView, pub battery: Option<BatteryView> }
```

Règles de `Fullscreen` (lues dans `FullScreenHelper` de ManagedShell, sans copier le code) : une observation qui couvre l'écran `m` fait de cette fenêtre celle du plein écran de `m`, et la retire de tout autre écran. Une observation sans écran retire cette fenêtre partout. Le focus qui passe à une autre fenêtre ne change rien : seule une observation de la fenêtre elle-même la retire.

- [ ] **Step 1: Tests de géométrie**

```rust
#[test] fn primary_bar_is_40_px_at_125_percent();         // bar_rect(principal (0,0,3840,2160), 1.25, 100) == (0,0,3840,40)
#[test] fn portrait_bar_is_48_px_at_150_percent();        // (-2160,0,2160,3840) → (-2160,0,2160,48)
#[test] fn bar_pct_scales_the_height();                   // 150 % : 60 et 72 ; 75 % : 30 et 36 ; 105 % : 42
#[test] fn bar_rect_ignores_the_work_area();              // Review Focus 3 : work = (0,40,3840,2120) ou (0,0,3840,2160) → même rectangle
#[test] fn open_rect_adds_the_panel_height();             // principal : (0,0,3840,640) ; portrait : (-2160,0,2160,768)
```

- [ ] **Step 2: Tests du plein écran**

```rust
#[test] fn a_window_covering_a_monitor_makes_it_fullscreen();
#[test] fn fullscreen_survives_focus_on_another_monitor();   // Review Focus 5 : observation d'une autre fenêtre sur l'autre écran, sans écran → le premier reste plein écran
#[test] fn closing_the_fullscreen_window_shows_the_bar();    // observation { covers: None } de la même fenêtre
#[test] fn a_window_moving_to_another_monitor_moves_the_state();
#[test] fn removed_monitor_forgets_its_fullscreen();
```

- [ ] **Step 3: Tests de la zone de notification**

```rust
#[test] fn key_prefers_the_guid();                         // TrayKey::new(Some("{AB-CD}"), "C:\\X.exe", 1) == "guid:{ab-cd}"
#[test] fn key_without_guid_is_exe_and_uid();              // TrayKey::new(None, "C:\\Program Files\\Discord\\Discord.exe", 3) == "exe:c:\\program files\\discord\\discord.exe#3"
#[test] fn pinned_follow_the_pinned_order();
#[test] fn new_icons_are_hidden_in_arrival_order();
#[test] fn pinned_but_absent_icons_are_not_shown();
#[test] fn network_view_serializes_with_a_kind_tag();      // {"kind":"wifi","bars":3}
```

- [ ] **Step 4: Voir échouer, implémenter, relancer** → PASS (avec les tests du lot 1 mis à jour pour `bounds`).
- [ ] **Step 5: Commit** — `feat(core): top bar geometry, fullscreen tracking and tray model`

---

### Task 3: La barre dans `Core` et dans l'instantané

**Files:**
- Create: `crates/berth-core/src/core/bar.rs`
- Modify: `crates/berth-core/src/core/{mod.rs,tests.rs}`, `crates/berth-core/src/snapshot.rs`, `crates/berth-core/tests/snapshot_fixture.rs`, `crates/berth-core/tests/fixtures/snapshot.json`, `packages/widgets/src/snapshot.ts`, `apps/berth/src/lib/snapshot.test.ts`

**Interfaces:**
- Consumes: tâches 1 et 2.
- Produces:
```rust
pub struct ActiveApp { pub name: String, pub icon_id: Option<String> }
pub struct BarView { pub app: Option<ActiveApp>, pub tray: TrayView, pub status: StatusView }
pub struct BarPlacement { pub monitor: MonitorId, pub rect: Rect, pub visible: bool }
// SettingsView gagne bar_pct et fullscreen_hides_bar ; Snapshot gagne `bar: BarView`
impl Core {
    pub fn bar_layout(&self) -> Vec<BarPlacement>;                  // un par écran, ordre des écrans ; visible = !(fullscreen_hides_bar && plein écran)
    pub fn set_bar_pct(&mut self, pct: u16);
    pub fn set_fullscreen_hides_bar(&mut self, on: bool);
    pub fn observe_window(&mut self, obs: Observation);
    pub fn set_active_app(&mut self, app: Option<ActiveApp>);       // None = le bureau
    pub fn set_tray(&mut self, icons: Vec<TrayIcon>);
    pub fn pin_tray(&mut self, key: &TrayKey, pinned: bool);        // épingler ajoute à la fin ; idempotent
    pub fn set_status(&mut self, status: StatusView);
}
```
`set_monitors` appelle `Fullscreen::forget_monitors_except`. `pin_tray` n'est pas soumis au verrou de disposition (il ne verrouille que les widgets). Côté TypeScript, `Snapshot` gagne `bar: BarView` et `SettingsView` gagne `barPct` et `fullscreenHidesBar`, avec `isSnapshot` à jour.

- [ ] **Step 1: Tests**

```rust
#[test] fn bar_layout_has_one_bar_per_monitor_at_its_scale();     // principal 40, portrait 48
#[test] fn fullscreen_hides_only_that_monitors_bar();
#[test] fn fullscreen_does_not_hide_when_the_setting_is_off();
#[test] fn bar_pct_changes_every_bar_height();
#[test] fn pin_then_hide_moves_an_icon_between_lists();
#[test] fn pinning_twice_keeps_one_entry();
#[test] fn pinning_works_while_the_layout_is_locked();
#[test] fn snapshot_carries_active_app_tray_and_status();
```
```ts
test('the Rust fixture is a valid Snapshot', …);            // existant, avec bar et réglages de barre
test('isSnapshot rejects an unknown network kind', …);
```

- [ ] **Step 2: Voir échouer, implémenter, relancer** ; régénérer la fixture (`BERTH_BLESS=1`) et relire le diff : seuls `settings.barPct`, `settings.fullscreenHidesBar` et `bar` apparaissent, avec `app: null`, deux listes vides et `network: {"kind":"unknown"}`.
- [ ] **Step 3: Commit** — `feat(core): publish the top bar state`

---

### Task 4: App bars (`berth-shell::appbar`)

**Files:**
- Create: `crates/berth-shell/src/appbar.rs`, `docs/adr/0005-top-bar-appbars-and-native-taskbar.md` (première moitié)
- Modify: `crates/berth-shell/{Cargo.toml,src/lib.rs,examples/probe.rs}`, `tools/win-test/bt.ps1` (`mon`, `maximize`, `close`)

**Interfaces:**
- Produces:
```rust
pub enum AppBarNotice { PosChanged, FullscreenApp { open: bool } }
pub struct AppBar;   // ABM_REMOVE et retrait du sous-classement à la destruction
impl AppBar {
    pub fn register(window: WindowHandle, on_notice: impl Fn(AppBarNotice) + 'static) -> std::io::Result<AppBar>;  // fil de la fenêtre seulement
    pub fn set_rect(&self, rect: (i32, i32, i32, i32)) -> (i32, i32, i32, i32);  // QUERYPOS, remise de l'épaisseur, SETPOS ; rend le rectangle accordé
    pub fn reregister(&self) -> std::io::Result<()>;                              // REMOVE puis NEW, après un redémarrage de l'Explorateur
}
```

Technique (Microsoft Learn, « Using Application Desktop Toolbars » ; lue aussi dans ManagedShell `AppBarManager.cs`) :
- `ABM_NEW` avec un `uCallbackMessage` enregistré par `RegisterWindowMessageW("BerthAppBar")`, puis `ABM_QUERYPOS` sur le bord `ABE_TOP`. L'épaisseur doit être remise après `QUERYPOS`, parce que le système ajuste « par soustraction de rectangle ». Puis `ABM_SETPOS`, et la fenêtre est placée sur le rectangle rendu.
- La fenêtre est sous-classée (`SetWindowSubclass`, sur son propre fil) pour trois choses. Le message de rappel : `wParam` = `ABN_POSCHANGED` (1) donne `PosChanged`, `ABN_FULLSCREENAPP` (2) donne `FullscreenApp`, avec `lParam` = ouverture. `WM_ACTIVATE` envoie `ABM_ACTIVATE`. `WM_WINDOWPOSCHANGED` envoie `ABM_WINDOWPOSCHANGED`, ce que la doc impose.
- Le rectangle est en pixels physiques. C'est ce que font ManagedShell, YASB et Seelen, mais aucune doc ne le dit : le banc le mesure.
- Une fenêtre Tauri ne reçoit pas `WS_EX_TOOLWINDOW` ici. ManagedShell signale que ce style coupe `WM_DPICHANGED` sous Windows 11. La fenêtre est sortie d'Alt+Tab par la tâche 10.

- [ ] **Step 1: Implémenter** avec `# Safety` sur chaque bloc et les sources en commentaire.
- [ ] **Step 2: `probe --appbar`** : crée une fenêtre Win32 pleine par écran, l'enregistre sur le bord haut avec la hauteur de la tâche 2 (40 / 48), et affiche les notices pendant 30 s.
- [ ] **Step 3: Banc**

Run : `probe --appbar`, puis `bt mon` (à ajouter : bornes et zone de travail de chaque écran, par `GetMonitorInfoW`).
Expected : sur le principal, zone de travail en y = 40 ; sur le portrait, en y = 48. Les deux fenêtres sont à `[0,0 3840x40]` et `[-2160,0 2160x48]`. Si un écran rend un rectangle mis à l'échelle (pixels logiques), le noter dans l'ADR et convertir avec l'échelle de l'écran.
Run : ouvrir le Bloc-notes, le passer sur chaque écran, `bt maximize <hwnd>` (à ajouter : `ShowWindow SW_MAXIMIZE`), `bt wins notepad`, `bt close <hwnd>` (à ajouter : `WM_CLOSE`).
Expected : le cadre DWM du Bloc-notes agrandi commence à y = 40 sur le principal et à y = 48 sur le portrait.
Puis arrêter `probe`, relire `bt mon` : les zones de travail reviennent (`ABM_REMOVE`).

- [ ] **Step 4: Commit** — `feat(shell): top-edge app bars with physical-pixel rects`

---

### Task 5: Barre native : masquer, remasquer, rendre (`berth-shell::taskbar`)

**Files:**
- Create: `crates/berth-shell/src/taskbar.rs`
- Modify: `crates/berth-shell/src/{lib.rs,guard.rs}`, `apps/berth/src-tauri/src/main.rs` (`--restore`), `tools/win-test/bt.ps1`, `docs/adr/0005-…` (seconde moitié)

**Interfaces:**
- Consumes: `RestoreAction`, `run_guard` (lot 1, tâche 14).
- Produces:
```rust
pub struct NativeTaskbar;   // fil à lui ; rend la barre native à la destruction
impl NativeTaskbar {
    pub fn hide() -> std::io::Result<(NativeTaskbar, bool)>;   // bool : la barre était déjà en masquage automatique
    pub fn hide_again(&self);                                   // après un redémarrage de l'Explorateur
}
pub fn restore_native_taskbar(autohide: bool);                  // utilisable par le garde, sans état
pub enum RestoreAction {                                         // sérialisé en camelCase avec tag "action"
    ShowNativeTaskbar { autohide: bool },
    RemoveAppBars { windows: Vec<isize> },
    RebroadcastTaskbarCreated,
}
```

Technique (Seelen UI `taskbar/application`, ManagedShell `ExplorerHelper.cs`) :
- Liste : `EnumWindows`, classes `Shell_TrayWnd` et `Shell_SecondaryTrayWnd`, **hors de notre processus** (notre fenêtre espionne a la même classe), refaite à chaque passage.
- Masquer :
  1. Lire l'état par `ABM_GETSTATE`. S'il n'y a pas déjà le masquage automatique, envoyer `ABM_SETSTATE(ABS_AUTOHIDE)` une fois, sur la barre principale : cet état est commun à toutes les barres, et sans lui la barre cachée garde peut-être sa réserve (non documenté, mesuré au banc).
  2. Si une barre a le focus, le donner à `GetShellWindow()`, parce que l'Explorateur garde visible une barre qui a le focus.
  3. Masquer chaque barre visible par `ShowWindowAsync(SW_HIDE)`.
- Remasquer, cible : moins d'une seconde.
  - Un crochet `EVENT_OBJECT_SHOW` filtré sur `OBJID_WINDOW` et sur ces classes déclenche un masquage. On attend SHOW et non CREATE : Seelen note que changer l'état à la création peut planter l'Explorateur.
  - Chaque déclenchement relance des vérifications à 0, 50 ms × 9, 250, 500, 1000 et 2000 ms.
  - Un minuteur de 500 ms couvre ce qui échapperait au crochet.
- Rendre : `ABM_SETSTATE` à l'état d'origine (`ABS_AUTOHIDE` ou `ABS_ALWAYSONTOP`), puis `ShowWindowAsync(SW_SHOWNORMAL)` sur chaque barre. Seelen ne rend pas l'état d'origine ; nous le rendons.
- Actions de garde :
  - `RemoveAppBars` envoie `ABM_REMOVE` pour chaque fenêtre enregistrée ; une fenêtre détruite peut sinon laisser sa réserve, ce que le banc vérifie.
  - `RebroadcastTaskbarCreated` envoie `SendNotifyMessageW(HWND_BROADCAST, TaskbarCreated)`, pour que les applications redonnent leurs icônes à l'Explorateur.
- `berth.exe --restore` applique `ShowNativeTaskbar { autohide: false }` et `RebroadcastTaskbarCreated`, puis sort. C'est la commande d'arrêt des bancs et le dernier recours du propriétaire.

`bt.ps1` gagne (après `mon`, `maximize` et `close` de la tâche 4) :
- `taskbars` : chaque `Shell_TrayWnd` et `Shell_SecondaryTrayWnd`, avec pid, rectangle et visibilité ;
- `watchbar <secondes>` : relève la visibilité toutes les 20 ms, puis affiche le nombre d'apparitions et la plus longue en ms.

- [ ] **Step 1: Tests**

```rust
#[test] fn restore_actions_round_trip();            // Review Focus 1 : marqueur écrit puis relu, trois variantes, champs camelCase
#[test] fn own_windows_are_never_listed_as_taskbars();   // une fenêtre de classe Shell_TrayWnd créée par le test n'apparaît pas
```

- [ ] **Step 2: Voir échouer, implémenter, relancer.**
- [ ] **Step 3: `probe --hide-taskbar`** : masque pendant 60 s, journalise chaque remasquage avec son délai, puis rend.
- [ ] **Step 4: Banc**

1. `bt taskbars` avant → noter visibilité et masquage automatique d'origine.
2. `probe --hide-taskbar` ; `bt taskbars` → `vis=False` partout ; `bt mon` → zone de travail du principal égale à ses bornes (pas de réserve de 48 px en bas).
3. Pendant `bt watchbar 20` : `bt key 5B` (menu Démarrer), attendre 2 s, `bt key 1B` ; Win+D deux fois ; F11 dans une fenêtre Edge ouverte pour l'essai.
   Expected : chaque apparition de la barre native dure moins de 1000 ms.
4. Si le menu Démarrer s'ouvre, le noter, ainsi que Win+A et Win+N, ouverts puis fermés par Échap après `bt fg`. Ce sont des faits non vérifiés de la spec et de la recherche.
5. Fin du `probe` : `bt taskbars` → état d'origine, masquage automatique compris.
6. `probe --hide-taskbar` puis `taskkill /F` du `probe`, puis `berth.exe --restore` → barre native revenue.

- [ ] **Step 5: Commit** — `feat(shell): hide, re-hide and restore the native taskbar`

---

### Task 6: Zone de notification, fenêtre espionne (`berth-shell::tray`)

**Files:**
- Create: `crates/berth-shell/src/tray/{mod.rs,spy.rs,data.rs,click.rs}`, `crates/berth-shell/src/image.rs`, `docs/adr/0006-tray-spy-window.md`
- Modify: `crates/berth-shell/src/media/art.rs` (utilise l'encodeur PNG de `image.rs`), `crates/berth-shell/src/{lib.rs,examples/probe.rs}`, `Cargo.toml`

**Interfaces:**
- Produces:
```rust
pub struct TrayIconId { pub window: isize, pub uid: u32 }
pub struct TrayIconInfo { pub id: TrayIconId, pub guid: Option<String>, pub exe_path: String, pub tip: String, pub png: Option<Vec<u8>>, pub visible: bool }
pub enum TrayEvent { Upsert(TrayIconInfo), Remove(TrayIconId), Reset }
pub enum TrayClick { Left, Right, Double }
pub struct TrayHost;   // fil à lui ; à la destruction : fenêtre détruite, diffusion TaskbarCreated
impl TrayHost {
    pub fn spawn(on_event: impl Fn(TrayEvent) + Send + 'static) -> std::io::Result<TrayHost>;
    pub fn click(&self, id: TrayIconId, click: TrayClick, at: (i32, i32));
    pub fn recollect(&self);   // Reset puis diffusion TaskbarCreated
}
pub(crate) fn icon_png(icon: HICON) -> Option<Vec<u8>>;
pub(crate) fn encode_png(rgba: &[u8], width: u32, height: u32) -> Option<Vec<u8>>;
```

Technique (lue dans Zebar `crates/systray-util`, YASB `systray_monitor.py` et ManagedShell `TrayService.cs`) :
- **Fenêtre espionne.** Classe `Shell_TrayWnd`, styles étendus `WS_EX_TOOLWINDOW | WS_EX_TOPMOST`, jamais montrée. Un minuteur de 100 ms la remet `HWND_TOPMOST` (`SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE`), pour que le `FindWindow("Shell_TrayWnd")` des applications la trouve avant celle de l'Explorateur. Au démarrage, une diffusion `TaskbarCreated` (`SendNotifyMessageW(HWND_BROADCAST, …)`) fait renvoyer leurs icônes par les applications.
- **`WM_COPYDATA`**, selon `dwData` :
  - `1` = `Shell_NotifyIcon`. La charge est une structure à pointeurs 32 bits, même dans un processus 64 bits (`hWnd`, `hIcon`, `hBalloonIcon` en `u32`). Elle est lue dans `data.rs` octet par octet, avec bornage de longueur, sans transmutation.
    - `NIM_ADD`, `NIM_MODIFY` et `NIM_SETVERSION` donnent `Upsert` ; `NIM_DELETE` donne `Remove`.
    - Un champ ne compte que si son drapeau est présent : `NIF_ICON`, `NIF_TIP` (sans `\r`), `NIF_MESSAGE`, `NIF_GUID`, `NIF_STATE` (`NIS_HIDDEN` → `visible = false`). La version vaut si elle est entre 1 et 4.
  - `3` = position de l'icône. La réponse est un carré de 16 × échelle centré sur le curseur : gauche/haut pour le message 1, droite/bas pour le message 2, comme YASB.
  - `0` = messages d'app bar : transmis tels quels.
- **Transmission à l'Explorateur.** La vraie `Shell_TrayWnd` est trouvée par `FindWindowExW` en sautant la nôtre. `WM_COPYDATA` part par `SendMessageTimeoutW(SMTO_ABORTIFHUNG, 1000 ms)` et son résultat est rendu ; les messages ≥ `WM_USER` partent par `PostMessageW`. La barre native, une fois rendue, a donc ses icônes.
- **Image.** `GetIconInfo`, puis `GetDIBits` en 32 bits haut-bas pour la couleur et le masque. BGR devient RGB. Si tout l'alpha est nul, il est pris du masque. Encodage PNG par WIC (`image.rs`).
- **Chemin de l'exécutable** : `GetWindowThreadProcessId`, puis `QueryFullProcessImageNameW`.
- **Clics.**
  - `AllowSetForegroundWindow(pid)` d'abord, puis `SendNotifyMessageW(hWnd, uCallbackMessage, …)`.
  - Version 4 : `wParam = MAKELONG(x, y)`, `lParam = MAKELONG(msg, uID)`. Avant la version 4 : `wParam = uID`, `lParam = msg`.
  - Gauche : `WM_LBUTTONDOWN`, `WM_LBUTTONUP`, puis `NIN_SELECT` dès la version 3. Droit : `WM_RBUTTONDOWN`, `WM_RBUTTONUP`, puis `WM_CONTEXTMENU` dès la version 3. Double : `WM_LBUTTONDBLCLK`.

- [ ] **Step 1: Tests de lecture (purs, sur tampons d'octets)**

```rust
#[test] fn parses_nim_add_with_icon_tip_and_message();
#[test] fn ignores_fields_whose_flag_is_absent();          // pas de NIF_TIP → tip vide
#[test] fn hidden_state_marks_icon_invisible();
#[test] fn short_or_garbage_buffer_is_rejected_not_read_past(); // 0, 10, 900 octets aléatoires → None, pas de panique
#[test] fn version_4_click_packs_point_and_message();       // (x=100,y=20,uid=7, WM_RBUTTONUP) → wParam 0x0014_0064, lParam 0x0007_0205
#[test] fn legacy_click_sends_uid_and_message();
#[test] fn forward_never_waits_more_than_the_timeout();     // Review Focus 4 : fenêtre cible créée par le test dont le fil dort 3 s → retour en ≤ 1,2 s
```

- [ ] **Step 2: Voir échouer, implémenter, relancer.**
- [ ] **Step 3: `probe --tray`** : liste les icônes (pid, exécutable, infobulle, taille du PNG) et écrit les PNG dans `%TEMP%\berth-trial\test\tray\` ; option `--click <exe> left|right`.
- [ ] **Step 4: Banc** : lancer `probe --tray` pendant que la barre native est visible.
  - Attendu : environ autant d'icônes que l'essai (≈ 18), avec leur image. Ouvrir trois PNG avec l'outil Read : ils sont lisibles, fond transparent.
  - `--click discord right`, puis `bt fg` : le menu de Discord est au premier plan. Le fermer par Échap.
  - La zone de notification de la barre native garde ses icônes pendant et après le `probe`.

- [ ] **Step 5: Commit** — `feat(shell): notification area through a Shell_TrayWnd spy window`

---

### Task 7: Application active, actions de fenêtre et de session

**Files:**
- Create: `crates/berth-shell/src/{app_info.rs,window_actions.rs,session.rs}`
- Modify: `crates/berth-shell/src/{events.rs,foreground.rs,lib.rs,message.rs}`

**Interfaces:**
- Produces:
```rust
// events : ForegroundChanged gagne la fenêtre
ShellEvent::ForegroundChanged { window: WindowHandle, desktop: bool, own: bool, fullscreen_on: Option<String> }

pub struct AppInfo { pub pid: u32, pub name: String, pub icon_png: Option<Vec<u8>> }
pub fn app_info(window: WindowHandle) -> Option<AppInfo>;
pub enum WindowAction { Minimize, ToggleMaximize, Fullscreen, SnapLeft, SnapRight, Close, QuitApp, Help }
pub fn act(window: WindowHandle, action: WindowAction);
pub struct AppWindow { pub window: WindowHandle, pub title: String }
pub fn app_windows(pid: u32) -> Vec<AppWindow>;     // visibles, sans propriétaire, avec titre, ordre z
pub fn activate(window: WindowHandle);
pub fn foreground_window() -> Option<WindowHandle>;
pub enum SessionAction { OpenRecycleBin, EmptyRecycleBin, Lock, Sleep, Restart, ShutDown }
pub fn recycle_bin_is_empty() -> bool;
pub fn run_session_action(action: SessionAction);  // Restart et ShutDown demandent confirmation
pub fn ask(title: &str, text: &str) -> bool;       // MessageBoxW MB_OKCANCEL
```

Comportements :
- **`app_info`**
  - Nom : `FileDescription` des informations de version de l'exécutable (`GetFileVersionInfoW`, `VerQueryValueW`), sinon le nom du fichier sans extension. Pour `ApplicationFrameHost.exe`, c'est le titre de la fenêtre.
  - Icône : celle de l'exécutable (`SHGetFileInfoW` avec `SHGFI_ICON | SHGFI_LARGEICON`), jamais par `WM_GETICON`, qui bloquerait sur une fenêtre figée.
- **`act`**
  - `Minimize` : `ShowWindowAsync(SW_MINIMIZE)`. `ToggleMaximize` : `SW_RESTORE` si `IsZoomed`, sinon `SW_MAXIMIZE`.
  - `Fullscreen`, `SnapLeft`, `SnapRight`, `Help` : `SetForegroundWindow(window)`, puis `SendInput` de F11, Win+←, Win+→ ou F1. Les libellés de la maquette sont ces raccourcis.
  - `Close` : `PostMessageW(WM_CLOSE)`. `QuitApp` : `WM_CLOSE` à chaque fenêtre de `app_windows(pid)`. On ne tue jamais un processus.
- **Session**
  - `OpenRecycleBin` : `ShellExecuteW("explorer.exe", "shell:RecycleBinFolder")`.
  - `EmptyRecycleBin` : `SHEmptyRecycleBinW(None, None, 0)`, qui affiche la confirmation de Windows.
  - `Lock` : `LockWorkStation`. `Sleep` : `SetSuspendState(false, false, false)`.
  - `Restart` et `ShutDown` : `ask("Berth", "Redémarrer maintenant ?" | "Éteindre maintenant ?")`, puis activer `SE_SHUTDOWN_NAME` (`AdjustTokenPrivileges`) et appeler `ExitWindowsEx(EWX_REBOOT | EWX_SHUTDOWN, SHTDN_REASON_FLAG_PLANNED)`.

- [ ] **Step 1: Tests**

```rust
#[test] fn app_info_reads_the_exe_not_the_window();   // Review Focus 4 : fenêtre du test dont le fil est bloqué → app_info rend en < 200 ms, nom = description de l'exécutable du test
#[test] fn app_windows_lists_only_titled_unowned_visible_windows();
#[test] fn foreground_event_carries_the_window();
```

- [ ] **Step 2: Voir échouer, implémenter, relancer.**
- [ ] **Step 3: Banc** (`probe --actions <hwnd du Bloc-notes>`)
  - Réduire puis rétablir : `bt wins notepad` → `max=` suit.
  - Ancrer à gauche : le cadre occupe la moitié gauche de l'écran.
  - Fermer : la fenêtre disparaît ; un Bloc-notes modifié montre sa propre demande d'enregistrement, fermée par Échap après `bt fg`.
  - Ouvrir la Corbeille : une fenêtre Explorateur « Corbeille » apparaît, fermée ensuite.
  - `Restart`, puis Annuler dans la confirmation (`bt fg` puis `bt key 1B`) : rien ne se passe.
  - Verrouiller, Veille, Éteindre et vider la Corbeille ne sont pas exécutés.

- [ ] **Step 4: Commit** — `feat(shell): active app info, window and session actions`

---

### Task 8: État du système : volume, réseau, batterie (`berth-shell::status`)

**Files:**
- Create: `crates/berth-shell/src/status/{mod.rs,audio.rs,network.rs,power.rs}`
- Modify: `crates/berth-shell/src/lib.rs`, `Cargo.toml`

**Interfaces:**
- Produces:
```rust
pub struct SystemStatus { pub volume: Option<(u8, bool)>, pub network: Network, pub battery: Option<(u8, bool)> }
pub enum Network { Wired, Wifi { bars: u8 }, Offline, Unknown }
pub struct StatusWatcher;   // fil à lui (COM MTA), arrêt à la destruction
impl StatusWatcher { pub fn spawn(on_change: impl Fn(SystemStatus) + Send + 'static) -> windows::core::Result<StatusWatcher> }
```

Sources :
- **Volume.** `IMMDeviceEnumerator::GetDefaultAudioEndpoint(eRender, eConsole)`, puis `IAudioEndpointVolume::GetMasterVolumeLevelScalar` et `GetMute`. Notifications par `RegisterControlChangeNotify`, et `IMMNotificationClient` pour un changement de sortie par défaut. Pas de sortie : `None`.
- **Réseau.** `NetworkInformation::GetInternetConnectionProfile()`. Sans profil ou sous `InternetAccess` : `Offline`. Sinon `IsWlanConnectionProfile` donne `Wifi`, avec les barres de `GetSignalBars` ; le reste donne `Wired`. Notification : `NetworkStatusChanged`.
- **Batterie.** `GetSystemPowerStatus`. `BatteryFlag & 128` donne `None`. Le pourcentage 255 donne `None`. La charge est `BatteryFlag & 8` ou `ACLineStatus == 1`. Notification : `WM_POWERBROADCAST` / `PBT_APMPOWERSTATUSCHANGE` sur la fenêtre du fil.
- Rafales regroupées à 150 ms ; rien n'est émis si l'état n'a pas changé.

- [ ] **Step 1: Test** — `#[test] fn identical_status_is_not_reported_twice();` (logique de regroupement, pure).
- [ ] **Step 2: Implémenter.**
- [ ] **Step 3: Banc** (`probe --status`)
  - Attendu : `Wired`, pas de batterie, le volume courant.
  - Changer le volume avec `bt key AF` puis `AE` (touches multimédia, ce qui le rend à sa valeur) : deux lignes, valeurs ±2.
  - `bt key AD` deux fois (coupé puis rétabli) : `muted` suit.

- [ ] **Step 4: Commit** — `feat(shell): volume, network and battery status`

---

### Task 9: Plein écran et redémarrage de l'Explorateur (événements)

**Files:**
- Create: `crates/berth-shell/src/{fullscreen.rs,explorer.rs}`
- Modify: `crates/berth-shell/src/{events.rs,foreground.rs}`

**Interfaces:**
- Consumes: `covers`, `fullscreen_monitor` (lot 1, `foreground.rs`).
- Produces:
```rust
ShellEvent::WindowObserved { window: WindowHandle, covers: Option<String> }   // nouvelle variante
ShellEvent::ExplorerRestarted                                                // désormais seulement si la vraie barre a changé
pub(crate) fn explorer_tray() -> Option<isize>;                              // Shell_TrayWnd hors de notre processus
pub(crate) fn is_restart(previous: Option<isize>, now: Option<isize>) -> bool;
```

Détection (ManagedShell `FullScreenHelper.cs`, Seelen `windows_api/mod.rs`) :
- **Déclencheurs.** Messages de crochet de shell `HSHELL_FULLSCREENENTER` (53) et `HSHELL_FULLSCREENEXIT` (54), par `RegisterShellHookWindow` sur la fenêtre d'écoute. Changement de premier plan. `EVENT_OBJECT_LOCATIONCHANGE` filtré sur `OBJID_WINDOW` **et** sur la fenêtre au premier plan, pour éviter des milliers d'événements. `EVENT_OBJECT_DESTROY` et `EVENT_SYSTEM_MINIMIZESTART` de la dernière fenêtre en plein écran. La tâche 10 ajoute `ABN_FULLSCREENAPP`.
- **Fenêtre en plein écran.** Visible, non réduite et non masquée (`DWMWA_CLOAKED`). Ni notre processus, ni `Progman`/`WorkerW`, ni le shell, ni `SearchHost.exe` ou `StartMenuExperienceHost.exe`. Pas à la fois `WS_EX_LAYERED` et `WS_EX_TRANSPARENT`. Son cadre DWM couvre les bornes de son écran à ±1 px près, tolérance prise pour Chromium et Electron.
- **Explorateur.** La vraie barre est relevée au démarrage. À chaque `TaskbarCreated`, relire `explorer_tray()` : `ExplorerRestarted` n'est émis que si le handle a changé. Notre propre diffusion (tâche 6) et le changement d'échelle de l'écran principal, qui diffuse aussi ce message (Microsoft Learn), sont donc ignorés.

- [ ] **Step 1: Tests**

```rust
#[test] fn same_explorer_tray_is_not_a_restart();     // Review Focus 2 : is_restart(Some(1), Some(1)) == false ; (Some(1), Some(2)) == true ; (None, Some(2)) == true ; (Some(1), None) == false
#[test] fn covering_within_one_pixel_counts();         // (-1,-1,3842,2162) et (1,0,3839,2160) sur (0,0,3840,2160) → vrai ; (2,0,3838,2160) → faux
#[test] fn layered_transparent_windows_never_count();
```

- [ ] **Step 2: Voir échouer, implémenter, relancer.**
- [ ] **Step 3: Banc** (`probe` affiche les événements)
  - Ouvrir Edge sur le portrait, puis F11, après `bt fg` qui confirme la fenêtre Edge : `WindowObserved { covers: Some(portrait) }`. F11 encore : `covers: None`.
  - Une page locale avec un bouton qui appelle `requestFullscreen()` sur une `<video>` (fichier dans `%TEMP%\berth-trial\test\fs.html`) : même résultat sur le principal.
  - Cliquer ensuite sur l'autre écran pendant le plein écran : aucune observation `None` pour la fenêtre en plein écran.
  - Aucun `ExplorerRestarted` quand `probe --tray` diffuse `TaskbarCreated`.

- [ ] **Step 4: Commit** — `feat(shell): fullscreen observations and reliable Explorer restart detection`

---

### Task 10: Fenêtres de barre dans l'application

**Files:**
- Create: `apps/berth/src-tauri/src/bar.rs`, `apps/berth/src/views/bar/BarWindow.tsx` (coquille : fond, filet, hauteur)
- Modify: `apps/berth/src-tauri/src/{app.rs,windows.rs,main.rs,commands.rs}`, `apps/berth/src-tauri/capabilities/default.json` (`bar-*`), `apps/berth/src/App.tsx`

**Interfaces:**
- Consumes: `Core::bar_layout` (tâche 3), `AppBar` (tâche 4), `place`, `show` (lot 1).
- Produces:
```rust
#[derive(Default)] pub struct Bars(/* MonitorId → BarWindow { label, handle, appbar, rect accordé, panneau ouvert } */);
pub fn sync_bars(app: &AppHandle, layout: &[BarPlacement]);   // thread principal ; appelé par sync_and_publish_later
pub fn set_panel(app: &AppHandle, label: &str, open: bool);   // thread principal
```
- Commandes : `bar_panel(open: bool)` (la fenêtre appelante est identifiée par le `WebviewWindow` reçu), `set_bar_pct(pct: u16)`, `set_fullscreen_hides_bar(on: bool)`.

Comportement :
- **Une fenêtre par écran**, étiquette `bar-<n>` (compteur ; les identifiants d'écran ne sont pas des étiquettes valides), URL `index.html?view=bar`. Fenêtre transparente, sans décor, sans ombre, non redimensionnable, toujours au-dessus, hors barre des tâches, `focused(false)`. Styles étendus `WS_EX_NOACTIVATE`, sans `WS_EX_APPWINDOW` : un clic sur la barre ne vole pas le premier plan.
- **`sync_bars`.** Il crée les fenêtres des écrans nouveaux et ferme celles des écrans partis (`ABM_REMOVE` par la destruction de `AppBar`). Une barre `visible == false` est masquée (`SW_HIDE`), mais sa réserve reste. `AppBar::set_rect` n'est appelé que si le rectangle voulu diffère du dernier accordé (Review Focus 3).
- **Notices.** `PosChanged` relance `set_rect` avec le rectangle courant ; `FullscreenApp` fait observer la fenêtre au premier plan (tâche 9).
- **Panneau ouvert.**
  - `set_panel(open = true)` agrandit la fenêtre à `open_rect` sans toucher à la réserve, retire `WS_EX_NOACTIVATE` et la passe au premier plan, pour le clavier des menus.
  - `set_panel(open = false)` la ramène à `bar_rect`, remet le style et rend le premier plan à la fenêtre qui l'avait à l'ouverture (`foreground_window()` relevé à l'ouverture, puis `activate`, tâche 7). Cela règle aussi la remarque 2 du rapport de la tâche 12 du lot 1.
  - La partie transparente sous la barre ferme le panneau au clic, comme le bouton « Fermer le panneau » de la maquette.
- La barre ne prend pas `WS_EX_TOOLWINDOW` (tâche 4). Elle reste hors d'Alt+Tab par `WS_EX_NOACTIVATE` et par son propriétaire, une fenêtre cachée de l'application. Le banc le vérifie.

- [ ] **Step 1: Test** (sur la décision pure de `sync_bars`, isolée dans une fonction `bar_changes(previous, layout) -> Vec<BarChange>`)

```rust
#[test] fn appbar_is_set_only_when_the_rect_changes();   // Review Focus 3 : même layout deux fois → aucune action la seconde
#[test] fn new_monitor_creates_a_bar_and_removed_one_closes_it();
#[test] fn hidden_bar_keeps_its_reservation();
```

- [ ] **Step 2: Voir échouer, implémenter, relancer.**
- [ ] **Step 3: Banc**
  - `berth-win run` ; `bt wins berth` → `bar-1` à `[0,0 3840x40]` et `bar-2` à `[-2160,0 2160x48]`, `top=True`. Les tuiles commencent sous la barre : première fenêtre de tuile à `[17,47 …]`, valeur prévue par le plan du lot 1 pour une zone de travail en y = 40.
  - `bt shot t10 0 0 3840 120 1920` : barre opaque, filet bas.
  - Agrandir un Bloc-notes sur chaque écran : il s'arrête sous la barre.
  - Alt+Tab : aucune fenêtre `bar-*` dans la liste (capture).
  - Laisser tourner 30 s : `berth.log` ne montre pas de `set_rect` en boucle.

- [ ] **Step 4: Commit** — `feat(app): one reserved top bar window per monitor`

---

### Task 11: Cycle de vie de la barre native, plein écran, redémarrage de l'Explorateur

**Files:**
- Create: `apps/berth/src-tauri/src/taskbar.rs`
- Modify: `apps/berth/src-tauri/src/{app.rs,main.rs,bar.rs}`, `docs/adr/0003-guard-process.md` (actions du lot 2)

**Interfaces:**
- Consumes: `NativeTaskbar`, `RestoreAction`, `restore_native_taskbar` (tâche 5), `ShellEvent::WindowObserved` et `ExplorerRestarted` (tâche 9), `Core::observe_window` (tâche 3), garde du lot 1.
- Produces: `taskbar::start(app)` et `taskbar::stop(app)`.

Cycle :
- **Démarrage.**
  1. Un marqueur en attente est appliqué (lot 1). Si la barre native avait été laissée cachée, elle revient avec l'état d'origine.
  2. `NativeTaskbar::hide()` rend `autohide_was`.
  3. Le marqueur est écrit avec, dans l'ordre : `RemoveAppBars { windows }` (handles des barres), `RebroadcastTaskbarCreated`, `ShowNativeTaskbar { autohide: autohide_was }`.
  4. Le marqueur est réécrit à chaque création ou fermeture de barre.
- **Sortie propre** (`quit`, fin de session) : barres détruites, `TrayHost` détruit (il rediffuse), `NativeTaskbar` détruit (il rend la barre), puis marqueur effacé.
- **`WindowObserved`** donne `core.observe_window`, puis `sync_and_publish_later`. `ForegroundChanged` non `own` donne aussi une observation.
- **`ExplorerRestarted`, décision A**, en plus de ce que fait déjà le lot 1 (tuiles resynchronisées et redescendues) :
  - `hide_again()` ;
  - `AppBar::reregister` puis `set_rect` pour chaque barre ;
  - `TrayHost::recollect()` après 1 s, le temps que l'Explorateur ait recréé sa zone.

- [ ] **Step 1: Banc — plein écran**
  - F11 dans Edge sur le portrait (`bt fg` d'abord) : `bt wins berth` → `bar-2 vis=False`, `bar-1 vis=True`.
  - Clic sur le principal : `bar-2` reste masquée. F11 encore : `bar-2 vis=True`.
  - Vidéo en plein écran (page de la tâche 9) sur le principal : même chose pour `bar-1`.
  - Pendant tout cela, `bt watchbar 15` : aucune apparition de la barre native de plus de 1000 ms.
  - Désactiver « Masquer la barre en plein écran » (par la commande, la page vient à la tâche 15) : F11 ne masque plus la barre.

- [ ] **Step 2: Banc — processus tué et démarrage suivant (Review Focus 1)**
  1. `bt wins berth` → application et garde.
  2. `taskkill /F` de l'application seule, puis attendre 2 s.
     Attendu : barre native visible avec son état d'origine (`bt taskbars`), `bt mon` → zones de travail sans réserve en haut, `berth.log` → `guard: parent exited, restored 3 action(s)`, plus de processus `berth`.
  3. Relancer Berth : barre native masquée de nouveau.
  4. `berth-win stop` sans garde (tuer le garde d'abord), relancer : le marqueur en attente est appliqué puis réécrit (journal).

- [ ] **Step 3: Banc — redémarrage de l'Explorateur (accord du propriétaire requis)** : `taskkill /F /IM explorer.exe`, puis `start explorer`. Attendre 10 s.
  - Barre native masquée, et ses apparitions pendant le redémarrage notées.
  - Barres de Berth en place, maximisation sous la barre.
  - Zone de notification de nouveau remplie.
  - Aucune boucle `ExplorerRestarted` dans le journal.

- [ ] **Step 4: Commit** — `feat(app): native taskbar lifecycle, fullscreen and Explorer restart`

---

### Task 12: Zone de notification, application active et état branchés

**Files:**
- Create: `apps/berth/src-tauri/src/{tray.rs,foreground.rs,status.rs}`, `apps/berth/src-tauri/src/commands/{mod.rs,widgets.rs,bar.rs,tray.rs,session.rs}` (remplace `commands.rs`)
- Modify: `apps/berth/src-tauri/src/{app.rs,main.rs}`, `capabilities/default.json`, `apps/berth/src/lib/ipc.ts`

**Interfaces:**
- Consumes: `TrayHost` (6), `app_info`, `act`, `app_windows`, `activate`, `run_session_action`, `recycle_bin_is_empty` (7), `StatusWatcher` (8), intentions de `Core` (3).
- Produces — commandes (arguments en `camelCase`) :
```
tray_pin(key: string, pinned: bool)
tray_click(key: string, button: "left" | "right" | "double")   // au curseur courant ; une clé absente est ignorée
tray_image(id: string) -> string | null                        // data URL, comme media_art
app_icon(id: string) -> string | null
app_action(action: "minimize" | "toggleMaximize" | "fullscreen" | "snapLeft" | "snapRight" | "close" | "quitApp" | "help")
app_windows() -> { id: number, title: string, current: boolean }[]
app_activate(id: number)                                       // refusé si la fenêtre n'est plus à l'application active
session_action(action: "openRecycleBin" | "emptyRecycleBin" | "lock" | "sleep" | "restart" | "shutDown")
recycle_bin_is_empty() -> boolean
open_quick_settings()                                          // Win+A ; repli ms-settings:sound selon le banc
```
`bar_panel`, `set_bar_pct` et `set_fullscreen_hides_bar` (tâche 10) passent dans `commands/bar.rs`.

Comportement :
- **`tray.rs`.**
  - Il tient la table `TrayKey → TrayIconId`. La clé se construit par `TrayKey::new(guid, exe_path, uid)` (tâche 2).
  - Les PNG sont gardés par identifiant d'image : empreinte des octets, URL `data:` faite une fois, même patron que `media/art.rs` du lot 1.
  - Chaque `TrayEvent` donne `core.set_tray(…)`. Le verrou n'est tenu que pour cet appel, jamais pendant l'envoi vers une application.
- **`foreground.rs`.**
  - Il garde la dernière fenêtre étrangère au premier plan (`own == false`). Si c'est le bureau, `ActiveApp` vaut `None` et la vue affiche « Bureau ».
  - `app_info` est lu hors verrou, sur le fil d'écoute, puis `core.set_active_app`.
  - `app_action` et `app_windows` agissent sur cette fenêtre ou son processus.
  - `app_activate` reçoit un identifiant tiré de la dernière liste rendue par `app_windows`, jamais un handle brut venu de la vue.
- **`status.rs`** : `StatusWatcher` → `core.set_status`.
- **`open_quick_settings`** : le banc décide entre Win+A et le repli, et l'ADR 0005 le note.

- [ ] **Step 1: Tests**

```rust
#[test] fn tray_key_maps_back_to_the_current_icon();          // après Upsert d'une même clé avec un nouveau hwnd, le clic part vers le nouveau
#[test] fn removed_icon_drops_its_key_and_image();
#[test] fn app_activate_refuses_an_id_from_an_older_list();
```
```ts
test('every bar command has an intent with its own argument names', …);   // ipc.ts
```

- [ ] **Step 2: Voir échouer, implémenter, relancer.**
- [ ] **Step 3: Banc**
  - L'instantané (journal du mode debug) liste les icônes et l'application active. Elle change quand `bt focus` passe d'une fenêtre à une autre.
  - `open_quick_settings` : capture du coin bas droit (`bt shot`). Les Paramètres rapides s'ouvrent ou non, ce qui choisit le comportement. Fermer par Échap après `bt fg`.

- [ ] **Step 4: Commit** — `feat(app): wire tray, active app and system status into the core`

---

### Task 13: Vue de la barre

**Files:**
- Create: `apps/berth/src/views/bar/{LeftMenus.tsx,Status.tsx,Clock.tsx,icons.tsx,bar.css}`, `apps/berth/src/views/bar/menus/{Popup.tsx,BerthMenu.tsx,AppMenu.tsx,WindowMenu.tsx,HelpMenu.tsx}`, tests à côté
- Modify: `apps/berth/src/views/bar/BarWindow.tsx` (tâche 10)

**Interfaces:**
- Consumes: `useSnapshot`, `intents` (tâche 12), `useNow` (lot 1).
- Produces: `BarWindow` (vue `?view=bar`), `Popup` (panneau sous un bouton, `role="menu"`, ferme sur Échap, clic extérieur, choix), `formatBarDate(now: Date): string` (« dim. 6 déc. »).

Contenu, d'après la maquette (`bar.css` reprend les mesures des contraintes globales ; racine en `zoom: barPct / 100`) :

```
[logo 16 corail] [icône 16 + Nom (600)] [Fenêtre] [Aide]        …        [chevron n] [épinglées] | [vol réseau batt] [dim. 6 déc.  14:32]
```

- **Menu Berth** (gauche 8 px, largeur 250, haut `round(32 × pct / 100) + 6`) :
  - « À propos de Berth » → `openSettings('about')`
  - « Réglages de Berth… » → `openSettings()`
  - filet
  - « Ouvrir la Corbeille »
  - « Vider la Corbeille… » (grisé si `recycleBinIsEmpty()`)
  - filet
  - « Verrouiller » avec `Win L` en encre 2
  - « Mettre en veille »
  - « Redémarrer… »
  - « Éteindre… »
  - filet
  - « Quitter Berth » → `quit()`
- **Menu de l'application**, ouvert par le nom (gauche sous le bouton, largeur 230) :
  - « Réduire »
  - « Agrandir »
  - « Plein écran » avec `F11`
  - « Ancrer à gauche » avec `Win ←`
  - « Ancrer à droite » avec `Win →`
  - filet
  - « Fermer la fenêtre » avec `Alt F4`
  - « Quitter l'application »
  - Sur le bureau, le nom est « Bureau », sans icône ni menu.
- **Menu « Fenêtre »**, décision B : une ligne par fenêtre de `appWindows()` (titre coupé), la courante avec un point corail de 8 px → `appActivate(id)`. Sans fenêtre : « Aucune fenêtre ».
- **Menu « Aide »**, décision A : « Aide de <Nom> » → `appAction('help')`.
- **Droite.**
  - Filet 1 × 14 px, marge 0 6.
  - Groupe d'état : bouton `.bb`, écart 12, trois pictogrammes de 16 px (trait 1,8). Libellé dynamique : « Centre de contrôle : volume 65 %, réseau par câble » (+ « , batterie 80 % » si elle existe ; « coupé », « Wi-Fi », « hors ligne » selon l'état) → `openQuickSettings()`.
  - Date en encre 2, heure 500 en chiffres tabulaires, rafraîchie à la minute pile.
- **Ouverture des menus.** Ouvrir un menu appelle `barPanel(true)` ; le fermer appelle `barPanel(false)`. Un seul menu ouvert à la fois. Survoler un autre bouton de la barre pendant qu'un menu est ouvert ouvre le sien, comme sur macOS.
- **Clavier.** Flèches dans les menus comme le menu des tuiles du lot 1. ←/→ passent d'un menu à l'autre.

- [ ] **Step 1: Tests**

```ts
test('formats the date as « dim. 6 déc. »', …);
test('shows the active app name and icon, « Bureau » without app', …);
test('Berth menu lists the lot 2 entries and no search or window switcher', …);
test('empty recycle bin disables « Vider la Corbeille… »', …);
test('app menu sends each action', …);                      // Réduire → minimize … Quitter l'application → quitApp
test('window menu lists windows and activates one', …);
test('opening a menu asks for the panel, closing gives it back', …);   // barPanel(true) puis barPanel(false)
test('status button label describes volume, network and battery', …);
test('no battery means no battery pictogram', …);
test('bar root zoom follows barPct', …);                    // 125 → zoom 1.25
```

- [ ] **Step 2: Voir échouer, implémenter, relancer.**
- [ ] **Step 3: Rendu réel** (`tools/render/shot.cjs`, vue `bar` avec instantané injecté) :
  - barre sombre et claire à l'échelle 2 ;
  - chaque menu ouvert ;
  - tailles 75, 100 et 150 %.
  Comparer à `berth-proto.dc.html` et `berth-proto-clair.dc.html`, et corriger tout écart.
- [ ] **Step 4: Banc**
  - `bt shot` de chaque barre.
  - Clic sur le logo : menu sous le logo, `bt fg` = `bar-*`. Échap : le premier plan revient à la fenêtre d'avant (`bt fg`).
  - « Réduire » sur un Bloc-notes actif : réduit.
  - Clic sur la barre sans menu : `bt fg` inchangé (pas de vol du premier plan).

- [ ] **Step 5: Commit** — `feat(bar): top bar view and its menus`

---

### Task 14: Vue de la zone de notification

**Files:**
- Create: `apps/berth/src/views/bar/tray/{Tray.tsx,TrayList.tsx,TrayIcon.tsx,useTrayDrag.ts}`, tests à côté
- Modify: `apps/berth/src/views/bar/BarWindow.tsx`

**Interfaces:**
- Consumes: `snapshot.bar.tray`, `intents.trayPin`, `trayClick`, `trayImage`, `barPanel`.
- Produces: `useTrayDrag()` → `{ dragging: TrayDrag | null; target: "bar" | "hidden" | null; start(event, key, from); }`.

D'après la maquette :
- **Chevron.** Bouton `.bb`, marge 0 6, encre 2. Chevron de 14 px, puis le nombre de masquées en 11 px, à gauche des épinglées. `aria-label` « Icônes masquées (n) », `aria-expanded`.
- **Liste compacte.** Juste sous le chevron (haut 30 px, largeur 220, marge 4, rayon 12). Une ligne de 28 px par icône masquée : icône de 16 px dans une case de 18, nom (`tip`, sinon nom de l'exécutable), poignée de six points en encre 2 à 60 %. Pas de texte d'aide, pas de bouton. Si tout est épinglé, la liste ne s'ouvre pas et le chevron montre 0. La maquette affiche « Toutes les icônes sont dans la barre. », mais la spec interdit le texte.
- **Épinglées.** Zone de 28 px de haut, au moins 28 de large, rayon 8. Chaque icône est un bouton `.bb` de marge 0 5, icône de 16, `title` et `aria-label` = nom.
- **Glisser.**
  - Événements pointeur, sans le glisser-déposer HTML. Le geste commence après 4 px de mouvement ; sous ce seuil, c'est un clic.
  - Pendant le geste, la zone d'arrivée porte `outline: 1px dashed var(--at-coral)` (mon choix sur la zone).
  - Lâcher dans la zone épinglée depuis la liste → `trayPin(key, true)`. Lâcher sur la liste ou le chevron depuis la barre → `trayPin(key, false)`. Lâcher ailleurs : rien.
- **Clics.** Clic gauche → `trayClick(key, 'left')` ; clic droit → `'right'` ; double clic → `'double'`. Depuis la liste, le clic ferme d'abord la liste, pour que le menu de l'application ne soit pas couvert.
- **Images.** `trayImage(id)`, gardées par identifiant ; carré de relief tant qu'il n'y en a pas.
- **Clavier.** Mes choix : Entrée/Espace, Maj+F10 / touche Menu, Alt+↑ / Alt+↓ ; consigne lue par `aria-description`.

- [ ] **Step 1: Tests**

```ts
test('chevron shows the hidden count and opens the compact list', …);
test('list rows have icon, name and grip, no other text', …);
test('dragging a list row onto the bar pins it and outlines the bar zone', …);
test('dragging a bar icon onto the chevron hides it and outlines chevron and list', …);
test('a press without 4 px of movement is a click, forwarded with its button', …);
test('dropping outside any zone changes nothing', …);
test('Alt+ArrowUp pins, Alt+ArrowDown hides, Enter clicks', …);
test('an icon without image shows the placeholder', …);
```

- [ ] **Step 2: Voir échouer, implémenter, relancer.**
- [ ] **Step 3: Rendu réel** : liste ouverte, puis glisser en cours (pointillés sur chaque cible), sombre et clair, comparé à la maquette.
- [ ] **Step 4: Banc**
  - Ouvrir la liste par `bt click` sur le chevron.
  - `bt drag` d'une ligne vers la zone épinglée : `settings.json` → la clé dans `trayPinned`, et l'icône dans la barre (capture).
  - `bt drag` de l'icône vers le chevron : elle revient dans la liste.
  - `bt rclick` sur l'icône Discord épinglée : `bt fg` montre son menu ; Échap.
  - `bt click` gauche sur une icône qui ouvre une fenêtre : la fenêtre vient au premier plan, puis la remettre dans son état.
  - Relancer Berth : l'épinglage est conservé.

- [ ] **Step 5: Commit** — `feat(bar): notification area with pin and hide by drag`

---

### Task 15: Réglages « Barre du haut » et « Fenêtres » ; menu des tuiles

**Files:**
- Create: `apps/berth/src/views/settings/pages/{TopBar.tsx,Windows.tsx}`, tests à côté
- Modify: `apps/berth/src/views/settings/Sidebar.tsx`, `apps/berth/src-tauri/src/windows.rs` (`SettingsPage::{TopBar, Windows}`, `"topbar"`, `"windows"`), `apps/berth/src/lib/ipc.ts` (`SettingsPage`), `apps/berth/src/views/settings/pages/General.tsx`

**Interfaces:**
- Consumes: `Range`, `Switch`, `Group` (lot 1, tâche 13), `setBarPct`, `setFullscreenHidesBar`.

Contenu :
- La barre latérale suit l'ordre de la maquette : Apparence, Barre du haut, Widgets, Fenêtres, Général, À propos. Dock reste absent jusqu'au lot 3.
- **Barre du haut** : titre « Barre du haut », sous-titre « La hauteur de la barre et de son contenu. » ; « Taille » de 75 à 150 %, pas de 5, valeur affichée « 100 % ».
- **Fenêtres** : titre « Fenêtres » ; interrupteur « Masquer la barre en plein écran », avec la description « F11 ou une vidéo en plein écran prennent tout l'écran. ».
- **Général** : le texte « Si Berth s'arrête, Windows reprend la main. » devient celui de la maquette : « Si Berth s'arrête, même brutalement, la barre des tâches de Windows revient. »
- **Menu des tuiles** (décision A) : inchangé. « Réglages… » ouvre la fenêtre Réglages ; « Quitter Berth » passe par la sortie propre de la tâche 11 et rend donc la barre native. Le test existant `remove sends widget_remove…` reste ; on ajoute un test de quitter.

- [ ] **Step 1: Tests**

```ts
test('top bar size slider sends set_bar_pct with steps of 5 from 75 to 150', …);
test('fullscreen switch reflects the snapshot and sends set_fullscreen_hides_bar', …);
test('sidebar lists pages in the mockup order without Dock', …);
test('tile menu still offers Réglages… and Quitter Berth', …);
```

- [ ] **Step 2: Voir échouer, implémenter, relancer** ; rendu réel des deux pages en sombre et clair.
- [ ] **Step 3: Banc** : taille 150 %.
  - `bt wins berth` → `bar-1` 60 px, `bar-2` 72 px.
  - `bt mon` → zones de travail en y = 60 et 72 ; les tuiles descendent d'autant, sans chevauchement.
  - Retour à 100 % : 40 et 48.
- [ ] **Step 4: Commit** — `feat(settings): top bar and windows pages`

---

### Task 16: Recette du lot et documentation

**Files:**
- Create: `docs/recette/lot-2.md`
- Modify: `README.md`, `crates/berth-shell/README.md`, `crates/berth-core/README.md`, `apps/berth/README.md`, `CLAUDE.md` (s'il faut : rien n'y change a priori), `docs/superpowers/specs/2026-12-06-berth-shell-design.md` (« Faits techniques » : ce que le lot 2 a mesuré ; « Ouvert » : point 4 tranché)

- [ ] **Step 1:** `tools/check.sh` passe ; `cargo doc --workspace --no-deps` et TypeDoc sans avertissement.
- [ ] **Step 2:** `tools/win/berth-win tauri build` ; installeur copié dans `C:\Users\Desan\Downloads`. Seul le propriétaire le lance.
- [ ] **Step 3:** Rejouer au banc, sur le build de release, les scénarios des tâches 10, 11, 13, 14 et 15, et ceux du lot 1 qui touchent la barre : tuiles sous la barre, Win+D, glisser vers le portrait. Ajouter :
  - un écran débranché puis rebranché, si le propriétaire le fait : sa barre disparaît puis revient, la réserve suit ;
  - le changement d'échelle à chaud du portrait (150 → 125 %, puis retour) : la barre passe de 48 à 40 px.
- [ ] **Step 4:** Écrire `docs/recette/lot-2.md` : un tableau scénario / attendu / observé / capture. Y mettre aussi la liste franche de ce qui n'a pas été vérifié : jeu en plein écran exclusif, mise en veille réelle, verrouillage, redémarrage et extinction réels, session à distance, processus élevés (une icône d'un processus administrateur, `ChangeWindowMessageFilterEx` non mesuré).
- [ ] **Step 5:** Commit — `docs: lot 2 acceptance run`. Remettre au propriétaire l'installeur, la recette et les captures, avec les quatre décisions telles qu'appliquées.
