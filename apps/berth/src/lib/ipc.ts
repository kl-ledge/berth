import { invoke } from "@tauri-apps/api/core";
import type { BadLine } from "../views/host/hostMessages";
import type {
  ExternalAccess,
  ExternalBarLine,
  AccentChoice,
  AppKey,
  Coords,
  DockApps,
  DockHide,
  DockScreens,
  FileManager,
  LolQueue,
  MediaCommand,
  Motion,
  PanelTarget,
  Place,
  Snapshot,
  ThemeChoice,
  TileSize,
  TransparencyMode,
  TransparencySlider,
  WidgetKind,
} from "./snapshot";

/** Why the core refused an intent; nothing changed. */
export type Refusal = "noRoom" | "locked" | "unknownInstance" | "unknownApp" | "badKind" | "emptyProgram" | "filesSlot" | "badColour" | "badValue";

/** Why a place search failed: the request or its answer did not go through. */
export type SearchError = "offline";

/** What a settings page is asked for: an installed widget's page, or installing a widget (on the Widgets page). */
export type SettingsTarget = { external: WidgetKind } | { allow: WidgetKind } | "install";

/**
 * What comes with a settings page: `highlight` lights the page's target card (a widget menu's « Réglages de X… »),
 * `target` says which part of the page is meant.
 */
export interface SettingsOpenOptions {
  highlight?: boolean;
  target?: SettingsTarget;
}

/** A page of the settings window. */
export type SettingsPage =
  "appearance" | "topbar" | "dock" | "widgets" | "weather" | "aircraft" | "lol" | "mercedes" | "windows" | "general" | "about";

/**
 * What the one menu window opens on: a desktop tile, a dock app with the monitor of the dock
 * it was opened from, or the dock's background.
 */
export type MenuTarget = { kind: "tile"; id: number } | { kind: "dockApp"; key: AppKey; monitor: string | null } | { kind: "dockBackground" };

/** The size of a menu's card, in CSS pixels, which the menu window is fitted to. */
export interface CardSize {
  /** Width of the card. */
  width: number;
  /** Height of the card. */
  height: number;
}

/**
 * What choosing an archive gave: nothing, a file that is no widget and why, or a widget that
 * waits under `token`, with the one it `replaces` when its id is already installed: another widget
 * perhaps, hence its name (a `null` version: it has none, or is in error).
 */
export type PickedWidget =
  | { state: "cancelled" }
  | { state: "invalid"; file: string; reason: string }
  | {
      state: "ready";
      token: string;
      id: WidgetKind;
      name: string;
      version: string | null;
      replaces: { name: string; version: string | null } | null;
    };

/** Where the widget gallery opens: the screen of a tile, or a screen by its id (a bar's). */
export type GalleryAt = { kind: "tile"; id: number } | { kind: "monitor"; id: string };

/** A rectangle of a view, in logical pixels from the window's top-left. */
export interface CardRect {
  /** Left edge. */
  x: number;
  /** Top edge. */
  y: number;
  /** Width. */
  width: number;
  /** Height. */
  height: number;
}

/**
 * Why the panel view closes the bar's panel: `"dismiss"` (Escape, a press outside, a
 * choice handled elsewhere) gives the foreground back to the window in front at the
 * opening; `"page"` (a Windows Settings page opening) hands nothing back, so the page
 * comes forward. Menu actions and « Fenêtre » picks close it through
 * {@link intents.appAction} and {@link intents.appActivate} instead.
 */
export type PanelClose = "dismiss" | "page";

/** A Windows Settings page the control center links to. */
export type SystemPage = "sound" | "volumeMixer" | "network" | "bluetooth" | "notifications" | "power";

/** A web page the About page links to; Rust holds the addresses. */
export type WebLink = "source" | "releases" | "issues" | "openMeteo" | "adsbLol" | "adsbdb";

/** A click on a notification icon. */
export type TrayButton = "left" | "right" | "double";

/** An action of the active application's menu, on the window in front. */
export type AppAction = "minimize" | "toggleMaximize" | "fullscreen" | "snapLeft" | "snapRight" | "close" | "quitApp" | "help";

/** An action of the session menu; restart and shut down ask first. */
export type SessionAction = "openRecycleBin" | "emptyRecycleBin" | "lock" | "sleep" | "restart" | "shutDown";

/** A window of an application, as the active application's menu or the dock lists it. */
export interface AppWindowItem {
  /** Id to pass to {@link intents.appActivate} or {@link intents.dockActivateWindow}, valid until the next list. */
  id: number;
  /** The window's title. */
  title: string;
  /** Whether it is the window in front. */
  current: boolean;
}

/**
 * Why `appActivate` or `dockActivateWindow` did nothing: the id is from an older list, or
 * (for `appActivate`) another application is in front.
 */
export type ActivateRefusal = "staleWindow";

