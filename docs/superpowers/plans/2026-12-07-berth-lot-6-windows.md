# Berth lot 6 — fenêtres — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** poser la fenêtre au premier plan en moitié, quart, plein ou au centre, avec une marge réglable, au clavier (Ctrl Alt + flèches, U I J K) et en la glissant vers un bord. Une fenêtre agrandie va de sous la barre jusqu'en bas de l'écran ; le dock se masque devant elle et revient au bas de l'écran.

**Architecture:** le patron des lots précédents.
- `berth-core::placement` (pur) porte toute la géométrie :
  - la zone libre et la marge à l'échelle ;
  - les huit places ;
  - le passage du cadre visible au rectangle de la fenêtre ;
  - l'écran d'une fenêtre ;
  - les zones de glisser ;
  - la règle de masquage du dock.
- `berth-shell` porte le Win32 :
  - un jeu de raccourcis globaux (`HotkeySet`) ;
  - la lecture et le déplacement d'une fenêtre étrangère (`window_place`) ;
  - le crochet des déplacements à la souris (`MoveSizeHook`) ;
  - le réglage d'ancrage de Windows (`window_arranging`) ;
  - l'action de garde qui le rend.
- L'application relie le tout dans `apps/berth/src-tauri/src/placement/` et adapte le dock : il n'est plus une app bar.

**Tech Stack:**
- Celle du lot 5 : Rust 2021, Tauri 2.12, `windows` 0.62, React 19, TypeScript strict, Vitest 4.
- API Windows nouvelles, à vérifier dans la doc du crate et sur Microsoft Learn avant usage :
  - `DwmGetWindowAttribute(DWMWA_EXTENDED_FRAME_BOUNDS)` ;
  - `SetWindowPos` avec `SWP_ASYNCWINDOWPOS` ;
  - `SetWinEventHook` (`EVENT_SYSTEM_MOVESIZESTART`, `EVENT_SYSTEM_MOVESIZEEND`, `EVENT_OBJECT_LOCATIONCHANGE`) ;
  - `SystemParametersInfoW(SPI_GETWINARRANGING / SPI_SETWINARRANGING)`.

**Spec:** `docs/superpowers/specs/2026-12-06-berth-shell-design.md`.
- Sections : « Fenêtres (demande du propriétaire) », mise à jour par ce plan avec les deux décisions du propriétaire du 2026-12-07 ; « Dock » ; « Réglages ».
- Ligne « Placement » des faits du prototype : 12 px physiques à 125 % pour une marge de 10.
- Maquette : `docs/mockups/berth-proto.dc.html`, bloc `pgFenetres` (page Fenêtres).
- ADR à lire : 0003 (garde), 0005 (app bars), 0007 (fenêtre du dock).
- Consignes : `CLAUDE.md`.

## Décisions

Le propriétaire a validé ce plan d'avance (tâche ledge tcc3947 de Nova, 2026-12-07). Deux points tranchés par le propriétaire ensuite, relayés par Nova, passent avant le brief :
1. **Clavier et souris.** Glisser par la barre de titre vers un bord gauche ou droit donne une moitié, vers un coin un quart, vers le haut remplir. Un aperçu montre la place avec la marge du clavier. Cela remplace l'ancrage de Windows tant que Berth tourne, et la garde rend le réglage de Windows (`RestoreAction`, idempotent).
2. **Fenêtre agrandie.** Elle n'a pas de marge. Elle couvre le dock mais pas la barre : elle va de sous la barre jusqu'en bas de l'écran.

Choix du rédacteur sur le retour du dock, proposé à Nova : voir Ruling 3.

## Rulings (choix du rédacteur, avec leur coût s'ils sont faux)

1. **La zone libre se calcule en mémoire, pas depuis Windows.**
   - Le dock ne réserve plus de bande (décision 2), donc la zone de travail de Windows va de sous la barre jusqu'en bas de l'écran.
   - Zone libre = zone de travail, moins la bande du dock (`dock_reserve`) sur l'écran du dock.
   - Les tuiles de widgets suivent la même zone libre, sinon une rangée passerait sous le dock.
   - Coût si c'est faux : une autre app bar en bas d'écran est quand même respectée, puisqu'elle réduit la zone de travail. Rien d'autre.
2. **Le dock cesse d'être une app bar.**
   - C'est une fenêtre toujours au-dessus, placée par `SetWindowPos`, sans réservation.
   - Il sort du marqueur de garde (`RemoveAppBars`) et de la vérification des bandes au redémarrage d'Explorer.
   - L'avis de plein écran vient déjà des app bars des barres.
   - Coût : une fenêtre non agrandie collée au bas passe sous le dock. C'était déjà le cas des fenêtres posées à la main, et le placement de Berth s'arrête au-dessus du dock.
3. **Retour du dock (proposé à Nova).**
   - Le dock se masque tant que la fenêtre au premier plan est agrandie sur son écran, comme la règle du plein écran.
   - Il revient de deux façons :
     - quand ce n'est plus le cas ;
     - quand le pointeur touche le bas de l'écran (2 px physiques), même devant la fenêtre agrandie. Il repart quand le pointeur remonte au-dessus de son rectangle de survol.
   - Sans ce retour au bord, une application agrandie rendrait le dock inaccessible.
   - L'autre option, le dock seulement au retour de la fenêtre, a été écartée pour cette raison.
   - Coût : un pointeur posé au bas d'une page fait monter le dock. C'est l'habitude du masquage automatique de Windows et de macOS.
4. **Marge en pixels physiques : `floor(marge × échelle)`.** C'est la mesure de l'essai : 10 donne 12 à 125 % et 15 à 150 %. Coût : 1 px d'écart avec un arrondi au plus proche.
5. **Centrer garde la taille du cadre visible**, réduite au besoin à la zone libre moins deux marges, et pose la fenêtre au milieu. Coût : une petite fenêtre reste petite ; c'est l'usage de Windows et de macOS.
6. **Fenêtre qui refuse d'être redimensionnée** (sans `WS_THICKFRAME`) : elle garde sa taille et se centre dans la place visée, bornée à la zone libre. Coût : un quart affiche une petite fenêtre au milieu du quart.
7. **Fenêtre agrandie** : elle est d'abord restaurée (`ShowWindowAsync(SW_RESTORE)`), puis placée par `SetWindowPos(SWP_ASYNCWINDOWPOS)`.
   - Les deux messages vont dans la file du fil de la fenêtre, dans cet ordre ; une application figée ne bloque pas Berth.
   - Les bordures invisibles se lisent avant la restauration ; elles sont les mêmes agrandie ou non sur les fenêtres standard.
   - Coût : une application aux bordures variables est décalée de quelques pixels. À voir au banc.
8. **Fenêtres jamais placées**, ni au clavier ni à la souris :
   - celles de Berth ;
   - celles du shell (bureau, barres) ;
   - une fenêtre réduite, invisible ou masquée (cloaked) ;
   - une fenêtre en plein écran (`fullscreen_monitor`) ;
   - une fenêtre qui n'a pas de barre de titre (`WS_CAPTION`).
   - Coût : une fenêtre sans barre de titre système (certaines applications Electron) ne se place pas. À voir au banc ; le critère est dans un seul prédicat.
9. **Écran d'une fenêtre** : celui qui contient la plus grande part de son cadre visible, sinon l'écran principal. Le raccourci ne fait pas passer la fenêtre à l'écran suivant. Coût : déplacer d'un écran à l'autre se fait à la souris.
10. **Zones de glisser**, sur l'écran du pointeur, à `T = round(8 × échelle)` px du bord de l'écran entier :
    - bord gauche ou droit :
      - le quart haut de la zone libre donne le quart du haut ;
      - le quart bas donne le quart du bas ;
      - entre les deux, la moitié ;
    - bord haut, hors bord gauche et droit : remplir ;
    - bord bas : rien.
    - Un bord partagé avec un autre écran (le pointeur le traverse) ne déclenche qu'après 400 ms d'arrêt dans la même zone ; un bord extérieur, tout de suite.
    - Coût : sur la machine du propriétaire, le bord gauche de l'écran principal touche l'écran portrait ; la moitié gauche à la souris y demande une pause.
