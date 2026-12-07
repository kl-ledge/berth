import { intents } from "../../lib/ipc";

/**
 * Sends a menu command without waiting; a refusal is logged, the menu closes anyway.
 * @param name - The command, for the log.
 * @param call - Its pending result.
 */
export function send(name: string, call: Promise<unknown>): void {
  call.catch((error: unknown) => console.error(`${name} refused`, error));
}

/** Hides the menu window. */
export function close(): void {
  send("close_menu", intents.closeMenu());
}

/**
 * The element `step` places after `from` in `list`, wrapping around.
 * @param list - The focus stops, top to bottom.
 * @param from - The focused element.
 * @param step - 1 for the next one, -1 for the previous one.
 * @returns The element to focus; the first one when `from` is not in `list`.
 */
export function next(list: HTMLElement[], from: Element | null, step: number): HTMLElement | undefined {
  const at = list.findIndex((element) => element === from);
  if (at < 0) return list[0];
  return list[(at + step + list.length) % list.length];
}