/** How the preview panel lays its windows out: cards `width` logical px wide, or a list of titles. */
export type PreviewLayout = { kind: "cards"; width: number } | { kind: "list" };

/** A window of the preview panel. */
export interface PreviewWindow {
  /** Id to pass to {@link intents.previewActivate}, {@link intents.previewCloseWindow} and {@link intents.previewPeek}, valid until the next content. */
  id: number;
  /** The window's title. */
  title: string;
  /** Whether it is the window in front. */
  current: boolean;
  /** The window's size as DWM measures it; `null` when Windows gives no picture of it. */
  source: { width: number; height: number } | null;
}

/** What the preview panel draws. */
export interface PreviewContent {
  /** The opening this content is for; {@link intents.previewReady} sends it back. */
  opening: number;
  /** The hover this content is for: the same while the panel stays on one app, so a refreshed content does not enter again. */
  session: number;
  /** The application's name. */
  name: string;
  /** The application's icon, for {@link intents.dockIcon}. */
  iconId: string | null;
  /** The tallest the panel may be, in logical px. */
  maxHeight: number;
  /** Cards or a list. */
  layout: PreviewLayout;
  /** The windows, in the order Berth first saw them. */
  windows: PreviewWindow[];
}

/** Where a window's picture goes, in logical px from the preview view's top-left. */
export interface PreviewShot {
  /** The window's id. */
  id: number;
  /** Left edge. */
  x: number;
  /** Top edge. */
  y: number;
  /** Width. */
  width: number;
  /** Height. */
  height: number;
}

/** The dock app under the pointer, with its icon's centre in logical px from the dock view's left. */
export interface DockHover {
  /** The app. */
  key: AppKey;
  /** The icon's centre. */
  center: number;
}

/** The kind of a search result, which is also the group it is listed in. */
export type Kind = "app" | "setting" | "file" | "calc" | "web";

/** One search result. */
export interface Hit {
  /** Opaque key to pass to {@link intents.searchOpen}; unique among the results of a query. */
  key: string;
  /** Its kind. */
  kind: Kind;
  /** The text of the row. */
  title: string;
  /** A secondary text: a file's folder, a calculation's input, « Réglages » for a setting. */
  subtitle: string | null;
  /** Icon to ask {@link intents.searchIcon} for; only applications carry one. */
  iconId: string | null;
}

/** The results of one kind, best first. */
export interface Group {
  /** The kind of every hit of the group. */
  kind: Kind;
  /** Its hits. */
  hits: Hit[];
}

/** The answer to a query, tagged with the id the view sent. */
export interface Results {
  /** The id of the query this answers. */
  queryId: number;
  /** The best result, not repeated in its group; never a file. */
  top: Hit | null;
  /** The groups, in display order, none empty. */
  groups: Group[];
}

/** Why `searchOpen` did nothing: the key is not among the latest results, or Windows could not open it. */
export type SearchRefusal = "unknownResult" | "failed";

/**
 * The dock shell's rectangle in logical px from the dock view's top-left, with the view's
 * height at the measure: Rust anchors it on the window's bottom edge, which stays put
 * while the window grows upwards under the pointer.
 */
export interface ShellRect {
  /** Left edge. */
  x: number;
  /** Top edge. */
  y: number;
  /** Width. */
  width: number;
  /** Height. */
  height: number;
  /** Height of the whole dock view. */
  viewHeight: number;
  /**
   * The view's `devicePixelRatio` at the measure: Rust maps the rectangle to the screen
   * with the scale the view really draws at, which can lag behind its window's after a wake.
   */
  ratio: number;
}

/**
 * Where a message stands among those of a dock view, for the messages whose order matters:
 * the shell's reports, and the pointer's (hovers and dismissals). Messages may reach Rust
 * out of order: within a session Rust drops one counted before the last it took of the same
 * kind, hovers and dismissals being one kind; a new session (the view reloaded) is always
 * heard.
 */
export interface ReportStamp {
  /** Random id of the view's document, drawn once per load. */
  session: string;
  /** Count of the document's stamped messages, of every kind, growing from 1. */
  seq: number;
}

/**
 * The only way a view talks to Rust: one function per registered command,
 * with the command's own argument names.
 */
