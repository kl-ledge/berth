# Lot 4 : centre de contrôle — plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Le groupe volume / réseau / batterie de la barre ouvre un centre de contrôle sous la barre, à droite : connexions, mode sombre, ne pas déranger, son (volume, sortie audio, deux liens vers Windows) et luminosité de l'écran.

**Architecture:** Le panneau est un panneau de la barre, comme la liste de la zone de notification : la fenêtre de la barre s'agrandit vers le bas (`open_rect`), le panneau est dessiné dans sa vue web et ferme comme un menu. Les lectures (sorties audio, Bluetooth, thème, ne pas déranger) rejoignent le fil d'état de `berth-shell` et arrivent au cœur dans `StatusView` ; les actions passent par ce même fil (COM et WinRT y vivent). La luminosité DDC/CI, lente, a son propre fil « le dernier gagne » et arrive au cœur écran par écran.

**Tech Stack:** Rust (crate `windows` 0.62, Tauri 2), React 19, Vitest, Playwright pour les rendus.

**Spec:** `docs/superpowers/specs/2026-12-06-berth-shell-design.md`, sections « Centre de contrôle », « Barre du haut », « Surfaces », « Ouvert » (luminosité DDC/CI). Maquettes : `docs/mockups/berth-proto.dc.html` et `berth-proto-clair.dc.html` (bloc `openCc`).

## Global Constraints

- `CLAUDE.md` s'applique en entier : `unsafe` et Win32 seulement dans `berth-shell` ; une commande Tauri valide, appelle, renvoie ; un fichier ≤ ~300 lignes ; `//!`, `///`, `# Errors/# Panics/# Safety` ; TSDoc sur chaque export ; textes affichés en français, code en anglais.
- Panneau : 364 px de large, sous la barre, à droite (8 px du bord, comme la maquette), rayon 22, padding 10, écart 10 entre modules ; module : fond encre à 6 % (sombre `#f3eee60f`) / 4 % (clair `#251e140a`), rayon 14, sans bord.
- Pastille : ronde 32 px, pictogramme 16 px trait 1,8 ; active : corail, encre `#250e0a` (sombre) / `#fffefb` (clair) ; inactive : encre à 10 % (sombre) / 8 % (clair).
- Curseur épais : 28 px de haut, rayon 14, remplissage corail jusqu'au centre du bouton (`14px + (100% - 28px) * v`), piste vide encre à 10 % / 8 %, bouton blanc de 28 px, pictogramme 16 px à gauche (x 8, y 6), foncé dès 14 %.
- Liens du module Son, toujours visibles : « Mélangeur de volume » → `ms-settings:apps-volume`, « Paramètres du son » → `ms-settings:sound`.
- Libellés : « Réseau » (« Par câble », « Wi-Fi », « Hors ligne », « Inconnu »), « Bluetooth » (« Activé », « Désactivé », « Indisponible »), « Mode sombre », « Ne pas déranger », « Son », « Luminosité ».
- La surface du panneau suit R19 comme les menus de la barre au lot 2 : opaque en opaque et en translucide, parure du verre liquide sur fond plein en verre liquide (voir Ruling 1, tâche 8b).
- « Mouvement réduit » : pas de transition.
- Windows du propriétaire : la luminosité ne se change pas pour de vrai (lecture, ou écriture de sa valeur actuelle).

## Rulings (tranchés en autonomie, recopiés au registre)

