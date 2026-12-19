import { isNullableString, isRecord } from "../guardBasics";

/** What a Ledge agent session is doing. */
export type LedgeStatus = "waiting" | "working" | "idle";

/** One agent session known to Ledge. */
export interface LedgeSession {
  id: string;
  name: string;
  /** The agent tool running the session (e.g. `claude`). */
  tool: string;
  project: string;
  status: LedgeStatus;
  /** What the session asks, when it is waiting. */
  question: string | null;
  /** Since when the session is in this status (RFC 3339). */
  since: string;
}

/** What the Ledge source publishes (mirror of the Rust payload). */
export interface LedgeData {
  /** `absent`: Ledge is not installed; `offline`: installed but not reachable. */
  state: "ok" | "offline" | "absent";
  sessions: LedgeSession[];
}

const STATES: readonly unknown[] = ["ok", "offline", "absent"];
const STATUSES: readonly unknown[] = ["waiting", "working", "idle"];
const isString = (v: unknown): v is string => typeof v === "string";

function isSession(v: unknown): v is LedgeSession {
  if (!isRecord(v)) return false;
  return (
    isString(v.id) &&
    isString(v.name) &&
    isString(v.tool) &&
    isString(v.project) &&
    STATUSES.includes(v.status) &&
    isNullableString(v.question) &&
    isString(v.since)
  );
}

/**
 * Checks the raw entry of the ledge widget.
 * @param raw - The value of `snapshot.widgets.ledge`.
 * @returns The data, or `null` when it does not have the published shape. A
 * session with an unknown status is dropped; any other malformed session
 * refuses the whole value.
 */
export function parseLedge(raw: unknown): LedgeData | null {
  if (!isRecord(raw) || !STATES.includes(raw.state) || !Array.isArray(raw.sessions)) return null;
  const sessions: LedgeSession[] = [];
  for (const entry of raw.sessions) {
    if (isRecord(entry) && isString(entry.status) && !STATUSES.includes(entry.status)) continue;
    if (!isSession(entry)) return null;
    sessions.push(entry);
  }
  return { state: raw.state as LedgeData["state"], sessions };
}

/**
 * The sessions waiting for the user.
 * @param data - The parsed Ledge data.
 * @returns The sessions whose status is `waiting`, in their original order.
 */
export function waiting(data: LedgeData): LedgeSession[] {
  return data.sessions.filter((s) => s.status === "waiting");
}

/**
 * The calm count: the sessions at work, or, when none works, the resting ones.
 * @param data - The parsed Ledge data, with nobody waiting.
 * @returns The number and its words (« au travail » or « au repos »).
 */
export function calmCount(data: LedgeData): { count: number; words: string } {
  const working = data.sessions.filter((s) => s.status === "working").length;
  return working > 0 ? { count: working, words: "au travail" } : { count: data.sessions.length, words: "au repos" };
}

/**
 * A short French age of a status.
 * @param since - RFC 3339 instant the status began.
 * @param now - The current time.
 * @returns « à l'instant » under a minute, then « N min », « N h », « N j ».
 */
export function sinceLabel(since: string, now: Date): string {
  const minutes = Math.max(0, Math.floor((now.getTime() - new Date(since).getTime()) / 60_000));
  if (Number.isNaN(minutes) || minutes < 1) return "à l'instant";
  if (minutes < 60) return `${minutes} min`;
  if (minutes < 1440) return `${Math.floor(minutes / 60)} h`;
  return `${Math.floor(minutes / 1440)} j`;
}