11. **Glisser ou redimensionner.**
    - Le crochet signale le début et la fin de toute boucle de déplacement ou de redimensionnement.
    - Dès que la taille du cadre change pendant la boucle, c'est un redimensionnement : plus d'aperçu, rien au lâcher.
    - Si le cadre à la fin égale celui du début (Échap a annulé), rien n'est posé.
    - Coût : un glisser annulé par Échap au-dessus d'une zone ne pose rien, ce qui est voulu.
12. **Aperçu.**
    - C'est une `berth_shell::Plate` (fenêtre native vide, acrylique DWM aux coins ronds, qui ne prend ni clic ni focus), créée au premier glisser puis réutilisée.
    - Elle est placée juste sous la fenêtre glissée (`Plate::place_below`), sur le rectangle visé (le cadre visible, donc la marge se voit).
    - Elle se cache au lâcher, à l'annulation et dès que le pointeur quitte la zone.
    - Coût : si DWM refuse l'acrylique, l'aperçu prend la teinte de repli de DWM ; c'est le constat du lot 3.
13. **Ancrage de Windows.**
    - Au démarrage, Berth lit `SPI_GETWINARRANGING` avant tout changement. S'il est actif, il écrit d'abord la valeur lue dans le marqueur de garde (`RestoreAction::WindowArranging { on: <valeur lue> }`), puis le coupe. S'il est déjà coupé, rien n'est écrit et rien n'est rendu. Berth le coupe par `SPI_SETWINARRANGING(FALSE)` avec `SPIF_SENDCHANGE`, sans `SPIF_UPDATEINIFILE`. La coupure vaut pour la session et n'est pas écrite dans le profil.
    - À la sortie, à la garde, ou au démarrage suivant après un plantage, la valeur est remise. L'action est idempotente : elle écrit la valeur, quel que soit l'état.
    - Coût, mesuré au banc (tâche 10) :
      - Si la coupure de session ne suffit pas à Explorer, on ajoute `SPIF_UPDATEINIFILE`, et la garde rend aussi la valeur du profil.
      - `SPI_SETWINARRANGING` coupe aussi Win+← et Win+→. C'est pourquoi la ligne suivante existe.
