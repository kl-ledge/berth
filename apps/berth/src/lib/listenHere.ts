import { listen, type EventCallback, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";

/**
 * Listens to an event Rust sends to this window alone (`emit_to(label, …)`).
 * `listen` on its own hears every target: a tile would play the exit Rust sent to another
 * tile, a menu the opening Rust sent to the gallery.
 * @param name - The event's name.
 * @param handler - Called with each event sent to this window.
 * @returns The listener's stop.
 */
export function listenHere<T>(name: string, handler: EventCallback<T>): Promise<UnlistenFn> {
  return listen<T>(name, handler, { target: getCurrentWebview().label });
}
