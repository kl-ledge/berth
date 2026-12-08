import { intents } from "../../lib/ipc";
import { useGlass } from "../../lib/useGlass";

/** Sent by Rust to a bar window each time its acrylic goes on or off; the payload is a boolean. */
export const BAR_GLASS_EVENT = "bar-glass";

/**
 * Whether Windows' acrylic is behind this bar window now, as Rust reports it. The strip
 * is see-through only while it is: before an open panel's window folds and the acrylic
 * is back, a see-through strip would show the raw desktop.
 * @returns `true` while the acrylic is on; `false` until Rust says so.
 */
export function useBarGlass(): boolean {
  return useGlass(BAR_GLASS_EVENT, intents.barGlass);
}
