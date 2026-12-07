import { invoke } from "@tauri-apps/api/core";
import type { MediaCommand, Place, Snapshot, Surface, WidgetKind, WidgetSize } from "./snapshot";

/** Why the core refused an intent; nothing changed. */
export type Refusal = "noRoom" | "locked" | "unknownInstance";

/** Why a place search failed: the request or its answer did not go through. */
export type SearchError = "offline";

/** A page of the settings window. */
export type SettingsPage = "appearance" | "topbar" | "widgets" | "windows" | "general" | "about";

/** A pictogram of the bar's status group, named after the Settings page it opens. */
export type StatusTarget = "sound" | "network" | "battery";

/** A click on a notification icon. */
export type TrayButton = "left" | "right" | "double";

/** An action of the active application's menu, on the window in front. */
export type AppAction =
  | "minimize"
  | "toggleMaximize"
  | "fullscreen"
  | "snapLeft"
  | "snapRight"
  | "close"
  | "quitApp"
  | "help";

/** An action of the session menu; restart and shut down ask first. */
export type SessionAction = "openRecycleBin" | "emptyRecycleBin" | "lock" | "sleep" | "restart" | "shutDown";

/** A window of the active application, as its menu lists it. */
export interface AppWindowItem {
  /** Id to pass to {@link intents.appActivate}, valid until the next list. */
  id: number;
  /** The window's title. */
  title: string;
  /** Whether it is the window in front. */
  current: boolean;
}

/** Why `appActivate` did nothing: the id is from an older list, or another application is in front. */
export type ActivateRefusal = "staleWindow";

/**
 * The only way a view talks to Rust: one function per registered command,
 * with the command's own argument names.
 */
export const intents = {
  /** Returns the current snapshot, for a first paint. */
  getSnapshot: () => invoke<unknown>("get_snapshot") as Promise<Snapshot>,
  /** Starts dragging tile `id` with the cursor. */
  grab: (id: number) => invoke<void>("widget_grab", { id }),
  /** Adds a tile at the first free cell; resolves to its id. */
  add: (kind: WidgetKind, size: WidgetSize) => invoke<number>("widget_add", { kind, size }),
  /** Removes tile `id`. */
  remove: (id: number) => invoke<void>("widget_remove", { id }),
  /** Changes the size of tile `id`. */
  resize: (id: number, size: WidgetSize) => invoke<void>("widget_resize", { id, size }),
  /** Locks or unlocks the layout. */
  setLocked: (locked: boolean) => invoke<void>("set_locked", { locked }),
  /** Sets the tile surface style. */
  setSurface: (surface: Surface) => invoke<void>("set_surface", { surface }),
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
  /**
   * Shows and focuses the settings window. With `page`, on that page; without, a new
   * window opens on Appearance and an open one keeps its page.
   */
  openSettings: (page?: SettingsPage) => invoke<void>("open_settings", { page }),
  /** Hides the settings window, which keeps its page. */
  closeSettings: () => invoke<void>("close_settings"),
  /** Quits Berth. */
  quit: () => invoke<void>("quit"),
  /** Opens the tile menu of tile `id` at the cursor; rejects with {@link Refusal} for an unknown tile. */
  openMenu: (id: number) => invoke<void>("open_menu", { id }),
  /**
   * Shows and focuses the menu window once the menu view has drawn tile `id`; Rust answers
   * an outdated id by sending the latest opening again.
   */
  showMenu: (id: number) => invoke<void>("show_menu", { id }),
  /** Hides the menu window. */
  closeMenu: () => invoke<void>("close_menu"),
  /**
   * Opens or closes the panel area of the calling bar window: open, it grows over the
   * screen and takes the keyboard; closed, it gives the foreground back.
   */
  barPanel: (open: boolean) => invoke<void>("bar_panel", { open }),
  /** Whether Windows' acrylic is behind the calling bar window now. */
  barGlass: () => invoke<boolean>("bar_glass"),
  /** Sets the top bar scale in percent; the core snaps it to steps of 5 within 75..150. */
  setBarPct: (pct: number) => invoke<void>("set_bar_pct", { pct }),
  /** Chooses whether a fullscreen window hides the bar on its monitor. */
  setFullscreenHidesBar: (on: boolean) => invoke<void>("set_fullscreen_hides_bar", { on }),
  /** Opens the Windows Settings page of a status pictogram (Sound, Network status, Battery saver). */
  openStatusSettings: (target: StatusTarget) => invoke<void>("open_status_settings", { target }),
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
};