1. (Amendé le 2026-12-07, tâche 8b.) Le panneau suit R19 comme les menus du lot 2 : la fenêtre retire l'acrylique tant qu'un panneau est ouvert ; translucide = panneau opaque, verre liquide = parure sur fond plein. Avant l'amendement : « panneau opaque quel que soit le réglage » — coût : un vrai panneau translucide demandera sa propre fenêtre.
2. La pastille Réseau ne bascule rien : elle ouvre `ms-settings:network-status` — couper le réseau depuis une barre est un piège, la maquette la fige — coût : un clic de plus pour couper le Wi-Fi.
3. Pas de nom de réseau Wi-Fi — lire le SSID demande l'autorisation de localisation depuis Windows 11 24H2 — coût : l'état dit « Wi-Fi » sans nom.
4. Sortie par défaut changée par `IPolicyConfig` (non documentée, utilisée par EarTrumpet et SoundSwitch), pour les trois rôles — pas d'API publique — coût : une build de Windows peut la casser ; l'échec est journalisé et la liste reste juste.
5. Ne pas déranger lu (écriture mesurée sans effet à la tâche 1) par l'état WNF `WNF_SHEL_QUIETHOURS_ACTIVE_PROFILE_CHANGED` (0 = désactivé, 1 = prioritaire, 2 = alarmes) via `ntdll` — pas d'API publique. Si la mesure de la tâche 1 montre que l'écriture n'agit pas, la pastille ouvre `ms-settings:notifications` et montre l'état lu — coût : pastille en lecture seule.
6. Mode sombre : écrire `AppsUseLightTheme` et `SystemUsesLightTheme` (HKCU `…\Themes\Personalize`) puis diffuser `WM_SETTINGCHANGE` « ImmersiveColorSet » — c'est ce que fait Paramètres ; Berth suit déjà `prefers-color-scheme` — coût : une application qui n'écoute pas ce message garde son thème jusqu'à sa relance.
7. Glisser le curseur de volume rétablit le son coupé — comme les Paramètres rapides de Windows 11 ; pas de bouton muet dans la maquette — coût : couper le son reste à la touche du clavier.
8. Luminosité : celle de l'écran dont la barre a ouvert le panneau, par DDC/CI (`dxva2`) ; lue au démarrage, à chaque changement d'écrans et à chaque ouverture du panneau ; un écran sans DDC/CI montre « Indisponible sur cet écran » et un curseur désactivé — coût : pas de luminosité d'écran de portable (WMI) dans ce lot ; la machine n'en a pas.
9. Le groupe d'état devient un seul bouton « Centre de contrôle » (maquette) ; la commande `open_status_settings` et `SettingsPage::Battery` disparaissent — décision 5 du lot 2, « en attendant le lot 4 » — coût : la batterie n'a plus de lien direct vers ses Paramètres.
10. `PANEL_HEIGHT` passe de 480 à 560 px logiques — panneau ~342 px plus la liste des sorties (5 lignes visibles, puis défilement) — coût : la zone transparente sous la barre ouverte est plus haute.
11. Bluetooth : `Windows.Devices.Radios` ; accès refusé ou pas de radio → la pastille est désactivée (« Indisponible ») ; un refus à l'écriture est journalisé (la pastille relit l'état) — coût : un clic qui semble sans effet en cas de refus rare.
12. Le panneau est un `role="dialog"` (pas un menu : il contient des curseurs) ; Échap ou un appui hors du panneau le ferment ; Tab circule à l'intérieur — coût : aucun.

## Review Focus

1. Aucune sortie audio (pilote absent, tout débranché) : le module Son dit « Aucune sortie », curseur désactivé, liste vide, liens toujours là — test dans la tâche 7.
2. Liste des sorties longue (SteelSeries Sonar en crée six) : cinq lignes visibles puis défilement, le panneau ne déborde pas de `open_rect` — test dans la tâche 7.
3. Sortie par défaut qui disparaît pendant que la liste est ouverte (casque débranché) : la liste suit l'instantané, aucune ligne cochée fantôme — test dans la tâche 7.
4. Curseur glissé pendant qu'un instantané arrive : la valeur affichée ne saute pas en arrière tant que le pointeur est enfoncé — test dans la tâche 7.
5. Écran qui disparaît pendant une écriture de luminosité, ou écran sans DDC/CI : pas de blocage du fil, état « Indisponible » — test dans la tâche 5.

---

### Task 1: Sonde de mesure sur Windows (lecture seule)

Faite par le contrôleur, pas par un sous-agent : elle touche la machine du propriétaire.

**Files:**
- Create: `crates/berth-shell/examples/probe/control.rs`
- Modify: `crates/berth-shell/examples/probe/main.rs` (sous-commande `control`)
- Modify: `crates/berth-shell/Cargo.toml` (fonctionnalités `Devices_Radios`, `Win32_Devices_Display`, `Win32_UI_Shell_PropertiesSystem`, `Win32_Devices_FunctionDiscovery`)

- [ ] **Step 1:** `probe control` imprime : chaque sortie active (`EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)`, id et `PKEY_Device_FriendlyName`) et la sortie par défaut ; les radios (`Radio::GetRadiosAsync`, genre et état) ; `AppsUseLightTheme` / `SystemUsesLightTheme` ; l'état WNF de ne pas déranger (`NtQueryWnfStateData`) ; pour chaque écran, `GetPhysicalMonitorsFromHMONITOR` puis `GetMonitorBrightness` (min, courant, max) et le temps de l'appel.
- [ ] **Step 2:** `tools/win/berth-win cargo run -p berth-shell --example probe -- control` ; consigner la sortie dans le registre `.superpowers/sdd/lot-4.md`. Écritures mesurées seulement avec remise en état immédiate : ne pas déranger (basculer, relire, remettre), mode sombre (idem), luminosité (écrire la valeur lue). Bluetooth : lecture seule (couper la radio déconnecterait les appareils du propriétaire). Décider ici Ruling 5 (WNF en écriture ou non). **Fait :** écriture WNF sans effet sur le réglage de Windows → lecture seule.
- [ ] **Step 3:** Commit `chore(probe): measure the control center's sources`.