14. **Le menu de l'application active** (« Ancrer à gauche / à droite », lot 2) n'envoie plus Win+← ou Win+→ : il pose la fenêtre en moitié par Berth, et son raccourci affiché devient « Ctrl Alt ← » et « Ctrl Alt → ». Coût : aucun, c'est le même geste.
15. **Raccourcis.**
    - Les huit combinaisons sont enregistrées par `RegisterHotKey` sur un fil à elles, avec `MOD_CONTROL | MOD_ALT | MOD_NOREPEAT`.
    - Une combinaison déjà prise (certains pilotes graphiques tournent l'écran par Ctrl Alt + flèche) est listée dans l'instantané. La page Fenêtres le dit en une ligne. Les autres marchent.
    - Pas d'interrupteur pour les couper : la maquette n'en a pas.
    - `Hotkey::alt_space` (lot 5) n'est pas réécrit sur `HotkeySet` : il marche et a été validé au banc. Le petit doublon du fil de messages est accepté.
    - Coût : deux fils de raccourcis au lieu d'un.
16. **Réglage** : `windowGap`, de 0 à 24, 10 par défaut, schéma 5. La glissière va de 2 en 2, comme la maquette. Coût : aucun.
17. **La zone libre s'arrête toujours au-dessus du dock tant qu'il existe**, même masqué. Elle se calcule à sa taille réelle (`dock_reserve` au `dock_pct` courant), que le dock soit affiché ou non (demande de Nova). Placer une fenêtre la restaure, donc le dock revient. Sans dock (`dock_strip` à `None`), c'est la zone de travail. Coût : aucun ; c'est le sens de « entre la barre et le dock ».
18. **Win + flèches reprises par Berth** (demande de Nova), puisque `SPI_SETWINARRANGING` les coupe :
    - Win+← et Win+→ : moitiés ;
    - Win+↑ : agrandir (`SW_MAXIMIZE`), comme Windows ; une fenêtre agrandie n'a pas de marge ;
    - Win+↓ : restaurer une fenêtre agrandie, sinon réduire.
    - Elles sont enregistrées dans le même `HotkeySet`. Si Windows refuse de les céder, le journal le dit et l'ADR 0010 l'écrit comme limite ; la page ne les liste pas.
    - Coût : si `RegisterHotKey` refuse les combinaisons Win, le propriétaire perd Win+flèches tant que Berth tourne. Nova en est prévenue.
19. **Fenêtres déjà agrandies au démarrage et à l'arrêt.** La zone de travail change dans les deux cas : le dock ne réserve plus rien, puis la barre native revient. Windows ajuste les fenêtres agrandies de lui-même à chaque changement de zone de travail. Berth n'y touche pas ; le banc le vérifie (scénario 13). Coût : si Windows ne le fait pas, il faudra ré-agrandir ces fenêtres à la main, et une tâche s'ajoute.
20. **Hors lot** :
    - rendre sa taille d'avant à une fenêtre posée qu'on glisse ailleurs ;
    - grilles autres que moitiés et quarts ;
    - passer d'un écran à l'autre au clavier.

## Global Constraints

- Code, identifiants et commentaires de documentation en anglais. Textes affichés en français, sans vouvoiement :
  - « Fenêtres » ;
  - « Placement au clavier et à la souris, avec la même respiration que le dock. » ;
  - « Marge autour des fenêtres » ;
  - « Moitié gauche, moitié droite » / « Ctrl Alt ← → » ;
  - « Remplir » / « Ctrl Alt ↑ » ;
  - « Centrer » / « Ctrl Alt ↓ » ;
  - « Quarts » / « Ctrl Alt U I J K » ;
  - « Glisser une fenêtre vers un bord ou un coin la place aussi. » ;
  - « Déjà utilisés par une autre application : … ».
- Tout `unsafe` et tout appel Win32 vivent dans `crates/berth-shell`. `berth-core` ne dépend ni de `windows` ni de `tauri`.
- Une commande Tauri valide, appelle le cœur, renvoie. Un appui de raccourci et un événement de crochet ne prennent le verrou du cœur que pour lire un réglage ; aucun appel Win32 sous ce verrou.
- Un fichier, un rôle ; au-delà d'environ 300 lignes, il se découpe. `crates/berth-shell/src/window_actions.rs` fait déjà 321 lignes : on n'y ajoute rien, on retire seulement les deux variantes d'ancrage.
- `#![warn(missing_docs)]`, `//!` en tête de module, `///` et TSDoc sur tout symbole public, sections `# Errors`, `# Panics` et `# Safety`. Chaque contrainte de Windows est commentée avec sa source (Microsoft Learn).
- Jamais de `SetWindowRgn`. Windows ne reste jamais sans barre des tâches ni sans son ancrage : restauration à la sortie, à la garde et au démarrage suivant.
- Réglages : schéma typé et versionné, `SETTINGS_VERSION = 5`, migration 4 → 5 testée.
- Avant tout commit : `tools/check.sh`. Commits en anglais, style conventionnel, terminés par `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Pas de push.
- Banc Windows :
  - Demander un créneau à Nova avant de lancer quoi que ce soit, et lui dire « banc libre » après.
  - Arrêt : `berth-win stop`, puis `<target>\debug\berth.exe --restore`.
  - Aucune action (touche, clic, glisser) si `bt fg` n'est pas une fenêtre créée par le banc lui-même, vérifiée par pid ou hwnd. Aucune action sur tout un processus hors d'un processus de test dédié.
  - Ne jamais remplacer ni arrêter le Berth installé sans l'accord de Nova.
  - Sauvegarder et rendre `%APPDATA%\Berth-dev\settings.json`. Rendre l'ancrage de Windows à sa valeur relevée avant le banc.

## Review Focus

1. **Écran à 150 % à gauche, en coordonnées négatives** (`x = −2160`).
   - Attendu : moitiés, quarts et marge justes sur cet écran.
   - Test : `placement::zone` `left_half_on_the_portrait_screen_at_150`.
2. **Fenêtre déjà agrandie au moment du raccourci.**
   - Attendu : elle est restaurée puis posée, et non posée puis ré-agrandie par Windows.
   - Test : `placement::plan` `maximized_window_is_restored_first`, sur le plan d'actions pur.
3. **Plantage de Berth pendant que l'ancrage de Windows est coupé.**
   - Attendu : la garde le rend.
   - Test : `guard::marker` `window_arranging_round_trips_and_is_kept_on_merge`.
4. **Zone libre trop petite pour la marge** (marge 24 sur une zone étroite, ou fenêtre plus grande que la zone).
   - Attendu : jamais de largeur ou de hauteur négative ou nulle.
   - Test : `placement::zone` `tiny_zone_never_gives_an_empty_rect`.
5. **Tuiles de widgets sur l'écran principal une fois la bande du dock rendue à Windows.**
   - Attendu : aucune tuile sous le dock.
   - Test : `core::tests` `tiles_stay_above_the_dock_when_the_work_area_reaches_the_bottom`.

---

## Fichiers

| Fichier | Rôle |
|---|---|
| `crates/berth-core/src/placement/mod.rs` | `PlaceKey`, ré-exports, `//!` du module |
| `crates/berth-core/src/placement/zone.rs` | zone libre, marge à l'échelle, rectangle d'une place |
| `crates/berth-core/src/placement/frame.rs` | cadre visible ↔ rectangle de fenêtre, écran d'une fenêtre, taille fixe |
| `crates/berth-core/src/placement/plan.rs` | plan d'actions pur pour une fenêtre (restaurer ? où ?) |
| `crates/berth-core/src/placement/drag.rs` | zones de glisser, attente sur bord partagé, glisser ou redimensionner |
| `crates/berth-core/src/dock/visibility.rs` | masquage du dock (plein écran, agrandie, retour au bord) |
| `crates/berth-core/src/settings/*` | `window_gap`, schéma 5 |
| `crates/berth-core/src/snapshot.rs`, `core/mod.rs`, `core/windows.rs` | `SettingsView.window_gap`, `WindowsView`, intentions |
| `crates/berth-shell/src/hotkeys.rs` | `HotkeySet` : plusieurs raccourcis sur un fil |
| `crates/berth-shell/src/window_place.rs` | lire la géométrie d'une fenêtre étrangère, la déplacer |
| `crates/berth-shell/src/move_size.rs` | `MoveSizeHook` : crochet WinEvent des boucles de déplacement |
| `crates/berth-shell/src/arranging.rs` | lecture et écriture de l'ancrage de Windows |
| `crates/berth-shell/src/guard/marker.rs` | `RestoreAction::WindowArranging` |
| `apps/berth/src-tauri/src/placement.rs` + `placement/{keys,drag,arranging}.rs` | branchement |
| `apps/berth/src-tauri/src/dock.rs`, `dock/*` | dock sans app bar, masquage, retour au bord |
| `apps/berth/src/views/settings/pages/Windows.tsx` | page Fenêtres |
| `apps/berth/src/views/bar/menus/AppMenu.tsx` | raccourcis affichés de l'ancrage |
| `docs/adr/0010-window-placement.md` | ADR |

---

### Task 1: Géométrie pure du placement

**Files:**
- Create: `crates/berth-core/src/placement/{mod.rs,zone.rs,frame.rs,plan.rs}`
- Modify: `crates/berth-core/src/lib.rs` (`pub mod placement;`)
- Test: in-module `#[cfg(test)]` in each file (le style de `layout`)

**Interfaces:**
- Consumes: `berth_core::layout::{Rect, MonitorInfo}` (physical px, `Rect { x, y, w, h }`).
- Produces:
  - `pub enum PlaceKey { LeftHalf, RightHalf, Fill, Center, TopLeft, TopRight, BottomLeft, BottomRight }`, `Serialize/Deserialize` en camelCase, `Copy, Eq, Hash`. Plus `pub const ALL: [PlaceKey; 8]` dans cet ordre.
  - `pub fn margin_px(gap: u16, dpi_scale: f64) -> i32` : `floor(gap × scale)`.
  - `pub fn free_zone(monitor: &MonitorInfo, dock: Option<Rect>) -> Rect` : `monitor.work`, dont le bas s'arrête au haut de `dock` quand `dock` est sur cet écran et chevauche le bas de la zone.
  - `pub fn target_rect(key: PlaceKey, zone: Rect, margin: i32, frame: Rect) -> Rect` : `frame` sert pour `Center`.
  - `pub fn outer_for(target: Rect, window: Rect, frame: Rect) -> Rect` : `target` est le cadre visible voulu. Le résultat est le rectangle à donner à `SetWindowPos`, augmenté des bordures invisibles `frame − window` de chaque côté.
  - `pub fn fixed_in(target: Rect, frame: Rect, zone: Rect) -> Rect` : taille du cadre gardée, centrée dans `target`, bornée à `zone`.
  - `pub fn screen_of(frame: Rect, monitors: &[MonitorInfo]) -> Option<usize>` : la plus grande intersection avec `bounds`, `None` si aucune.
  - `pub struct WindowState { pub window: Rect, pub frame: Rect, pub resizable: bool, pub maximized: bool }`
  - `pub struct Move { pub restore_first: bool, pub outer: Rect }`
  - `pub fn plan_move(key: PlaceKey, state: &WindowState, monitors: &[MonitorInfo], dock: Option<Rect>, gap: u16) -> Option<Move>` : `None` sans écran.

Calcul des places, pour une zone `z` et une marge `m` :
- `Fill` : `z` réduite de `m` de chaque côté.
- Moitiés :
  - gauche : largeur `(z.w − 3m) / 2` (division entière) ;
  - droite : commence à `gauche.x + gauche.w + m`, finit à `z.x + z.w − m`.
- Quarts :
  - les colonnes sont celles des moitiés ;
  - haut : hauteur `(z.h − 3m) / 2` ;
  - bas : commence à `haut.y + haut.h + m`, finit à `z.y + z.h − m`.
- Largeur et hauteur ne descendent jamais sous 1.

- [ ] **Step 1: Write the failing tests** (`zone.rs`, `frame.rs`, `plan.rs`)

```rust
// Primary at 125 %, dock no longer reserved: work reaches the bottom; dock strip 85 px.
fn primary() -> MonitorInfo { /* bounds (0,0,3840,2160), work (0,40,3840,2120), 1.25, primary */ }
const DOCK: Rect = Rect { x: 0, y: 2075, w: 3840, h: 85 };

#[test] fn margin_matches_the_trial() {
    assert_eq!((margin_px(10, 1.25), margin_px(10, 1.5), margin_px(0, 1.25), margin_px(24, 1.0)), (12, 15, 0, 24));
}
#[test] fn free_zone_stops_above_the_dock_on_its_screen_only() {
    assert_eq!(free_zone(&primary(), Some(DOCK)), Rect { x: 0, y: 40, w: 3840, h: 2035 });
    assert_eq!(free_zone(&portrait(), Some(DOCK)), portrait().work);
    assert_eq!(free_zone(&primary(), None), primary().work);
}
#[test] fn halves_fill_and_quarters_on_the_primary() {
    let z = Rect { x: 0, y: 40, w: 3840, h: 2035 };
    let f = Rect { x: 500, y: 500, w: 800, h: 600 };
    assert_eq!(target_rect(PlaceKey::LeftHalf, z, 12, f), Rect { x: 12, y: 52, w: 1902, h: 2011 });
    assert_eq!(target_rect(PlaceKey::RightHalf, z, 12, f), Rect { x: 1926, y: 52, w: 1902, h: 2011 });
    assert_eq!(target_rect(PlaceKey::Fill, z, 12, f), Rect { x: 12, y: 52, w: 3816, h: 2011 });
    assert_eq!(target_rect(PlaceKey::TopLeft, z, 12, f), Rect { x: 12, y: 52, w: 1902, h: 999 });
    assert_eq!(target_rect(PlaceKey::BottomRight, z, 12, f), Rect { x: 1926, y: 1063, w: 1902, h: 1000 });
    assert_eq!(target_rect(PlaceKey::Center, z, 12, f), Rect { x: 1520, y: 757, w: 800, h: 600 });
}
#[test] fn margin_zero_halves_touch() {
    let z = Rect { x: 0, y: 40, w: 3840, h: 2035 };
    let l = target_rect(PlaceKey::LeftHalf, z, 0, z);
    let r = target_rect(PlaceKey::RightHalf, z, 0, z);
    assert_eq!((l.x + l.w, r.x, r.x + r.w), (1920, 1920, 3840));
}
#[test] fn left_half_on_the_portrait_screen_at_150() {
    // portrait: bounds (-2160,0,2160,3840), work (-2160,48,2160,3792), 1.5
    let z = portrait().work;
    assert_eq!(target_rect(PlaceKey::LeftHalf, z, margin_px(10, 1.5), z), Rect { x: -2145, y: 63, w: 1057, h: 3762 });
}
#[test] fn center_shrinks_a_window_larger_than_the_zone() {
    let z = Rect { x: 0, y: 0, w: 1000, h: 800 };
    assert_eq!(target_rect(PlaceKey::Center, z, 10, Rect { x: 0, y: 0, w: 3000, h: 3000 }), Rect { x: 10, y: 10, w: 980, h: 780 });
}
#[test] fn tiny_zone_never_gives_an_empty_rect() {
    let z = Rect { x: 0, y: 0, w: 40, h: 30 };
    for key in PlaceKey::ALL { let r = target_rect(key, z, 30, z); assert!(r.w >= 1 && r.h >= 1, "{key:?}"); }
}
#[test] fn outer_adds_the_invisible_borders() {
    let window = Rect { x: 100, y: 100, w: 1000, h: 800 };
    let frame = Rect { x: 107, y: 100, w: 986, h: 793 };
    assert_eq!(outer_for(Rect { x: 12, y: 52, w: 1902, h: 999 }, window, frame), Rect { x: 5, y: 52, w: 1916, h: 1006 });
}
#[test] fn fixed_size_window_is_centred_in_the_target() {
    assert_eq!(fixed_in(Rect { x: 12, y: 52, w: 1902, h: 999 }, Rect { x: 0, y: 0, w: 400, h: 300 }, Rect { x: 0, y: 40, w: 3840, h: 2035 }),
               Rect { x: 763, y: 401, w: 400, h: 300 });
}
#[test] fn screen_is_the_largest_overlap_else_none() {
    let ms = [primary(), portrait()];
    assert_eq!(screen_of(Rect { x: -300, y: 100, w: 1000, h: 500 }, &ms), Some(0));
    assert_eq!(screen_of(Rect { x: -900, y: 100, w: 1000, h: 500 }, &ms), Some(1));
    assert_eq!(screen_of(Rect { x: 9000, y: 9000, w: 10, h: 10 }, &ms), None);
}
#[test] fn maximized_window_is_restored_first() {
    let s = WindowState { window: Rect { x: -7, y: 33, w: 3854, h: 2134 }, frame: Rect { x: 0, y: 40, w: 3840, h: 2120 }, resizable: true, maximized: true };
    let mv = plan_move(PlaceKey::LeftHalf, &s, &[primary()], Some(DOCK), 10).unwrap();
    assert!(mv.restore_first);
    assert_eq!(mv.outer, Rect { x: 5, y: 45, w: 1916, h: 2025 });
}
#[test] fn plan_uses_fixed_size_for_a_window_that_cannot_resize() { /* resizable: false → outer has the window's own size */ }
#[test] fn plan_without_any_overlapping_screen_uses_the_primary() { /* screen_of None → primary_of(monitors) */ }
```

Les valeurs de `outer_for` dans `maximized_window_is_restored_first` : bordures 7 à gauche, 7 en haut, 7 à droite, 7 en bas. Cible `(12, 52, 1902, 2011)`, donc `outer = (5, 45, 1916, 2025)`.

- [ ] **Step 2: Run them to see them fail**

Run: `tools/win/berth-win cargo test -p berth-core placement`
Expected: FAIL, `placement` module not found.

- [ ] **Step 3: Implement the module.**
  - `margin_px` floors, then clamps to `≥ 0`.
  - Every rect width or height is floored at 1.
  - `plan_move` :
    - prend `screen_of(state.frame)`, sinon `primary_of` ;
    - calcule `free_zone`, `margin_px(gap, monitor.dpi_scale)` et `target_rect` ;
    - si la fenêtre n'est pas redimensionnable, applique `fixed_in` ;
    - termine par `outer_for`.

- [ ] **Step 4: Run them to see them pass.** Same command, PASS.

- [ ] **Step 5: Commit** — `feat(core): window placement geometry`

---

### Task 2: Zones de glisser, pures

**Files:**
- Create: `crates/berth-core/src/placement/drag.rs`
- Test: in-module

**Interfaces:**
- Consumes: `PlaceKey`, `MonitorInfo`, `Rect`.
- Produces:
  - `pub const SHARED_EDGE_DWELL_MS: u64 = 400;`
  - `pub fn edge_px(dpi_scale: f64) -> i32` : `round(8 × scale)`.
  - `pub fn zone_at(cursor: (i32, i32), monitors: &[MonitorInfo], dock: Option<Rect>) -> Option<DragZone>`, avec `pub struct DragZone { pub monitor: usize, pub key: PlaceKey, pub shared_edge: bool }`.
    - Les quarts haut et bas se calculent sur `free_zone`.
    - Un bord est partagé quand un autre écran touche ce bord de l'écran entier sur la ligne ou la colonne du pointeur.
  - `pub struct DragTracker`, avec :
    - `pub fn new(start_frame: Rect) -> DragTracker` ;
    - `pub fn update(&mut self, cursor: (i32, i32), frame: Rect, monitors: &[MonitorInfo], dock: Option<Rect>, now_ms: u64) -> Option<DragZone>` : la zone active à cet instant, ou `None`.
  - `pub fn resized(&self) -> bool` : vrai dès qu'une `frame` reçue n'a pas la taille de `start_frame`, et pour toujours ; `update` rend alors `None`.
  - `pub fn cancelled(start: Rect, end: Rect) -> bool` : `start == end`.

- [ ] **Step 1: Write the failing tests**

```rust
#[test] fn left_edge_middle_is_the_left_half_after_the_dwell_on_a_shared_edge() {
    // primary's left edge touches the portrait screen: shared
    let mut t = DragTracker::new(F);
    assert_eq!(t.update((3, 1000), F_MOVED, &ms(), Some(DOCK), 0), None);
    assert_eq!(t.update((4, 1000), F_MOVED, &ms(), Some(DOCK), 399), None);
    assert_eq!(t.update((4, 1000), F_MOVED, &ms(), Some(DOCK), 400).map(|z| z.key), Some(PlaceKey::LeftHalf));
}
#[test] fn outer_edges_act_at_once() {
    let mut t = DragTracker::new(F);
    assert_eq!(t.update((3836, 1000), F_MOVED, &ms(), Some(DOCK), 0).map(|z| z.key), Some(PlaceKey::RightHalf));
    assert_eq!(t.update((2000, 2), F_MOVED, &ms(), Some(DOCK), 10).map(|z| z.key), Some(PlaceKey::Fill));
    assert_eq!(t.update((3836, 100), F_MOVED, &ms(), Some(DOCK), 20).map(|z| z.key), Some(PlaceKey::TopRight));
    assert_eq!(t.update((3836, 1900), F_MOVED, &ms(), Some(DOCK), 30).map(|z| z.key), Some(PlaceKey::BottomRight));
    assert_eq!(t.update((2000, 2158), F_MOVED, &ms(), Some(DOCK), 40), None);
}
#[test] fn leaving_a_shared_zone_restarts_its_dwell() { /* 0 in, 300 out, 350 in, 600 → None, 750 → LeftHalf */ }
#[test] fn a_size_change_makes_it_a_resize_for_good() {
    let mut t = DragTracker::new(F);
    let bigger = Rect { w: F.w + 10, ..F };
    assert_eq!(t.update((3836, 1000), bigger, &ms(), Some(DOCK), 0), None);
    assert!(t.resized());
    assert_eq!(t.update((3836, 1000), F, &ms(), Some(DOCK), 10), None);
}
#[test] fn edge_width_follows_the_scale() { assert_eq!((edge_px(1.0), edge_px(1.25), edge_px(1.5)), (8, 10, 12)); }
#[test] fn portrait_left_edge_is_outer() { /* (-2158, 1500) → LeftHalf at once, monitor 1 */ }
#[test] fn cancelled_is_an_unchanged_frame() { assert!(cancelled(F, F)); assert!(!cancelled(F, F_MOVED)); }
```

- [ ] **Step 2: Run them to see them fail** — `tools/win/berth-win cargo test -p berth-core placement::drag`, FAIL.
- [ ] **Step 3: Implement.** Le tracker garde la zone candidate et l'instant où elle a commencé. Une zone partagée ne sort qu'après `SHARED_EDGE_DWELL_MS` dans la même zone (même écran, même place).
- [ ] **Step 4: Run them to see them pass.**
- [ ] **Step 5: Commit** — `feat(core): drag zones for window placement`

---

### Task 3: Le dock rend sa bande — règles pures

**Files:**
- Create: `crates/berth-core/src/dock/visibility.rs`
- Modify:
  - `crates/berth-core/src/dock/restart.rs` (`strips_clear` ne regarde plus que les barres) ;
  - `crates/berth-core/src/core/dock.rs` (`DockPlacement` gagne la raison d'être masqué) ;
  - `crates/berth-core/src/core/bar.rs` (l'observation d'une fenêtre) ;
  - la construction des grilles de widgets (là où `Grid` reçoit `monitor.work`), qui reçoit `placement::free_zone(monitor, dock_strip)`.
- Test: in-module et `crates/berth-core/src/core/tests.rs`, `dock_tests.rs`

**Interfaces:**
- Consumes: `placement::free_zone`, `dock::dock_reserve(monitor, dock_pct)`.
- Produces:
  - Dans `berth_core::bar`, `Observation` gagne `pub maximized_on: Option<MonitorId>` : l'écran où la fenêtre au premier plan est agrandie (`IsZoomed`), `None` sinon.
  - `pub fn reveal_step(revealed: bool, cursor: (i32, i32), screen: Rect, hover: Rect) -> bool` :
    - vrai dès que `cursor.1 >= screen.y + screen.h − 2` avec `cursor.0` dans l'écran ;
    - redevient faux quand `cursor.1 < hover.y` ;
    - sinon garde `revealed`.
  - `Core::set_dock_revealed(&mut self, on: bool) -> bool` : rend vrai si la valeur change.
  - `Core::dock_strip(&self) -> Option<Rect>` : la bande `dock_reserve` du dock sur son écran.
  - `Core::dock_layout()` rend le dock masqué quand :
    - le plein écran le masque déjà (règle du lot 3) ;
    - ou `maximized_on` est l'écran du dock et `revealed` est faux.
  - Le nom du champ de `DockPlacement` qui dit « masqué » ne change pas ; seul s'ajoute ce cas.
  - `strips_clear(monitors, bar_pct)` : le paramètre `dock_pct` disparaît.

- [ ] **Step 1: Write the failing tests**

```rust
#[test] fn reveal_starts_at_the_bottom_edge_and_ends_above_the_hover_rect() {
    let screen = Rect { x: 0, y: 0, w: 3840, h: 2160 };
    let hover = Rect { x: 1500, y: 1950, w: 840, h: 210 };
    assert!(!reveal_step(false, (2000, 2150), screen, hover));
    assert!(reveal_step(false, (2000, 2158), screen, hover));
    assert!(reveal_step(true, (2000, 1960), screen, hover));
    assert!(!reveal_step(true, (2000, 1949), screen, hover));
    assert!(!reveal_step(false, (-100, 2159), screen, hover));
}
#[test] fn dock_hides_while_a_maximized_window_leads_its_screen() { /* observe maximized_on primary → hidden; revealed → shown; maximized_on None → shown */ }
#[test] fn a_window_maximized_on_another_screen_keeps_the_dock() { /* maximized_on portrait → shown */ }
#[test] fn dock_strip_follows_dock_pct_even_while_hidden() { /* dock_pct 100 and 150 on the primary at 125 %: dock_strip == dock_reserve(primary, pct); same value while a maximized window hides the dock (Ruling 17) */ }
#[test] fn strips_clear_only_checks_the_bars() { /* primary work reaching 2160 → true */ }
#[test] fn tiles_stay_above_the_dock_when_the_work_area_reaches_the_bottom() {
    // primary work (0,40,3840,2120), dock strip at y 2075: no tile window bottom > 2075
}
```

- [ ] **Step 2: Run them to see them fail** — `tools/win/berth-win cargo test -p berth-core`, FAIL.
- [ ] **Step 3: Implement.** Garder les tests existants du dock et des bandes verts, en adaptant seulement leur appel à `strips_clear`.
- [ ] **Step 4: Run them to see them pass.**
- [ ] **Step 5: Commit** — `feat(core): the dock gives its strip back and hides before a maximized window`

---

### Task 4: Réglage `windowGap`, instantané et page Fenêtres

**Files:**
- Modify:
  - `crates/berth-core/src/settings/{schema.rs,migrate.rs}`, `crates/berth-core/src/lib.rs` (`SETTINGS_VERSION = 5`) ;
  - `crates/berth-core/src/snapshot.rs` ;
  - `crates/berth-core/src/core/mod.rs`, plus `crates/berth-core/src/core/windows.rs` (nouveau : intentions de la page) ;
  - `apps/berth/src/lib/snapshot.ts`, `apps/berth/src/lib/ipc.ts` ;
  - `apps/berth/src/views/settings/pages/Windows.tsx`, `Windows.test.tsx`, `pages.css` si besoin ;
  - `apps/berth/src/views/settings/testing.ts` (instantané d'essai) ;
  - `apps/berth/src-tauri/src/commands/` (nouveau `windows.rs`, enregistré dans `main.rs`).

**Interfaces:**
- Produces:
  - Champ `Settings.window_gap: u16` (JSON `windowGap`), plus `WINDOW_GAP_MIN = 0`, `WINDOW_GAP_MAX = 24`, défaut `10` ; `clamped()` le borne.
  - `SettingsView.window_gap: u16`.
  - `Snapshot.windows: WindowsView`, avec `pub struct WindowsView { pub taken: Vec<PlaceKey> }` (camelCase).
  - `Core::set_window_gap(&mut self, gap: u16)` (bornée).
  - `Core::set_place_keys_taken(&mut self, taken: Vec<PlaceKey>)`.
  - `Core::window_gap(&self) -> u16`.
  - Commande `set_window_gap(app, gap: u16) -> Result<(), Refusal>`, sur le modèle de `set_dock_gap`.
  - TS :
    - `intents.setWindowGap(gap: number)` ;
    - `SettingsView.windowGap: number` ;
    - `Snapshot.windows: { taken: PlaceKey[] }` ;
    - `type PlaceKey = "leftHalf" | "rightHalf" | "fill" | "center" | "topLeft" | "topRight" | "bottomLeft" | "bottomRight"`.
  - `Windows` reçoit `{ settings, windows }` ; `SettingsWindow` lui passe `snapshot.windows`.

- [ ] **Step 1: Write the failing tests**

Rust (`migrate.rs`) :

```rust
#[test] fn v4_to_v5_adds_the_window_gap() {
    let s = migrate(serde_json::json!({"version":4,"dockGap":8,"searchHotkey":false}), 4).unwrap();
    assert_eq!((s.version, s.window_gap, s.dock_gap, s.search_hotkey), (5, 10, 8, false));
}
#[test] fn window_gap_is_clamped() {
    let high = migrate(serde_json::json!({"version":5,"windowGap":99}), 5).unwrap();
    assert_eq!(high.window_gap, 24);
}
```

Mettre à jour `v1_v2_and_v3_documents_reach_v4_with_every_new_default` pour qu'il atteigne 5 avec `window_gap == 10`, et l'assertion `SETTINGS_VERSION == 5` de `lib.rs`.

TS (`Windows.test.tsx`), en gardant les deux tests existants :

```tsx
test("margin slider shows the gap and sends set_window_gap", () => {
  render(<Windows settings={settingsWith({ windowGap: 10 })} windows={{ taken: [] }} />);
  const slider = screen.getByRole("slider", { name: "Marge autour des fenêtres" });
  expect(slider.getAttribute("aria-valuenow")).toBe("10");
  expect(slider.getAttribute("min")).toBe("0");
  expect(slider.getAttribute("max")).toBe("24");
  expect(slider.getAttribute("step")).toBe("2");
  // commit through the Range control's own commit path (see Dock.test.tsx)
  // expect(callsTo("set_window_gap")).toEqual([{ gap: 12 }]);
});
test("shortcuts are listed as in the mockup", () => {
  render(<Windows settings={settingsWith()} windows={{ taken: [] }} />);
  for (const [label, keys] of [["Moitié gauche, moitié droite", "Ctrl Alt ← →"], ["Remplir", "Ctrl Alt ↑"], ["Centrer", "Ctrl Alt ↓"], ["Quarts", "Ctrl Alt U I J K"]]) {
    expect(screen.getByText(label)).toBeTruthy();
    expect(screen.getByText(keys)).toBeTruthy();
  }
  expect(screen.getByText("Glisser une fenêtre vers un bord ou un coin la place aussi.")).toBeTruthy();
  expect(screen.queryByText(/Déjà utilisés/)).toBeNull();
});
test("taken shortcuts are named", () => {
  render(<Windows settings={settingsWith()} windows={{ taken: ["leftHalf", "fill"] }} />);
  expect(screen.getByText("Déjà utilisés par une autre application : Ctrl Alt ←, Ctrl Alt ↑.")).toBeTruthy();
});
```

- [ ] **Step 2: Run them to see them fail.**
  - `tools/win/berth-win cargo test -p berth-core settings` : FAIL.
  - `pnpm --filter berth test -- Windows` : FAIL.
- [ ] **Step 3: Implement.**
  - Mise en page dans l'ordre de la maquette : titre et sous-titre, groupe avec la glissière, groupe avec l'interrupteur de plein écran (inchangé), liste des raccourcis (libellé à gauche, touches à droite en encre 2), puis la ligne sur le glisser et la ligne des raccourcis pris.
  - Libellés des touches prises :
    - `leftHalf` → « Ctrl Alt ← », `rightHalf` → « Ctrl Alt → » ;
    - `fill` → « Ctrl Alt ↑ », `center` → « Ctrl Alt ↓ » ;
    - `topLeft` → « Ctrl Alt U », `topRight` → « Ctrl Alt I » ;
    - `bottomLeft` → « Ctrl Alt J », `bottomRight` → « Ctrl Alt K ».
  - La liste des touches n'est pas une table ARIA : une liste `<ul>`, chaque ligne un `<li>`, sur le modèle de la maquette.
  - Doc du module `migrate` : ajouter la marche « 4 → 5 : la marge des fenêtres (`windowGap`, 10) ».
- [ ] **Step 4: Run them to see them pass**, puis `tools/check.sh`.
- [ ] **Step 5: Commit** — `feat(settings): window margin, schema 5, Windows page`

---

### Task 5: Coquille — lire, déplacer, raccourcis

**Files:**
- Create: `crates/berth-shell/src/window_place.rs`, `crates/berth-shell/src/hotkeys.rs`
- Modify:
  - `crates/berth-shell/src/lib.rs` (ré-exports) ;
  - `crates/berth-shell/Cargo.toml` (fonctions `Win32_Graphics_Dwm` si absente) ;
  - `crates/berth-shell/examples/probe/` : sous-commande `--window <hwnd>` qui imprime la géométrie, et `--place <hwnd> <x> <y> <w> <h>`, pour le banc.
- Test: in-module, sur Windows (`tools/win/berth-win cargo test -p berth-shell`)

**Interfaces:**
- Produces:
  - `pub struct WindowGeometry { pub window: (i32, i32, i32, i32), pub frame: (i32, i32, i32, i32), pub resizable: bool, pub maximized: bool }`.
  - `pub fn window_geometry(window: WindowHandle) -> Option<WindowGeometry>` :
    - `GetWindowRect` ;
    - `DwmGetWindowAttribute(DWMWA_EXTENDED_FRAME_BOUNDS)`, sinon le rectangle de la fenêtre ;
    - `resizable` = `WS_THICKFRAME` ;
    - `maximized` = `IsZoomed`.
  - `pub fn placeable(window: WindowHandle) -> bool` : la règle du Ruling 8. Elle réutilise `is_own_window`, `is_shell_class` (à rendre `pub(crate)` si besoin), `fullscreen_monitor`, `IsIconic`, `IsWindowVisible`, `DWMWA_CLOAKED` et `WS_CAPTION`.
  - `pub fn move_window(window: WindowHandle, outer: (i32, i32, i32, i32), restore_first: bool)` :
    - `ShowWindowAsync(SW_RESTORE)` si demandé ;
    - puis `SetWindowPos(.., SWP_ASYNCWINDOWPOS | SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER)`.
    - Un refus (UIPI, fenêtre élevée) n'est qu'une ligne du journal.
  - `pub struct Chord { pub ctrl: bool, pub alt: bool, pub shift: bool, pub win: bool, pub key: u16 }`, où `key` est un code de touche virtuelle.
  - `pub struct HotkeySet`, qui libère tout et termine son fil au `Drop` :
    - `pub fn register(chords: Vec<Chord>, on_press: impl Fn(usize) + Send + 'static) -> Result<(HotkeySet, Vec<usize>), HotkeyError>` ;
    - elle rend aussi les index des combinaisons déjà prises ; `Err` seulement si le fil ou la fenêtre ne naît pas.
    - Même patron que `hotkey.rs` : fenêtre message seule, enregistrement et désenregistrement sur le même fil, `MOD_NOREPEAT`, identifiant = index + 1.

- [ ] **Step 1: Write the failing tests**

```rust
#[test] fn geometry_of_a_window_of_ours_has_a_frame_inside_its_rect() {
    // create a WS_OVERLAPPEDWINDOW test window (hidden_window helpers or CreateWindowExW), show it, read it:
    // frame inside window, resizable true, maximized false; destroy it.
}
#[test] fn our_own_windows_are_never_placeable() { /* the same test window → placeable() == false (is_own_window) */ }
#[test] fn hotkey_set_reports_a_taken_chord_and_frees_all_on_drop() {
    // register [Ctrl+Alt+F13, Ctrl+Alt+F14]; a second set with [Ctrl+Alt+F13] gets taken == [0]; drop both;
    // a third set gets taken == [].
}
```

Les touches F13 et F14 ne servent à personne sur la machine de test. Les tests de raccourcis partagent un `Mutex`, comme dans `hotkey.rs`.

- [ ] **Step 2: Run them to see them fail** — `tools/win/berth-win cargo test -p berth-shell window_place hotkeys`, FAIL.
- [ ] **Step 3: Implement.** Commenter avec leur source :
  - les bordures invisibles (`DWMWA_EXTENDED_FRAME_BOUNDS`) ;
  - `SWP_ASYNCWINDOWPOS` (pas de blocage sur une application figée) ;
  - le refus UIPI.
- [ ] **Step 4: Run them to see them pass**, puis `tools/check.sh`.
- [ ] **Step 5: Commit** — `feat(shell): read and move a window, a set of global hotkeys`

---

### Task 6: Placement au clavier et menu d'ancrage

**Files:**
- Create: `apps/berth/src-tauri/src/placement.rs`, `apps/berth/src-tauri/src/placement/keys.rs`
- Modify:
  - `apps/berth/src-tauri/src/main.rs` ou `startup.rs` (démarrage) ;
  - `apps/berth/src-tauri/src/foreground.rs` (`AppAction::SnapLeft/SnapRight` → placement) ;
  - `crates/berth-shell/src/window_actions.rs` et `window_actions/tests.rs` (retirer `SnapLeft`, `SnapRight`) ;
  - `crates/berth-shell/examples/probe/actions.rs` ;
  - `apps/berth/src/views/bar/menus/AppMenu.tsx`, `BarWindow.test.tsx`.

**Interfaces:**
- Consumes:
  - `berth_core::placement::{plan_move, PlaceKey, WindowState}` ;
  - `Core::{window_gap, dock_strip, set_place_keys_taken}` ;
  - `berth_shell::{HotkeySet, Chord, window_geometry, placeable, move_window, foreground_window, monitors}` ;
  - `app::monitor_info`.
- Produces :
  - `pub fn place(app: &AppHandle, window: WindowHandle, key: PlaceKey)` : le chemin unique.
    - Il renonce si `!placeable` ou sans géométrie.
    - Il lit `gap` et `dock_strip` sous le verrou, puis le lâche ; il lit les écrans, calcule `plan_move`, puis appelle `move_window`.
    - Le glisser (tâche 8) et le menu passent par lui.
  - `pub fn start(app: &AppHandle)` : enregistre les huit combinaisons et range le `HotkeySet` dans l'état géré ; écrit `taken` dans le cœur puis publie.
  - `keys.rs` : `pub enum KeyAction { Place(PlaceKey), Maximize, RestoreOrMinimize }` et `pub fn bindings() -> Vec<(Chord, KeyAction)>`. Ce sont les huit Ctrl Alt, puis Win+← (`Place(LeftHalf)`), Win+→ (`Place(RightHalf)`), Win+↑ (`Maximize`) et Win+↓ (`RestoreOrMinimize`), toutes avec `win: true` (Ruling 18). Seules les huit Ctrl Alt prises vont dans `set_place_keys_taken` ; une Win prise donne une ligne du journal. `pub fn chord(key: PlaceKey) -> Chord` utilise les codes de touches virtuelles :
    - ← `0x25`, ↑ `0x26`, → `0x27`, ↓ `0x28` ;
    - U `0x55`, I `0x49`, J `0x4A`, K `0x4B` ;
    - toujours `ctrl` et `alt`.
- L'appui arrive sur le fil des raccourcis, qui appelle `place(app, foreground, key)` directement : aucun appel n'y bloque, grâce à `SWP_ASYNCWINDOWPOS`.

- [ ] **Step 1: Write the failing tests**

```rust
// keys.rs
#[test] fn every_place_has_its_own_ctrl_alt_chord() {
    let chords: Vec<_> = PlaceKey::ALL.iter().map(|&k| chord(k)).collect();
    assert!(chords.iter().all(|c| c.ctrl && c.alt && !c.shift));
    let keys: Vec<u16> = chords.iter().map(|c| c.key).collect();
    assert_eq!(keys, vec![0x25, 0x27, 0x26, 0x28, 0x55, 0x49, 0x4A, 0x4B]);
}
#[test] fn win_arrows_follow_the_ctrl_alt_ones() {
    let win: Vec<_> = bindings().into_iter().filter(|(c, _)| c.win).collect();
    assert!(win.iter().all(|(c, _)| !c.ctrl && !c.alt && !c.shift));
    assert_eq!(win.iter().map(|(c, a)| (c.key, *a)).collect::<Vec<_>>(), vec![
        (0x25, KeyAction::Place(PlaceKey::LeftHalf)), (0x27, KeyAction::Place(PlaceKey::RightHalf)),
        (0x26, KeyAction::Maximize), (0x28, KeyAction::RestoreOrMinimize)]);
}
```

```tsx
// BarWindow.test.tsx: the app menu shows « Ctrl Alt ← » for « Ancrer à gauche » and « Ctrl Alt → » for « Ancrer à droite »
```

- [ ] **Step 2: Run them to see them fail.**
- [ ] **Step 3: Implement.**
  - `Maximize` et `RestoreOrMinimize` passent par `berth_shell::act` (`ToggleMaximize` quand la fenêtre n'est pas agrandie, `Minimize` sinon), en ne visant que la fenêtre au premier plan et seulement si `placeable` le permet ; agrandie, `RestoreOrMinimize` restaure.
  - `AppAction::SnapLeft` → `placement::place(app, window, PlaceKey::LeftHalf)`, et de même à droite. Le reste de `AppAction` va toujours à `act`.
  - Dans `AppMenu.tsx`, `shortcut="Ctrl Alt ←"`, `keys="Control+Alt+ArrowLeft"`, et de même à droite.
- [ ] **Step 4: Run them to see them pass**, puis `tools/check.sh`.
- [ ] **Step 5: Commit** — `feat(app): keyboard window placement, the app menu snaps through Berth`

---

### Task 7: Coquille — crochet des déplacements, ancrage de Windows, garde

**Files:**
- Create: `crates/berth-shell/src/move_size.rs`, `crates/berth-shell/src/arranging.rs`
- Modify:
  - `crates/berth-shell/src/guard/marker.rs` (+ `guard/marker/*` tests), là où les actions s'exécutent (`guard/mod.rs`, `restore`) ;
  - `crates/berth-shell/src/lib.rs`.

**Interfaces:**
- Produces:
  - `pub enum MoveSizeEvent { Start(WindowHandle), End(WindowHandle), Moved(WindowHandle) }`.
  - `pub struct MoveSizeHook`, qui décroche et termine son fil au `Drop` :
    - `pub fn start(on_event: impl Fn(MoveSizeEvent) + Send + 'static) -> std::io::Result<MoveSizeHook>` ;
    - un fil à lui, `SetWinEventHook(EVENT_SYSTEM_MOVESIZESTART, EVENT_SYSTEM_MOVESIZEEND, …, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS)` ;
    - un second crochet `EVENT_OBJECT_LOCATIONCHANGE` filtré sur `OBJID_WINDOW` et `CHILDID_SELF`, qui donne `Moved` ;
    - la boucle de messages de `hidden_window::pump`.
  - `pub fn window_arranging() -> Option<bool>` et `pub fn set_window_arranging(on: bool) -> bool`, sur `SystemParametersInfoW` avec `SPIF_SENDCHANGE` (Ruling 13).
  - `RestoreAction::WindowArranging { on: bool }` :
    - exécutée par la garde et par `restore` ;
    - elle appelle `set_window_arranging(on)` ;
    - elle est gardée par la fusion des marqueurs, comme `ShowNativeTaskbar`, et n'est jamais en double.

- [ ] **Step 1: Write the failing tests**

```rust
#[test] fn window_arranging_round_trips_and_is_kept_on_merge() {
    // serialize/deserialize the action; a marker rewritten with other actions keeps one WindowArranging { on: true }
}
#[test] fn arranging_can_be_read_written_and_put_back() {
    // on Windows: read v, set !v, read == !v, set v, read == v (restores the machine's value even on failure: guard in Drop)
}
#[test] fn hook_starts_and_stops() { /* start with a no-op, drop, no hang */ }
```

- [ ] **Step 2: Run them to see them fail.**
- [ ] **Step 3: Implement.** Commenter les sources :
  - `SPI_SETWINARRANGING` ;
  - les WinEvents hors contexte, qui arrivent par la file du fil qui a posé le crochet ;
  - le filtre `OBJID_WINDOW`.
- [ ] **Step 4: Run them to see them pass**, puis `tools/check.sh`.
- [ ] **Step 5: Commit** — `feat(shell): move-size hook, Windows snap setting and its guard action`

---

### Task 8: Placement à la souris

**Files:**
- Create: `apps/berth/src-tauri/src/placement/drag.rs`, `apps/berth/src-tauri/src/placement/arranging.rs`
- Modify:
  - `apps/berth/src-tauri/src/placement.rs` ;
  - l'écriture du marqueur de garde (là où `marker_windows` et les actions sont réunies, dans `bar`) ;
  - la sortie (`lifecycle.rs`).

**Interfaces:**
- Consumes:
  - `MoveSizeHook`, `DragTracker`, `cancelled` ;
  - `placement::place` (tâche 6) ;
  - `berth_shell::{Plate, cursor_position, window_geometry, placeable, window_arranging, set_window_arranging}` ;
  - `RestoreAction::WindowArranging`.
- Produces:
  - `arranging.rs` :
    - `pub fn take_over(app)` au démarrage : lit la valeur, inscrit l'action dans le marqueur si `on`, puis coupe.
    - `pub fn give_back()` à la sortie, avant la suppression du marqueur.
  - `drag.rs` : une session par boucle de déplacement.
    - `Start(w)` : si `placeable(w)`, la session s'ouvre avec le cadre de départ et les écrans lus une fois.
    - Un fil `placement-drag` lit le curseur toutes les 16 ms tant que la session vit, et poste chaque lecture au fil principal.
    - Le fil principal appelle `DragTracker::update`, puis :
      - zone changée → l'aperçu se place (`target_rect`, sur le cadre visible) ou se cache ;
      - `resized()` → l'aperçu se cache, et la session reste muette.
    - `End(w)` : la session se ferme et l'aperçu se cache. Si une zone est active, que ce n'est pas un redimensionnement et que `!cancelled`, alors `placement::place(app, w, key)`.
    - Les `Moved` ne servent qu'à la tâche 9.
- Les `Plate` vivent sur le fil principal, comme celle du dock.

- [ ] **Step 1: Write the failing tests.** La logique est dans le cœur (tâche 2). Ici, un test pur de la décision de fin :

```rust
#[test] fn drop_places_only_an_active_unresized_uncancelled_drag() {
    assert_eq!(on_drop(Some(PlaceKey::LeftHalf), false, F, F_MOVED), Some(PlaceKey::LeftHalf));
    assert_eq!(on_drop(Some(PlaceKey::LeftHalf), true, F, F_MOVED), None);
    assert_eq!(on_drop(Some(PlaceKey::LeftHalf), false, F, F), None);
    assert_eq!(on_drop(None, false, F, F_MOVED), None);
}
```

- [ ] **Step 2: Run it to see it fail.**
- [ ] **Step 3: Implement.** Le journal reçoit une ligne quand l'ancrage est coupé et quand il est rendu. Il reçoit aussi une ligne si l'aperçu n'a pas son acrylique (même règle que le dock).
- [ ] **Step 4: Run it to see it pass**, puis `tools/check.sh`.
- [ ] **Step 5: Commit** — `feat(app): drag a window to an edge or a corner to place it`

---

### Task 9: Le dock sans app bar, masqué devant une fenêtre agrandie

**Files:**
- Modify:
  - `apps/berth/src-tauri/src/dock.rs` et `dock/changes.rs`, `dock/window.rs`, `dock/pointer.rs` ;
  - `apps/berth/src-tauri/src/bar.rs` (`observe_foreground` remplit `maximized_on`) ;
  - `apps/berth/src-tauri/src/app/catchup.rs` (`strips_clear` sans dock) ;
  - `apps/berth/src-tauri/src/placement.rs` (les `Moved` de la fenêtre au premier plan appellent `bar::observe_foreground`).
- Test: `dock/changes.rs` (tests existants adaptés)

**Interfaces:**
- Consumes: `Observation.maximized_on`, `reveal_step`, `Core::set_dock_revealed` (tâche 3) ; `MoveSizeEvent::Moved` (tâche 7).
- Produces:
  - Le dock :
    - n'est plus enregistré comme `AppBar` ;
    - `DockChange` perd la réservation ;
    - le placement passe par un `SetWindowPos` direct, déjà en place pour d'autres fenêtres (`desktop_layer::place` ou la fonction de la fenêtre de la barre ; garder le double déplacement s'il reste utile au changement d'échelle) ;
    - sort de `marker_windows` ;
    - n'est plus réenregistré au redémarrage d'Explorer.
  - `pointer.rs` : le fil `dock-cursor` lit aussi le curseur pendant que le dock est masqué pour une fenêtre agrandie (pas en plein écran). Il poste un `reveal_step` au fil principal quand la valeur change ; `set_dock_revealed`, puis synchronisation.
  - `observe_foreground` :
    - `maximized_on` = l'écran de la fenêtre au premier plan si `berth_shell::is_maximized(w)`, et si ce n'est pas une fenêtre de Berth ;
    - appelé aussi sur `Moved` quand la fenêtre déplacée est celle du premier plan (agrandir ou restaurer ne change pas le premier plan).

- [ ] **Step 1: Write the failing tests** — dans `dock/changes.rs` :
  - `no_reserve_change_is_ever_made` : aucun `DockChange` de réservation n'existe plus ; le test liste les changements d'une création ;
  - `hidden_for_a_maximized_window_then_shown_when_revealed`.
- [ ] **Step 2: Run them to see them fail.**
- [ ] **Step 3: Implement.** Mettre à jour la doc du module `dock.rs` : plus d'app bar ; la raison est ADR 0010, qui remplace la partie « App bar of the bottom edge » de l'ADR 0007.
- [ ] **Step 4: Run them to see them pass**, puis `tools/check.sh`.
- [ ] **Step 5: Commit** — `feat(dock): no reserved strip, hidden before a maximized window, back at the bottom edge`

---

### Task 10: Documentation, rendu de la page, ADR 0010

**Files:**
- Create: `docs/adr/0010-window-placement.md`
- Modify:
  - `docs/adr/0007-dock-window.md` (statut : la partie app bar est remplacée par 0010) ;
  - `crates/berth-core/README.md`, `crates/berth-shell/README.md`, `apps/berth/README.md` (interfaces nouvelles).
- Rendu : capture Playwright de la page Fenêtres (sombre et clair), comparée à la maquette `pgFenetres`, dans `docs/recette/captures/lot-6/render-windows-*.png`, avec l'outil de rendu des lots précédents (`tools/render/`).

- [ ] **Step 1: Écrire l'ADR 0010.**
  - Contexte : la demande, les deux décisions du propriétaire, l'ancrage de Windows et le dock app bar.
  - Décision : Rulings 1 à 3, 7, 8, 10 à 15.
  - Conséquences : la fenêtre agrandie couvre le bas, le retour du dock au bord, la garde, et les mesures attendues du banc.
- [ ] **Step 2: Rendu de la page**, comparé à la maquette ; écarts corrigés ou notés.
- [ ] **Step 3: `cargo doc` et TypeDoc sans avertissement** (via `tools/check.sh` et la génération TypeDoc des lots précédents).
- [ ] **Step 4: Commit** — `docs: ADR 0010 window placement, READMEs, Windows page renders`

---

### Task 11: Recette sur Windows

**Files:**
- Create: `docs/recette/lot-6.md`, `docs/recette/captures/lot-6/l6-*.png`

**Préparation :**
- Demander un créneau à Nova. Sauvegarder `settings.json` de debug. Relever :
  - `SPI_GETWINARRANGING` (sonde) ;
  - `bt mon` ;
  - l'état des barres.
- Fenêtre de test : une fenêtre créée par le banc lui-même, redimensionnable avec barre de titre (formulaire WinForms par PowerShell, titre « berth-lot6-test »), dont on note le pid et le hwnd. Une seconde, de taille fixe (`FormBorderStyle = FixedDialog`).
- Avant chaque touche ou glisser : `bt fg` doit rendre ce hwnd, sinon on s'arrête.

**Scénarios** (attendu, mesure par la sonde `--window <hwnd>`) :
1. Ctrl Alt ← et → sur le principal (125 %) : cadre à 12 px des bords et du dock, moitiés égales. Marge 0, puis 24 : 0 et 30 px.
2. Ctrl Alt ↑ et ↓ : remplir, centrer (taille gardée).
3. Ctrl Alt U I J K : quatre quarts, 12 px entre eux.
4. Le même sur l'écran portrait (150 %) : 15 px.
5. Fenêtre agrandie, puis Ctrl Alt ← : restaurée puis posée.
6. Fenêtre de taille fixe, puis Ctrl Alt U : centrée dans le quart.
7. Glisser par la barre de titre (`bt drag`) :
   - vers le bord droit du principal : aperçu visible pendant le glisser (capture), puis moitié ;
   - vers le haut : remplir ;
   - coin haut droit : quart ;
   - bord gauche partagé : moitié après la pause seulement ;
   - redimensionner par un bord : rien.
8. Ancrage de Windows coupé pendant que Berth tourne : un glisser vers le haut ne montre pas la barre d'ancrage de Windows. Rendu après `berth-win stop`, relu par la sonde. Si la coupure de session ne suffit pas, appliquer le repli du Ruling 13, puis le noter.
9. Agrandir la fenêtre de test :
   - son cadre va de sous la barre jusqu'en bas de l'écran ;
   - le dock se masque ;
   - le pointeur au bas de l'écran le fait revenir, et il repart en remontant ;
   - restaurer la fenêtre le rend.
10. Tuiles de widgets : aucune sous le dock.
11. Menu de l'application active (sur la fenêtre de test) : « Ancrer à gauche » pose la moitié.
12. Plantage simulé (processus de debug tué par son pid) pendant un glisser, l'aperçu étant affiché :
    - l'aperçu disparaît avec le processus ;
    - la garde rend l'ancrage de Windows à sa valeur d'avant, et la barre native.
13. Une fenêtre de test agrandie avant le lancement de Berth : au démarrage, elle va jusqu'en bas de l'écran. À l'arrêt, elle s'arrête au-dessus de la barre native rendue.
14. Win+← → ↑ ↓ sur la fenêtre de test : moitiés, agrandir, restaurer puis réduire. Si une combinaison Win est refusée, le noter.

- [ ] **Step 1: Jouer les scénarios, capturer.** Les captures sont découpées pour ne montrer aucune donnée du propriétaire.
- [ ] **Step 2: Rendre l'état de référence.**
  - Réglages de debug : même sha256.
  - Ancrage de Windows à sa valeur relevée.
  - `bt mon` identique.
  - Fenêtres de test fermées.
  - « banc libre » à Nova.
- [ ] **Step 3: Écrire `docs/recette/lot-6.md`** (mesuré et non mesuré). Reporter les mesures dans les faits techniques de la spec, et dans les conséquences de l'ADR 0010.
- [ ] **Step 4: Commit** — `docs: lot 6 acceptance run`
