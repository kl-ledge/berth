import { createContext } from "react";

/** A transport command for the system media session, as `media_command` takes it. */
export type MediaCommand = "playPause" | "next" | "previous";

/**
 * What a widget may ask of the app besides rendering. Widgets never talk to
 * Tauri themselves: the window that hosts them provides these.
 */
export interface WidgetActions {
  /** Shows the settings window on its Widgets page (weather place, gallery). */
  openWidgetSettings(): void;
  /** Sends a transport command to the player the music widget shows. */
  mediaCommand(action: MediaCommand): void;
  /**
   * Fetches the cover whose id the snapshot carries.
   * @returns Its data URL, or `null` when the id is no longer the current cover.
   */
  mediaArt(id: string): Promise<string | null>;
  /**
   * Sends an action to the Rust source of this widget, bound to the tile that calls it.
   * @param name - The action's name, as the source knows it.
   * @param payload - Plain JSON data for the action.
   * @returns Resolves with the JSON value the source answered (`null` when it has none); rejects with its message.
   */
  send(name: string, payload?: unknown): Promise<unknown>;
}

/**
 * Provides {@link WidgetActions} to the widgets below it; without a provider
 * the actions do nothing, which is what tests and renders want.
 * @example
 * ```tsx
 * <WidgetActionsContext.Provider value={{ openWidgetSettings: () => void intents.openSettings("widgets") }}>
 *   <manifest.Component {...props} />
 * </WidgetActionsContext.Provider>
 * ```
 */
export const WidgetActionsContext = createContext<WidgetActions>({
  openWidgetSettings: () => undefined,
  mediaCommand: () => undefined,
  mediaArt: () => Promise.resolve(null),
  send: () => Promise.resolve(null),
});