### Task 2: Le cœur connaît le centre de contrôle

**Files:**
- Modify: `crates/berth-core/src/bar/status.rs`, `crates/berth-core/src/bar/mod.rs`
- Create: `crates/berth-core/src/bar/brightness.rs`
- Modify: `crates/berth-core/src/core/bar.rs`, `crates/berth-core/src/core/mod.rs`, `crates/berth-core/src/snapshot.rs`, `crates/berth-core/src/bar/geometry.rs` (`PANEL_HEIGHT = 560.0`, test `open_rect` : 740 et 888)
- Modify: `crates/berth-core/tests/fixtures/snapshot.json`, `packages/widgets/src/snapshot.ts` (types et garde `isStatus`/`isBar`), `apps/berth/src/lib/snapshot.test.ts`
- Test: `crates/berth-core/src/core/bar_tests.rs`, `crates/berth-core/src/bar/brightness.rs` (module de tests)

**Interfaces:**
- Produces (Rust, sérialisé en camelCase) :
  - `StatusView` gagne `outputs: Vec<OutputView>`, `bluetooth: Toggle`, `dark_mode: Option<bool>`, `dnd: Option<bool>`.
  - `OutputView { id: String, name: String, current: bool }`.
  - `enum Toggle { Absent, On, Off }` sérialisé `"absent" | "on" | "off"`.
  - `enum Brightness { Reading, Unsupported, Level { percent: u8 } }` avec `#[serde(tag = "kind")]` → `{"kind":"reading"}`, `{"kind":"unsupported"}`, `{"kind":"level","percent":40}`.
  - `MonitorBrightness { monitor: MonitorId, brightness: Brightness }`.
  - `BarView` gagne `brightness: Vec<MonitorBrightness>` (un par écran connecté, dans l'ordre des écrans ; `Reading` tant que rien n'est lu).
  - `Core::set_brightness(&mut self, monitor: &MonitorId, brightness: Brightness)` ; ignoré pour un écran inconnu.
  - `berth_core::bar::brightness::{percent_of(min: u32, current: u32, max: u32) -> u8, raw_of(min: u32, max: u32, percent: u8) -> u32}`.
- Produces (TS) : types `OutputView`, `Toggle`, `Brightness`, `MonitorBrightness` exportés par `@berth/widgets`.

- [ ] **Step 1: Tests qui échouent** (`bar_tests.rs`, `brightness.rs`) :
  - `brightness_starts_reading_for_each_monitor` : deux écrans → `snapshot().bar.brightness` = deux entrées `Reading`, dans l'ordre des écrans.
  - `set_brightness_updates_one_monitor_and_ignores_unknown_ones`.
  - `brightness_of_a_monitor_that_left_is_dropped_and_returns_as_reading` (via `set_monitors`).
  - `percent_of_maps_the_ddc_range` : `percent_of(0, 50, 100) == 50`, `percent_of(20, 20, 120) == 0`, `percent_of(0, 37, 75) == 49`, `percent_of(10, 10, 10) == 0` (plage vide), `percent_of(0, 200, 100) == 100` (au-delà, borné).
  - `raw_of_is_the_inverse_rounded` : `raw_of(0, 100, 50) == 50`, `raw_of(20, 120, 100) == 120`, `raw_of(0, 75, 49) == 37`, `raw_of(10, 10, 80) == 10`.
  - `status_view_serializes_the_control_fields` : JSON exact avec `outputs`, `bluetooth: "off"`, `darkMode: true`, `dnd: null`.
- [ ] **Step 2:** `tools/win/berth-win cargo test -p berth-core` → échec (types absents).
- [ ] **Step 3:** Implémenter. Le statut initial du cœur : `outputs: []`, `bluetooth: Absent`, `dark_mode: None`, `dnd: None`.
- [ ] **Step 4:** `BERTH_BLESS=1` pour réécrire la fixture, la relire, puis `cargo test -p berth-core` → PASS ; `pnpm -r test` (la garde TS lit la même fixture) → PASS.
- [ ] **Step 5:** Commit `feat(core): carry the control center's readouts and each screen's brightness`.