export const intents = {
  /** Returns the current snapshot, for a first paint. */
  getSnapshot: () => invoke<unknown>("get_snapshot") as Promise<Snapshot>,
  /** Starts dragging tile `id` with the cursor. */
  grab: (id: number) => invoke<void>("widget_grab", { id }),
  /** Removes tile `id`. */
  remove: (id: number) => invoke<void>("widget_remove", { id }),
  /** Duplicates tile `id` (same kind and size, on its screen); resolves to the copy's id, which flies in from the original. */
  duplicate: (id: number) => invoke<number>("widget_duplicate", { id }),
  /** Says tile `id`'s view is drawn and listens: Rust shows a flying tile and lets it take off. */
  tileDrawn: (id: number) => invoke<void>("tile_drawn", { id }),
  /** Passes on a press the external view of tile `id` announces; Rust checks the mouse, then acts as for any tile. */
  externalPress: (id: number, button: number) => invoke<void>("external_press", { id, button }),
  /** Passes on a right click the external view of tile `id` announces; Rust opens the menu if one was really made there. */
  externalMenu: (id: number) => invoke<void>("external_menu", { id }),
  /** Passes on the pointer entering (`over`) or leaving the external view of tile `id`; Rust checks an entry. */
  externalHover: (id: number, over: boolean) => invoke<void>("external_hover", { id, over }),
  /** Ends the process of the stuck view of tile `id`, whose frame must still be in the page; resolves once it is gone, or could not be ended. */
  externalStop: (id: number) => invoke<void>("external_stop", { id }),
  /** Adds a tile of `kind` at its smallest size on the screen of the settings window; resolves to its id, or rejects with a {@link Refusal}: `noRoom` when that screen is full. */
  addWidget: (kind: WidgetKind) => invoke<number>("widget_add", { kind }),
  /** Ends the process of the stuck view that previews `widget` in the settings, whose frame must still be in the page; resolves once it is gone, or could not be ended. */
  externalStopPreview: (widget: WidgetKind) => invoke<void>("external_stop_preview", { widget }),
  /** Sets the setting `key` of the external widget `widget`; rejects with a {@link Refusal}. */
  setExternal: (widget: WidgetKind, key: string, value: unknown) => invoke<void>("external_set", { widget, key, value }),
  /** Has the person choose the `.zip` of a widget in Windows' dialog and unpacks it; rejects, as the four below, with the French line to show. */
  externalPick: () => invoke<PickedWidget>("external_pick"),
  /** Installs the archive that waits under `token`, used once. */
  externalInstall: (token: string) => invoke<void>("external_install", { token }),
  /** Drops the archive that waits under `token`. */
  externalDiscard: (token: string) => invoke<void>("external_discard", { token }),
  /** Removes the installed widget `id`, its folder and its settings; its tiles stay. */
  externalUninstall: (id: WidgetKind) => invoke<void>("external_uninstall", { id }),
  /** Allows installed widget `widget` what the person was shown, `seen`; rejects with the {@link Refusal} `badValue` when it asks for something else by now. */
  externalAllow: (widget: WidgetKind, seen: ExternalAccess) => invoke<void>("external_allow", { widget, seen }),
  /** Withdraws the agreement given to `widget`; its program ends at once. */
  externalForbid: (widget: WidgetKind) => invoke<void>("external_forbid", { widget }),
  /** Starts the program of `widget` again, after it gave up; from the settings. */
  externalRestart: (widget: WidgetKind) => invoke<void>("external_restart", { widget }),
  /** Opens the log of the program of `widget`; rejects with the French line to show. */
  externalOpenLog: (widget: WidgetKind) => invoke<void>("external_open_log", { widget }),
  /** Says whose page the settings show, `null` for none: its program runs meanwhile. */
  externalPage: (widget: WidgetKind | null) => invoke<void>("external_page", { widget }),
  /** The last data of the program of the widget whose page is open; `null` when there is none. */
  externalPageData: () => invoke<unknown>("external_page_data"),
  /** The lists and lines that the program of `widget` gives its page, by name; none while it does not run. */
  externalLive: (widget: WidgetKind) => invoke<unknown>("external_live", { widget }),
  /** Keeps `value` as the key `key` of `widget`; rejects with the French line to show, as the three below. */
  externalSecretSet: (widget: WidgetKind, key: string, value: string) => invoke<void>("external_secret_set", { widget, key, value }),
  /** Deletes the key kept for the setting `key`. */
  externalSecretClear: (widget: WidgetKind, key: string) => invoke<void>("external_secret_clear", { widget, key }),
  /** Has the program of `widget` sign in to its account `key`, a minute at most; dropped when its page is left. */
  externalSignIn: (widget: WidgetKind, key: string, fields: Record<string, string>) => invoke<void>("external_sign_in", { widget, key, fields }),
  /** Signs `widget` out of its account `key`. */
  externalSignOut: (widget: WidgetKind, key: string) => invoke<void>("external_sign_out", { widget, key }),
  /** The last data of the program of this tile's widget; `null` when there is none. */
  externalData: () => invoke<unknown>("external_data"),
  /** Asks the program of this tile's widget for `name`; resolves to its answer, or rejects with the French line for the view. */
  externalAction: (name: string, payload: unknown) => invoke<unknown>("external_action", { name, payload }),
  /** Starts the program of this tile's widget again, after it gave up. */
  externalRestartTile: () => invoke<void>("external_restart_tile"),
  /** Reads the last data of the program of a widget of the bar; `null` for none. For the bar's hidden window alone. */
  externalBarData: (widget: WidgetKind) => invoke<unknown>("external_bar_data", { widget }),
  /** Asks the program of a widget of the bar for an action its last line offers. From the bar's menu alone. */
  externalBarAction: (widget: WidgetKind, action: string, payload: unknown) => invoke<void>("external_bar_action", { widget, action, payload }),
  /** Loads the bar view of `widget` again, after it froze. */
  externalBarReload: (widget: WidgetKind) => invoke<void>("external_bar_reload", { widget }),
  /** Hands Rust the `line` that the bar view of `widget` gave, with the revision and the attempt it was loaded with. */
  externalBarLine: (given: { widget: WidgetKind; revision: number; attempt: number; line: unknown }) => invoke<void>("external_bar_line", given),
  /** Tells Rust that the bar view of `widget` gave no line, and `why`, for its log. */
  externalBarBad: (given: { widget: WidgetKind; revision: number; attempt: number; why: BadLine }) => invoke<void>("external_bar_bad", given),
  /**
   * Ends the process of the stuck bar view of `widget`, whose frame must still be in the page; resolves once it is gone, or
   * could not be ended. The revision and the attempt are those it was loaded with: another may have been asked for since.
   */
  externalStopBar: (loaded: { widget: WidgetKind; revision: number; attempt: number }) => invoke<void>("external_stop_bar", loaded),
  /** Has Rust read a `line` as the bar would, for the preview of `widget`: nothing is kept. `null` is nothing to show; rejects a wrong line with the field at fault. */
  externalBarRead: (widget: WidgetKind, line: unknown) => invoke<ExternalBarLine | null>("external_bar_read", { widget, line }),
  /** Tells Rust that the hidden window of the bar has no frame left. */
  externalBarIdle: () => invoke<void>("external_bar_idle"),
  /** Opens the folder of the installed widgets. */
  externalOpenFolder: () => invoke<void>("external_open_folder"),
  /** Changes the size of tile `id`. */
  resize: (id: number, size: TileSize) => invoke<void>("widget_resize", { id, size }),
  /** Locks or unlocks the layout. */
  setLocked: (locked: boolean) => invoke<void>("set_locked", { locked }),
  /** Sets the widget scale in percent. */
  setWidgetPct: (pct: number) => invoke<void>("set_widget_pct", { pct }),
  /** Turns start-with-Windows on or off. */
  setAutostart: (on: boolean) => invoke<void>("set_autostart", { on }),
  /** Looks up places matching `query`; rejects with {@link SearchError} when offline. */
  weatherSearch: (query: string) => invoke<Place[]>("weather_search", { query }),
  /** Chooses the weather place, or clears it with `null`; the forecast refreshes. */
  weatherSetPlace: (place: Place | null) => invoke<void>("weather_set_place", { place }),
  /** Sends a transport command to the player of the system media session. */
  mediaCommand: (action: MediaCommand) => invoke<void>("media_command", { action }),
  /** The cover with id `id` as a data URL; `null` once another cover is current. */
  mediaArt: (id: string) => invoke<string | null>("media_art", { id }),
  /** Sends action `name` of the bar widget of kind `kind` to the widget's source (its `bar_action`). */
  barWidgetAction: (kind: string, name: string, payload: unknown) => invoke<unknown>("bar_widget_action", { kind, name, payload }),
  /** Sends action `name` of tile `tile`, a widget of kind `kind`, to the widget's source. */
  widgetAction: (kind: string, tile: number, name: string, payload: unknown) => invoke<unknown>("widget_action", { kind, tile, name, payload }),
  /**
   * Shows and focuses the settings window. With `page`, on that page; without, a new
   * window opens on Appearance and an open one keeps its page. `options.highlight` lights the page's target card,
   * `options.target` says which part of the page is meant.
   */
  openSettings: (page?: SettingsPage, options?: SettingsOpenOptions) =>
    invoke<void>("open_settings", {
      page,
      ...(options?.highlight && { highlight: true }),
      ...(options?.target && { target: options.target }),
    }),
  /** Hides the settings window, which keeps its page. */
  closeSettings: () => invoke<void>("close_settings"),
  /** Hides the « Quoi de neuf » window and remembers the installed version as seen. */
  closeWhatsNew: () => invoke<void>("close_whats_new"),
  /** Opens the « Quoi de neuf » window again, from Réglages › À propos. */
  openWhatsNew: () => invoke<void>("open_whats_new"),
  /** Quits Berth. */
  quit: () => invoke<void>("quit"),
  /**
   * Looks for a newer Berth now, without waiting for the periodic check, and downloads it;
   * the snapshot's `update` follows. Does nothing while a check or a download runs, or once
   * an update is ready.
   */
  checkForUpdate: () => invoke<void>("check_for_update"),
  /**
   * Installs the downloaded update: Berth quits, the installer runs, then starts the new
   * version. Does nothing when no update is ready.
   */
  installUpdate: () => invoke<void>("install_update"),
  /**
   * Opens the menu of `target` at the cursor; rejects with {@link Refusal} `"unknownInstance"`
   * for an unknown tile, `"unknownApp"` for an app neither pinned nor running.
   */
  openMenu: (target: MenuTarget) => invoke<void>("open_menu", { target }),
  /**
   * Fits the menu window to `card`, then shows and focuses it, once the menu view has drawn
   * `target`; Rust answers an outdated target by sending the latest opening again.
   */
  showMenu: (target: MenuTarget, card: CardSize) => invoke<void>("show_menu", { target, card }),
  /** Hides the menu window. */
  closeMenu: () => invoke<void>("close_menu"),
  /**
   * Opens the widget gallery above the dock of the screen `at` names (a tile's, a bar's);
   * without `at`, of the screen under the calling window. Rejects with {@link Refusal}
   * `"unknownInstance"` for a tile that is not shown.
   */
  openWidgetGallery: (at?: GalleryAt) => invoke<void>("open_widget_gallery", at ? { at } : {}),
  /** Shows the gallery window above the dock, once the view has drawn opening `count`. */
  showGallery: (count: number) => invoke<void>("show_gallery", { count }),
  /** Closes the gallery, handing the foreground back to the window that had it. */
  closeGallery: () => invoke<void>("close_gallery"),
  /** The pointer entered (`over`) or left tile `id`: its size pill shows 300 ms after an entry, and hides 250 ms after the pointer left the tile and the pill. */
  sizePillHover: (id: number, over: boolean) => invoke<void>("size_pill_hover", { id, over }),
  /** The pointer entered (`over`) or left the size pill, which stays while the pointer is on it. */
  sizePillPointer: (over: boolean) => invoke<void>("size_pill_pointer", { over }),
  /** Fits the size pill to `card` on tile `id`'s bottom edge and shows it without activating it, once the view has drawn opening `count`. */
  showSizePill: (id: number, count: number, card: CardSize) => invoke<void>("show_size_pill", { id, count, card }),
  /** Shows the resize handle on tile `id`'s corner without activating it, once the view has drawn opening `count`. */
  showSizeGrip: (id: number, count: number) => invoke<void>("show_size_grip", { id, count }),
  /** The pointer entered (`over`) or left the resize handle, which stays, with the pill, while the pointer is on it. */
  sizeGripPointer: (over: boolean) => invoke<void>("size_grip_pointer", { over }),
  /** The handle of tile `id` was pressed: Rust follows the pointer and, on release, gives the tile the size shown if it can take it. */
  resizeGrab: (id: number) => invoke<void>("widget_resize_grab", { id }),
  /**
   * Adds a widget of `kind` at `size` on the gallery's screen, flying from `card` (its place in
   * the gallery); the gallery then closes. Rejects with {@link Refusal} `"noRoom"` when the
   * screen is full, `"badValue"` when the widget does not allow `size`, and the gallery stays.
   */
  galleryAdd: (kind: WidgetKind, size: TileSize, card: CardRect) => invoke<number>("gallery_add", { kind, size, card }),
  /** The desktop picture of the gallery's screen as a PNG data URL; `null` when there is none to read. */
  galleryWallpaper: () => invoke<string | null>("gallery_wallpaper"),
  /**
   * Opens the panel window on `target` under the bar of `monitor`, its card's left edge
   * `anchorX` logical px from the bar's left edge (the strip's zoom included, as
   * `getBoundingClientRect` measures it); the first item takes the focus when
   * `focusFirst`. It replaces the panel open; the same panel, already shown, closes.
   */
  openPanel: (monitor: string, target: PanelTarget, anchorX: number, focusFirst: boolean) =>
    invoke<void>("open_panel", { monitor, target, anchorX, focusFirst }),
  /**
   * Fits the panel window to its card of `size` under the bar and shows it, once the panel
   * view has drawn opening number `count`; Rust answers an outdated one by sending the
   * latest opening again.
   */
  showPanel: (count: number, size: CardSize) => invoke<void>("show_panel", { count, size }),
  /**
   * Closes the panel window; see {@link PanelClose} for what each choice hands back. With
   * `count` (the panel view's), only while that opening is the one in progress.
   */
  closePanel: (choice: PanelClose, count?: number) => invoke<void>("close_panel", { choice, count }),
  /** Asks the bar under the open panel to open its menu before (`-1`) or after (`1`): ← and →. */
  walkPanel: (step: 1 | -1) => invoke<void>("walk_panel", { step }),
  /** Sets the top bar scale in percent; the core snaps it to steps of 5 within 75..150. */
  setBarPct: (pct: number) => invoke<void>("set_bar_pct", { pct }),
  /** Sets the widgets shown in the middle of the top bar, in bar order. */
  setBarWidgets: (kinds: WidgetKind[]) => invoke<void>("set_bar_widgets", { kinds }),
  /** Sets the theme of Berth's windows: Auto follows Windows, Light or Dark hold whatever Windows wears. */
  setTheme: (theme: ThemeChoice) => invoke<void>("set_theme", { theme }),
  /** Sets Berth's accent colour; Windows' own is never touched. */
  setAccent: (accent: AccentChoice) => invoke<void>("set_accent", { accent }),
  /** Sets the free colour behind the « Personnalisée » accent, as `#rrggbb`; a malformed one is refused (`badColour`). */
  setAccentCustom: (hex: string) => invoke<void>("set_accent_custom", { hex }),
  /** Moves one « Transparence » slider, 0 to 100: 0 opaque, 100 no background. */
  setTransparency: (slider: TransparencySlider, pct: number) => invoke<void>("set_transparency", { slider, pct }),
  /** Chooses between one transparency for all of Berth and one per part; both sets of values are kept. */
  setTransparencyMode: (mode: TransparencyMode) => invoke<void>("set_transparency_mode", { mode }),
  /** Sets how much Berth moves: `system` (as Windows says), `reduced` or `none`. */
  setMotion: (motion: Motion) => invoke<void>("set_motion", { motion }),
  /** Sets the dock scale in percent; the core snaps it to steps of 5 within 75..150. */
  setDockPct: (pct: number) => invoke<void>("set_dock_pct", { pct }),
  /** Sets the gap between dock icons in pixels; the core clamps it to 4..24. */
  setDockGap: (gap: number) => invoke<void>("set_dock_gap", { gap }),
  /** Turns the dock magnification under the pointer on or off. */
  setDockMagnify: (on: boolean) => invoke<void>("set_dock_magnify", { on }),
  /** Shows the dock on the primary screen only or on every screen. */
  setDockScreens: (screens: DockScreens) => invoke<void>("set_dock_screens", { screens }),
  /** Sets which open apps each screen's dock shows: all, or those of its screen. */
  setDockApps: (apps: DockApps) => invoke<void>("set_dock_apps", { apps }),
  /** Sets when the dock steps aside: `maximized` (as before), `touching` or `always`. */
  setDockHide: (mode: DockHide) => invoke<void>("set_dock_hide", { mode }),
  /** Sets the file manager; rejects with {@link Refusal} `"emptyProgram"` when its program is blank. */
  setFileManager: (manager: FileManager) => invoke<void>("set_file_manager", { manager }),
  /** Shows or hides the Files slot in the dock. */
  setFilesInDock: (on: boolean) => invoke<void>("set_files_in_dock", { on }),
  /** Whether the program at `path` exists. */
  fileProgramExists: (path: string) => invoke<boolean>("file_program_exists", { path }),
  /** The path of Total Commander when it is installed, else `null`. */
  detectTotalCommander: () => invoke<string | null>("detect_total_commander"),
  /** The path of Hold when it is installed, else `null`. */
  detectHold: () => invoke<string | null>("detect_hold"),
  /** Sets the margin around windows placed by Berth in pixels; the core clamps it to 0..24. */
  setWindowGap: (gap: number) => invoke<void>("set_window_gap", { gap }),
  /** Sets whether the aircraft widget follows the weather place, the house's position and the radius in km. */
  setAircraft: (followWeather: boolean, position: Coords | null, radiusKm: number) =>
    invoke<void>("set_aircraft", { followWeather, position, radiusKm }),
  /** Sets the adsb.lol key; `null` or blank removes it. */
  setAircraftKey: (key: string | null) => invoke<void>("set_aircraft_key", { key }),
  /** Signs in to Mercedes me; the password is used for this call only. Rejects with a French message to show as is. */
  mercedesSignIn: (email: string, password: string) => invoke<void>("mercedes_sign_in", { email, password }),
  /**
   * Signs out of Mercedes me and forgets the stored login key. The account is forgotten even when the key cannot be
   * deleted; the call then rejects with a French message.
   */
  mercedesSignOut: () => invoke<void>("mercedes_sign_out"),
  /** Chooses the car of the Mercedes me account the widget shows, by its FIN. */
  setMercedesCar: (fin: string) => invoke<void>("set_mercedes_car", { fin }),
  /** Sets the ranked queue the League of Legends tile shows. */
  setLolQueue: (queue: LolQueue) => invoke<void>("set_lol_queue", { queue }),
  /** Chooses whether a fullscreen window hides the bar on its monitor. */
  setFullscreenHidesBar: (on: boolean) => invoke<void>("set_fullscreen_hides_bar", { on }),
  /** Sets the default output's volume in percent; over 100 counts as 100. */
  setVolume: (percent: number) => invoke<void>("set_volume", { percent }),
  /** Makes the output with endpoint id `id` the default one; an unknown id is ignored. */
  setAudioOutput: (id: string) => invoke<void>("set_audio_output", { id }),
  /** Switches the Bluetooth radio on or off. */
  setBluetooth: (on: boolean) => invoke<void>("set_bluetooth", { on }),
  /** Switches apps and the system to the dark theme or back. */
  setDarkMode: (on: boolean) => invoke<void>("set_dark_mode", { on }),
  /**
   * Sets the brightness of the calling bar's screen in percent; ignored while that screen
   * is not read yet or does not answer. The snapshot brings the new level.
   */
  setBrightness: (percent: number) => invoke<void>("set_brightness", { percent }),
  /** Reads the brightness of the calling bar's screen again; the snapshot brings it. */
  readBrightness: () => invoke<void>("read_brightness"),
  /** Opens a Windows Settings page without waiting for it. */
  openSystemPage: (page: SystemPage) => invoke<void>("open_system_page", { page }),
  /** Opens a web page of the About page in the default browser, without waiting for it. */
  openWebLink: (link: WebLink) => invoke<void>("open_web_link", { link }),
  /** Pins the notification icon `key` to the bar, or moves it back to the overflow. */
  trayPin: (key: string, pinned: boolean) => invoke<void>("tray_pin", { key, pinned }),
  /** Sends a click to the notification icon `key`, at the cursor; an unknown key is ignored. */
  trayClick: (key: string, button: TrayButton) => invoke<void>("tray_click", { key, button }),
  /** The tray image with id `id` as a data URL; `null` once no icon uses it. */
  trayImage: (id: string) => invoke<string | null>("tray_image", { id }),
  /** The active application's icon with id `id` as a data URL; `null` once another application is in front. */
  appIcon: (id: string) => invoke<string | null>("app_icon", { id }),
  /** Performs `action` on the window in front. */
  appAction: (action: AppAction) => invoke<void>("app_action", { action }),
  /** Whether the window in front is maximized. */
  appMaximized: () => invoke<boolean>("app_maximized"),
  /** Lists the active application's windows; the ids are valid until the next call. */
  appWindows: () => invoke<AppWindowItem[]>("app_windows"),
  /** Brings forward window `id` of the last list; rejects with {@link ActivateRefusal} for a stale id. */
  appActivate: (id: number) => invoke<void>("app_activate", { id }),
  /** Performs a session action without waiting for it. */
  sessionAction: (action: SessionAction) => invoke<void>("session_action", { action }),
  /** Whether the Recycle Bin is empty; `true` when Windows cannot say. */
  recycleBinIsEmpty: () => invoke<boolean>("recycle_bin_is_empty"),
  /**
   * Clicks the app `key` in the dock of `monitor`: launches it without a window, brings
   * forward the topmost window that dock aims at, or minimizes it when it is in front on
   * that dock's screen; `newInstance` always launches. Rejects with {@link Refusal}
   * `"unknownApp"` when the app is neither pinned nor running.
   */
  dockClick: (key: AppKey, newInstance: boolean, monitor: string | null) => invoke<void>("dock_click", { key, newInstance, monitor }),
  /** The dock icon with id `id` as a data URL; `null` once no app uses it. */
  dockIcon: (id: string) => invoke<string | null>("dock_icon", { id }),
  /** Tells Rust where the dock draws its shell, `rect` in logical px of the dock view, stamped `stamp`: it takes the clicks there. */
  dockShell: (rect: ShellRect, stamp: ReportStamp) => invoke<void>("dock_shell", { rect, stamp }),
  /** Pins the app `key` to the dock, or unpins it; rejects with {@link Refusal} for an unknown app. */
  dockPin: (key: AppKey, pinned: boolean) => invoke<void>("dock_pin", { key, pinned }),
  /** Adds or removes the separator after the pinned app `key`; rejects with {@link Refusal} when it is not pinned. */
  dockSeparator: (key: AppKey, on: boolean) => invoke<void>("dock_separator", { key, on }),
  /** Moves the app `key` to rank `to` among the pinned apps, pinning it if needed. */
  dockMove: (key: AppKey, to: number) => invoke<void>("dock_move", { key, to }),
  /**
   * Lists the windows of the app `key` that the dock of `monitor` aims at: those on its
   * screen, or all of them when it has none there or when that dock shows everything. The
   * ids are valid until the next call.
   */
  dockWindows: (key: AppKey, monitor: string | null) => invoke<AppWindowItem[]>("dock_windows", { key, monitor }),
  /** Tells which app is under the pointer on the dock, or `null` between two icons, stamped `stamp`. */
  dockHover: (hover: DockHover | null, stamp: ReportStamp) => invoke<void>("dock_hover", { hover, stamp }),
  /** Closes the preview panel at once, stamped `stamp`: a hover counted before it no longer counts. */
  dockDismissPreview: (stamp: ReportStamp) => invoke<void>("dock_dismiss_preview", { stamp }),
  /** The open preview panel's content; `null` while it is closed. */
  previewContent: () => invoke<PreviewContent | null>("preview_content"),
  /** Says that `opening` is drawn on a card of size `card`, its pictures at `shots`; Rust then places and shows the panel. */
  previewReady: (opening: number, card: CardSize, shots: PreviewShot[]) => invoke<void>("preview_ready", { opening, card, shots }),
  /** Closes the panel and brings forward window `id`; rejects with {@link ActivateRefusal} for a stale id. */
  previewActivate: (id: number) => invoke<void>("preview_activate", { id }),
  /** Asks window `id`, and no other, to close; rejects with {@link ActivateRefusal} for a stale id. */
  previewCloseWindow: (id: number) => invoke<void>("preview_close_window", { id }),
  /** Tells which window's card is under the pointer, or `null` off every card; Rust shows that window at its real size. */
  previewPeek: (id: number | null) => invoke<void>("preview_peek", { id }),
  /** Brings forward window `id` of the last dock list; rejects with {@link ActivateRefusal} for a stale id. */
  dockActivateWindow: (id: number) => invoke<void>("dock_activate_window", { id }),
  /**
   * Asks the windows of the app `key` on the screen of the dock of `monitor` to close; none
   * when it has none there, or when that screen is gone. A dock that shows everything
   * closes them all.
   */
  dockClose: (key: AppKey, monitor: string | null) => invoke<void>("dock_close", { key, monitor }),
  /** Opens the search panel, or closes it when it is open. */
  openSearch: () => invoke<void>("open_search"),
  /** Answers `text` without files; the results carry `queryId` back. */
  searchQuery: (queryId: number, text: string) => invoke<Results>("search_query", { queryId, text }),
  /** Answers `text` with the indexed files too (from two characters on); the results carry `queryId` back. */
  searchFiles: (queryId: number, text: string) => invoke<Results>("search_files", { queryId, text }),
  /**
   * Opens result `key`, or a file's folder with the file selected when `reveal`, and closes the
   * panel; rejects with {@link SearchRefusal}.
   */
  searchOpen: (key: string, reveal: boolean) => invoke<void>("search_open", { key, reveal }),
  /** Closes the search panel and gives the foreground back to the window that had it. */
  searchClose: () => invoke<void>("search_close"),
  /** Fits the search window to a card `height` logical px high, without its margins. */
  searchResize: (height: number) => invoke<void>("search_resize", { height }),
  /** Whether Windows' acrylic is behind the search window now. */
  searchGlass: () => invoke<boolean>("search_glass"),
  /** Whether Windows' glass is behind the calling popup window (the menu, the dock's preview, the bar's panel) now. */
  popupGlass: () => invoke<boolean>("popup_glass"),
  /** Says the calling window (the settings, « Quoi de neuf ») is drawn: Rust shows it if it was asked for. */
  windowReady: () => invoke<void>("window_ready"),
  /** Says the calling window has painted since `berth://window-shown` with this `turn`: Rust lets the user see it. */
  windowPainted: (turn: number) => invoke<void>("window_painted", { turn }),
  /** Says the popup's exit, asked by `berth://popup-out` with this `token`, is played: Rust hides the window. */
  popupOutDone: (token: number) => invoke<void>("popup_out_done", { token }),
  /** The application icon `id` of a result as a data URL, or `null` when there is none. */
  searchIcon: (id: string) => invoke<string | null>("search_icon", { id }),
  /** Turns the Alt+Space hotkey of the search on or off. */
  setSearchHotkey: (on: boolean) => invoke<void>("set_search_hotkey", { on }),
  /** Tells which status pictogram of the calling bar is under the pointer, or `null` between them or off them, stamped `stamp`. */
  barStatusHover: (hover: StatusHover | null, stamp: ReportStamp) => invoke<void>("bar_status_hover", { hover, stamp }),
  /** Closes the status bubble at once (a press on the status button), stamped `stamp` in one count with the hovers. */
  barStatusDismiss: (stamp: ReportStamp) => invoke<void>("bar_status_dismiss", { stamp }),
  /** The open status bubble's content; `null` while it is closed. */
  statusTipContent: () => invoke<StatusTipContent | null>("status_tip_content"),
  /** Says that `opening` is drawn on a card of size `card`; Rust places the bubble, and shows it the first time. */
  statusTipReady: (opening: number, card: CardSize) => invoke<void>("status_tip_ready", { opening, card }),
};

/** A status pictogram of the top bar that opens a bubble on hover. */
export type StatusItem = "volume" | "network" | "battery";

/**
 * Every {@link StatusItem}, to check a name read from the page or sent by Rust before it is
 * trusted as one.
 */
export const STATUS_ITEMS: readonly StatusItem[] = ["volume", "network", "battery"];

/** The status pictogram under the pointer, with its centre in logical px from the bar view's left. */
export interface StatusHover {
  /** The pictogram. */
  item: StatusItem;
  /** Its centre. */
  center: number;
}

/** What the status bubble draws: the pictogram of an opening. */
export interface StatusTipContent {
  /** The opening this content is for; {@link intents.statusTipReady} sends it back. */
  opening: number;
  /** The pictogram hovered. */
  item: StatusItem;
}
