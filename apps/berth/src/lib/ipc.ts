import { invoke } from "@tauri-apps/api/core";
import type { MediaCommand, Place, Snapshot, Surface, WidgetKind, WidgetSize } from "./snapshot";

/** Why the core refused an intent; nothing changed. */
export type Refusal = "noRoom" | "locked" | "unknownInstance";

/** Why a place search failed: the request or its answer did not go through. */
export type SearchError = "offline";

/** A page of the settings window. */
export type SettingsPage = "appearance" | "widgets" | "general" | "about";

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
};