### Task 3: Sorties audio et volume, et le canal d'actions du fil d'état

**Files:**
- Modify: `crates/berth-shell/src/status/audio.rs` (lecture des sorties, volume, sortie par défaut)
- Create: `crates/berth-shell/src/status/policy.rs` (interface `IPolicyConfig`, Ruling 4)
- Create: `crates/berth-shell/src/status/control.rs` (enum `Control` et son exécution sur le fil)
- Modify: `crates/berth-shell/src/status/mod.rs`, `crates/berth-shell/src/status/watcher.rs`, `crates/berth-shell/src/lib.rs`

**Interfaces:**
- Produces :
  - `SystemStatus` perd `Copy` et gagne `outputs: Vec<AudioOutput>`, `bluetooth: Option<bool>`, `dark_mode: Option<bool>`, `dnd: Option<bool>` (ces trois-là restent `None` jusqu'à la tâche 4).
  - `pub struct AudioOutput { pub id: String, pub name: String, pub default: bool }`.
  - `pub enum Control { SetVolume(u8), SetOutput(String), SetBluetooth(bool), SetDarkMode(bool) }` (les deux derniers sans effet jusqu'à la tâche 4, journalisés).
  - `StatusWatcher::control(&self, control: Control)` : envoie sur un `mpsc::Sender` gardé par le watcher puis poste `WM_CONTROL` ; ne bloque jamais ; le fil exécute puis relit (un avis `WM_STATUS`).
  - `StatusWatcher` reste `Send + Sync` (il est dans l'état de Tauri).
- `SetVolume(p)` : `SetMasterVolumeLevelScalar(p/100)` borné à 100 ; si la sortie est coupée et `p > 0`, `SetMute(false)` (Ruling 7).
- `SetOutput(id)` : `IPolicyConfig::SetDefaultEndpoint` pour `eConsole`, `eMultimedia`, `eCommunications` ; un id inconnu ne fait rien et se journalise.
- Ordre des sorties : celui de l'énumération de Windows.

- [ ] **Step 1: Tests qui échouent** (module de tests de `audio.rs`, sur Windows) : `volume_scalar_of_clamps_to_one` (`volume_scalar_of(100) == 1.0`, `(150) == 1.0`, `(37)` à 1e-6 près de 0.37) ; `unmute_needed_only_when_raising_a_muted_output` (`unmute_needed(true, 10) == true`, `(true, 0) == false`, `(false, 10) == false`). Ce sont deux fonctions pures, `fn volume_scalar_of(percent: u8) -> f32` et `fn unmute_needed(muted: bool, percent: u8) -> bool`.
- [ ] **Step 2:** `tools/win/berth-win cargo test -p berth-shell` → échec.
- [ ] **Step 3:** Implémenter. `IPolicyConfig` se déclare avec `#[windows_core::interface("f8679f50-850a-41cf-9c72-430f290290c8")]`, coclasse `870af99c-171d-4f9e-af0d-e63df40c2bc9` ; seules les méthodes jusqu'à `SetDefaultEndpoint` (dixième de la vtable) sont déclarées, les précédentes en emplacements réservés. Source à citer : EarTrumpet (`PolicyConfigClient`).
- [ ] **Step 4:** Étendre `examples/probe/status.rs` pour imprimer `outputs` ; `cargo test -p berth-shell` et `cargo clippy --workspace --all-targets -- -D warnings` → PASS.
- [ ] **Step 5:** Commit `feat(shell): list audio outputs, set the volume and the default output`.

### Task 4: Bluetooth, mode sombre et ne pas déranger

**Files:**
- Create: `crates/berth-shell/src/status/radio.rs`, `crates/berth-shell/src/status/theme.rs`, `crates/berth-shell/src/status/quiet.rs`
- Modify: `crates/berth-shell/src/status/watcher.rs` (lecture des trois ; `WM_SETTINGCHANGE` sur la fenêtre du fil poste `WM_STATUS`), `crates/berth-shell/src/status/control.rs`

**Interfaces:**
- Consumes : `Control`, `SystemStatus` (tâche 3).
- `radio.rs` : `Radios::new() -> Result<Radios>` (demande l'accès `Radio::RequestAccessAsync`, garde la radio Bluetooth et s'abonne à `StateChanged` → avis) ; `read(&self) -> Option<bool>` (`None` sans radio ou accès refusé) ; `set(&self, on: bool) -> bool` (faux si refusé).
- `theme.rs` : `read() -> Option<bool>` (vrai = sombre, d'après `AppsUseLightTheme == 0`) ; `set(dark: bool)` écrit les deux valeurs puis `SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, 0, "ImmersiveColorSet", SMTO_ABORTIFHUNG, 1000)`. Ruling 6.
- `quiet.rs` : `read() -> Option<bool>` (profil ≠ 0), lecture seule : la tâche 1 a mesuré que `NtUpdateWnfStateData` change l'état WNF sans changer le réglage de Windows (Ruling 5). `Control::SetDnd` est retiré de l'enum de la tâche 3. `NtQueryWnfStateData` lié par `windows_link::link!("ntdll.dll" …)` ; nom d'état `0x0D83063EA3BF1C75`.
- Fonctions pures testées : `fn dark_from_registry(apps_light: Option<u32>) -> Option<bool>` ; `fn quiet_on(profile: u32) -> bool`.

- [ ] **Step 1: Tests qui échouent** : `dark_from_registry(Some(0)) == Some(true)`, `(Some(1)) == Some(false)`, `(None) == None` ; `quiet_on(0) == false`, `quiet_on(1) == true`, `quiet_on(2) == true`.
- [ ] **Step 2:** `cargo test -p berth-shell` → échec.
- [ ] **Step 3:** Implémenter ; chaque `unsafe` porte son `// SAFETY:` et chaque contrainte Windows sa source.
- [ ] **Step 4:** `cargo test -p berth-shell`, clippy → PASS ; `probe status` imprime les trois valeurs.
- [ ] **Step 5:** Commit `feat(shell): read and switch Bluetooth, dark mode and do not disturb`.

### Task 5: Luminosité DDC/CI, le dernier gagne

**Files:**
- Create: `crates/berth-shell/src/brightness/mod.rs` (fil et file), `crates/berth-shell/src/brightness/ddc.rs` (appels `dxva2`), `crates/berth-shell/src/brightness/queue.rs` (file pure)
- Modify: `crates/berth-shell/src/lib.rs`

**Interfaces:**
- `berth-shell` ne dépend pas de `berth-core` : `ddc.rs` renvoie `(min, current, max)` brut et reçoit une valeur brute ; la conversion en pourcentage se fait côté app avec `berth_core::bar::brightness` (tâche 6).
- Produces :
  - `pub enum DdcReading { Unsupported, Raw { min: u32, current: u32, max: u32 } }`.
  - `pub struct BrightnessWorker` ; `BrightnessWorker::spawn(on_read: impl Fn(String, DdcReading) + Send + 'static) -> std::io::Result<BrightnessWorker>` (le `String` est l'id d'écran de `Monitor::id`) ; `read(&self, monitor: String)` ; `write(&self, monitor: String, raw: u32)` ; aucun ne bloque.
  - `queue.rs` : `struct Queue` avec `push(&mut self, job: Job)`, `pop(&mut self) -> Option<Job>` ; `enum Job { Read(String), Write(String, u32) }`. Une écriture remplace l'écriture en attente du même écran ; une lecture en attente du même écran n'est pas doublée ; ordre d'arrivée entre écrans.
  - Après une écriture, le fil relit l'écran et appelle `on_read`.
- Un écran introuvable (débranché) ou sans DDC/CI → `DdcReading::Unsupported`. Les poignées physiques sont libérées (`DestroyPhysicalMonitors`) après chaque tâche.

- [ ] **Step 1: Tests qui échouent** (`queue.rs`) : `a_write_replaces_the_pending_write_of_its_screen` (Write(a,10), Write(a,20) → un seul Write(a,20)) ; `writes_of_two_screens_both_stay_in_order` ; `a_pending_read_is_not_doubled` ; `a_read_after_a_pending_write_stays_behind_it`.
- [ ] **Step 2:** `cargo test -p berth-shell` → échec.
- [ ] **Step 3:** Implémenter ; le fil attend sur un `Condvar` ; `Drop` arrête et rejoint le fil.
- [ ] **Step 4:** `cargo test`, clippy → PASS ; `probe control` réutilise `ddc.rs` pour lire.
- [ ] **Step 5:** Commit `feat(shell): read and write screen brightness over DDC/CI on its own thread`.

### Task 6: Relier au cœur et commandes du centre de contrôle

**Files:**
- Modify: `apps/berth/src-tauri/src/status.rs` (nouveaux champs de `status_view`)
- Create: `apps/berth/src-tauri/src/brightness.rs` (démarre le worker, convertit, relit à chaque changement d'écrans)
- Create: `apps/berth/src-tauri/src/commands/control.rs`
- Modify: `apps/berth/src-tauri/src/commands/bar.rs` (retire `open_status_settings` et `StatusTarget`), `apps/berth/src-tauri/src/commands/mod.rs`, `apps/berth/src-tauri/src/app.rs` (enregistrement, démarrage), `apps/berth/src-tauri/src/bar.rs` (`monitor_of(label) -> Option<MonitorId>`), `apps/berth/src-tauri/src/bar/window.rs` (URL `index.html?view=bar&monitor=<id encodé>`), `apps/berth/src-tauri/capabilities/bar.json`
- Modify: `crates/berth-shell/src/system_settings.rs` (pages)
- Modify: `apps/berth/src/lib/ipc.ts` (intents)

**Interfaces:**
- Consumes : tâches 2 à 5.
- `SettingsPage` devient `Sound`, `VolumeMixer` (`ms-settings:apps-volume`), `Network` (`ms-settings:network-status`), `Bluetooth` (`ms-settings:bluetooth`), `Notifications` (`ms-settings:notifications`) ; `Battery` retiré (Ruling 9).
- Commandes (toutes `async`, aucune logique) :
  - `set_volume(percent: u8)` → borne à 100, puis `watcher.control(SetVolume)`.
  - `set_audio_output(id: String)` → `SetOutput`.
  - `set_bluetooth(on: bool)`, `set_dark_mode(on: bool)`.
  - `set_brightness(window: WebviewWindow, percent: u8)` : moniteur de la barre appelante (`bar::monitor_of`, via `bar::later` car le registre est sur le fil principal), dernière lecture `Raw` connue → `raw_of` → `worker.write` ; rien si l'écran est `Unsupported` ou pas encore lu.
  - `read_brightness(window: WebviewWindow)` : `worker.read` pour l'écran de la barre appelante.
  - `open_system_page(page: SystemPage)` avec `enum SystemPage { Sound, VolumeMixer, Network, Bluetooth, Notifications }` désérialisé en camelCase (`"volumeMixer"`…), tout autre texte refusé.
- `brightness.rs` garde, par écran, la dernière lecture brute (pour `raw_of`) et pousse `Core::set_brightness` + `sync_and_publish_later`.
- TS : `intents.setVolume(percent)`, `setAudioOutput(id)`, `setBluetooth(on)`, `setDarkMode(on)`, `setBrightness(percent)`, `readBrightness()`, `openSystemPage(page: SystemPage)` ; `StatusTarget` et `openStatusSettings` retirés.

- [ ] **Step 1: Tests qui échouent** (dans `commands/control.rs` et `status.rs`) : `system_pages_map_to_their_settings_page` (les cinq) ; `unknown_system_pages_are_rejected` (`"battery"`, `"Sound"`, `1`) ; `a_reading_carries_outputs_and_toggles` (`status_view` d'un `SystemStatus` avec deux sorties dont la seconde par défaut, `bluetooth: None` → `Toggle::Absent`, `Some(true)` → `On`) ; dans `brightness.rs` : `a_raw_reading_becomes_a_level` et `unsupported_stays_unsupported` (fonction pure `fn view_of(reading: &DdcReading) -> Brightness`).
- [ ] **Step 2:** `cargo test -p berth` → échec.
- [ ] **Step 3:** Implémenter ; supprimer l'ancien test `status_targets_map_to_their_settings_page`.
- [ ] **Step 4:** `tools/check.sh` (Rust, puis `tsc`, ESLint, Vitest ; `Status.tsx` est adapté à la tâche 7, d'ici là il appelle `openSystemPage("sound")` pour compiler) → PASS.
- [ ] **Step 5:** Commit `feat(app): control center commands, brightness per bar's screen`.

### Task 7: La vue du centre de contrôle

**Files:**
- Create: `apps/berth/src/views/bar/control/ControlCenter.tsx` (panneau, clavier, fermeture), `Connections.tsx` (Réseau, Bluetooth, Mode sombre, Ne pas déranger), `Chip.tsx` (pastille), `ThickSlider.tsx`, `SoundModule.tsx` (titre, sortie, liste, curseur, liens), `BrightnessModule.tsx`, `control.css`, `labels.ts` (libellés purs)
- Test: `apps/berth/src/views/bar/control/ControlCenter.test.tsx`, `SoundModule.test.tsx`, `ThickSlider.test.tsx`, `labels.test.ts`
- Modify: `apps/berth/src/views/bar/Status.tsx` (un bouton), `Status.test.tsx`, `useOpenMenu.ts` (`BarMenu` gagne `"control"`), `BarWindow.tsx` (passe `menus`, `monitor` lu de l'URL), `apps/berth/src/views/bar/testing.tsx` (instantané de test avec sorties et luminosité)

**Interfaces:**
- Consumes : intents de la tâche 6, types de la tâche 2.
- `Status({ status, menus })` : un bouton `bb`, `aria-haspopup="dialog"`, `aria-expanded`, `aria-label` « Centre de contrôle : <son>, <réseau>[, <batterie>] » (ex. « Centre de contrôle : volume 65 %, réseau par câble »), écart de 12 px entre pictogrammes ; clic → `show("control", event.detail === 0)` ou `close()` ; ↓ ouvre au clavier.
- `ControlCenter({ status, brightness, top, focusFirst, onClose })` : `role="dialog"`, `aria-label="Centre de contrôle"`, `position: fixed; right: 8px; top` = bas de la barre + 6, largeur 364 ; à l'ouverture appelle `intents.readBrightness()` ; Échap ferme ; Tab / Maj+Tab bouclent dans le panneau ; un appui hors du panneau ferme, sauf sur `[aria-haspopup]` de la barre.
- `labels.ts` : `networkLabel(n: NetworkView): string`, `bluetoothLabel(t: Toggle): string`, `statusButtonLabel(s: StatusView): string`.
- `ThickSlider({ label, labelId?, value, disabled, icon, onInput })` : `input type=range` 0–100 pas 1 ; affiche une valeur locale pendant que le pointeur est enfoncé ou que la touche est tenue, et reprend `value` au relâchement ; `onInput` envoyé à chaque changement, au plus une fois par image (`requestAnimationFrame`) ; `--v` porte la position pour le dégradé ; pictogramme foncé quand la valeur ≥ 14.
- Pastille Réseau → `openSystemPage("network")` puis ferme ; Bluetooth → `setBluetooth(!on)`, désactivée si `absent` ; Mode sombre → `setDarkMode(!dark)` ; Ne pas déranger → `openSystemPage("notifications")` puis ferme (Ruling 5) ; la pastille montre l'état lu. `aria-pressed` sur les bascules.
- Son : bouton de sortie `aria-expanded`, nom de la sortie courante (« Aucune sortie » sans sortie) ; liste `role="listbox"`, options `role="option"` `aria-selected`, point corail sur la courante, au plus 5 lignes de 28 px visibles puis défilement ; choisir → `setAudioOutput(id)` et replie la liste. Liens → `openSystemPage("volumeMixer" | "sound")` puis ferme le panneau.
- Luminosité : `Level` → curseur ; `Reading` → curseur désactivé à 0 avec « Lecture… » ; `Unsupported` → curseur désactivé et ligne « Indisponible sur cet écran ».

- [ ] **Step 1: Tests qui échouent** :
  - `labels.test.ts` : `networkLabel({kind:"wired"}) === "Par câble"`, wifi → « Wi-Fi », offline → « Hors ligne », unknown → « Inconnu » ; `bluetoothLabel("absent") === "Indisponible"` ; `statusButtonLabel` = « Centre de contrôle : volume 65 %, réseau par câble » et, muet avec batterie, « Centre de contrôle : volume coupé, réseau Wi-Fi, batterie 80 % ».
  - `Status.test.tsx` : un seul bouton nommé ainsi ; clic → `bar_panel(true)` et le dialogue « Centre de contrôle » apparaît ; second clic → `bar_panel(false)`.
  - `ControlCenter.test.tsx` : Échap ferme ; appui dehors ferme ; Tab depuis le dernier contrôle revient au premier ; Bluetooth `off` → clic envoie `set_bluetooth {on:true}` ; `absent` → `aria-disabled` et aucun envoi ; Réseau → `open_system_page {page:"network"}` puis fermeture ; ouverture → `read_brightness` envoyé une fois.
  - `SoundModule.test.tsx` : sans sortie → « Aucune sortie », curseur désactivé, liens présents (Review Focus 1) ; 7 sorties → liste avec classe de défilement et hauteur max 5 × 28 (Review Focus 2) ; choisir une sortie → `set_audio_output {id}` et liste repliée ; nouvel instantané sans la sortie courante → aucune option `aria-selected="true"` (Review Focus 3) ; « Mélangeur de volume » → `open_system_page {page:"volumeMixer"}`.
  - `ThickSlider.test.tsx` : `pointerdown`, `input` à 40, nouvelle prop `value` 70 → affiche 40 ; `pointerup` → affiche 70 (Review Focus 4) ; `disabled` → aucun `onInput`.
- [ ] **Step 2:** `pnpm --filter @berth/app test` → échec.
- [ ] **Step 3:** Implémenter d'après la maquette (bloc `openCc`), couleurs par jetons (`--at-ink`, `--at-coral`) et `color-mix`, thèmes sombre et clair ; `@media (prefers-reduced-motion: reduce)` retire la transition des pastilles ; `forced-colors` garde contours et état.
- [ ] **Step 4:** `pnpm -r exec tsc --noEmit`, `pnpm exec eslint .`, `pnpm -r test` → PASS.
- [ ] **Step 5:** Commit `feat(bar): the control center under the status group`.

### Task 8: Rendus réels et documentation

**Files:**
- Modify: `tools/render/bar.cjs` (états : centre ouvert, liste des sorties ouverte, luminosité indisponible ; sombre et clair)
- Create: `docs/adr/0008-control-center.md` (numéroté 0007 dans le lot, renuméroté à l’intégration) (panneau dans la fenêtre de la barre ; `IPolicyConfig` ; WNF ; DDC/CI ; panneau opaque)
- Modify: `docs/adr/0005-top-bar-appbars-and-native-taskbar.md` (la décision 5 est remplacée), `crates/berth-shell/README.md`, `crates/berth-core/README.md`, `apps/berth/README.md`

- [ ] **Step 1:** `pnpm --filter @berth/app build` puis `node tools/render/bar.cjs /tmp/…/dark dark` et `… light light` ; regarder chaque PNG contre la maquette (largeur 364, rayons, pastilles, curseurs, écarts) ; corriger la vue jusqu'à conformité.
- [ ] **Step 2:** Écrire l'ADR et les README ; `cargo doc` et la génération TypeDoc sans avertissement.
- [ ] **Step 3:** Commit `docs: control center ADR, renders and READMEs`.

### Task 9: Recette sur Windows

Faite par le contrôleur : banc demandé à Nova (« banc ? »), réglages de debug sauvegardés, Berth installé arrêté s'il gêne puis relancé, état de référence remis, « banc libre ».

**Files:**
- Create: `docs/recette/lot-4.md`, `docs/recette/captures/lot-4/`
- Modify: `docs/superpowers/specs/2026-12-06-berth-shell-design.md` (« Faits techniques » : lot 4 mesuré ; « Ouvert » : luminosité DDC/CI tranchée)

Scénarios (chacun au banc `tools/win-test/bt`, sur une fenêtre de test à nous) :
1. Clic sur le groupe d'état : panneau à droite sous la barre, sur chaque écran ; capture.
2. Échap, clic dehors, second clic : le panneau se ferme et le premier plan revient.
3. Curseur de volume : écrire la valeur actuelle, puis +5 et retour ; `probe status` confirme.
4. Sortie audio : choisir une autre sortie puis revenir ; la liste suit.
5. Mélangeur et Paramètres du son : pages ouvertes, fermées ensuite.
6. Mode sombre : bascule, barre et panneau changent de thème, retour.
7. Ne pas déranger : la pastille ouvre la page Notifications ; état lu.
8. Bluetooth : état lu ; bascule non faite (appareils du propriétaire).
9. Luminosité : valeur lue sur chaque écran ; écriture de la même valeur ; « Indisponible » sinon.
10. Barre à 150 % : panneau en place.
11. Plein écran pendant que le panneau est ouvert : il se replie.

- [ ] **Step 1:** Rejouer, mesurer, capturer ; écrire `docs/recette/lot-4.md` au format de `lot-2.md` (mesuré / non mesuré).
- [ ] **Step 2:** Mettre la spec à jour ; commit `docs: lot 4 acceptance run`.

### Task 8b: Le centre de contrôle suit « Surfaces » (ajoutée le 2026-12-07)

Demande du propriétaire relayée par Nova : le panneau suit le réglage Surfaces selon R19 (spec, « Barre du haut ») : opaque, translucide = panneau opaque, verre liquide = parure du verre liquide sur fond plein ; il reprend le code de surface du lot 2 (`bar/glass.rs`, `bar/surface.rs`, `lib/surface.ts`). Rendus dans les 3 surfaces, sombre et clair ; ADR 0007 (0008 depuis l’intégration) corrigée. Détail : brief de la tâche 8b dans le registre.
