/** Kind of connection. */
export type Link = "wifi" | "wired" | "offline" | "unknown";

/** What the network source publishes (mirror of the Rust `NetworkData`). */
export interface NetworkData {
  link: Link;
  /** Network name, when there is one. */
  name: string | null;
  /** Bytes per second received. */
  down: number;
  /** Bytes per second sent. */
  up: number;
  /** The last download rates, oldest first (60 at most, 1 s apart). */
  downHistory: number[];
  /** The last upload rates, oldest first. */
  upHistory: number[];
}

const LINKS: readonly unknown[] = ["wifi", "wired", "offline", "unknown"];
const isNumber = (v: unknown): v is number => typeof v === "number" && Number.isFinite(v);
const isNumbers = (v: unknown): v is number[] => Array.isArray(v) && v.every(isNumber);

/**
 * Checks the raw entry of the network widget.
 * @param raw - The value of `snapshot.widgets.network`.
 * @returns The data, or `null` when it does not have the published shape.
 */
export function parseNetwork(raw: unknown): NetworkData | null {
  if (typeof raw !== "object" || raw === null) return null;
  const { link, name, down, up, downHistory, upHistory } = raw as Record<string, unknown>;
  if (!LINKS.includes(link) || (name !== null && typeof name !== "string")) return null;
  if (!isNumber(down) || !isNumber(up) || !isNumbers(downHistory) || !isNumbers(upHistory)) return null;
  return { link: link as Link, name, down, up, downHistory, upHistory };
}
