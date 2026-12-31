import { isExternalWidget, isTileSize, type ExternalWidget, type TileSize } from "@berth/widgets";
import { ACCENT_TOKENS } from "../../lib/accent";
import type { FrameEvent, FrameLife } from "../widget/frameLife";

/** What the preview takes of the settings page's root: its theme, and the accent's custom properties. */
export interface HostRoot {
  /** The root's `data-theme`. */
  theme: "light" | "dark";
  /** The properties {@link ACCENT_TOKENS} names, those the root sets. */
  accent: Record<string, string>;
}

/** From the settings page to the host document: what to draw, sent again at each change. */
export interface ShowMessage {
  /** Which message it is. */
  type: "show";
  /** The installed widget; the same one for the document's whole life. */
  widget: ExternalWidget;
  /** The size drawn, or `bar`: the view is then asked for its line in the top bar, and draws nothing. */
  size: TileSize | "bar";
  /** The current time. */
  now: Date;
  /** The last data of the widget's program; `null` for none. */
  data: unknown;
  /** Where the view is in its life, which the settings page alone decides. */
  phase: FrameLife["phase"];
  /** The look of the settings page. */
  root: HostRoot;
}

/** What a view's frame says of itself; the other events are the settings page's own. */
const TOLD = ["failed", "answered", "stuck"] as const satisfies readonly FrameEvent[];
const PHASES: readonly unknown[] = ["live", "checking", "failed", "stopping", "ended"] satisfies FrameLife["phase"][];

/** Why a view gave no line: `bar` threw, rejected or did not load; `view.js` has none; it is over 16 KiB. */
export const BAD_LINES = ["threw", "noBar", "tooLarge"] as const;
/** One of {@link BAD_LINES}. */
export type BadLine = (typeof BAD_LINES)[number];

/** What a page and the host document it frames say to each other. A `line` is as the view gave it: Rust alone checks it. */
export type HostMessage =
  ShowMessage | { type: "hello" } | { type: "life"; event: (typeof TOLD)[number] } | { type: "line"; line: unknown } | { type: "bad"; why: BadLine };

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === "object" && value !== null;

function isRoot(value: unknown): value is HostRoot {
  if (!isRecord(value) || !isRecord(value["accent"])) return false;
  const known: readonly string[] = ACCENT_TOKENS;
  return (
    (value["theme"] === "light" || value["theme"] === "dark") &&
    Object.entries(value["accent"]).every(([name, color]) => known.includes(name) && typeof color === "string")
  );
}

/**
 * Reads a message between the two pages.
 * @param data - What came in.
 * @returns The message, or `null` for anything else.
 */
export function parseHostMessage(data: unknown): HostMessage | null {
  if (!isRecord(data)) return null;
  const { type, event, widget, size, now, phase, root, data: live = null } = data;
  if (type === "hello") return { type };
  if (type === "life") {
    const told = TOLD.find((name) => name === event);
    return told ? { type, event: told } : null;
  }
  if (type === "line") return data["line"] === undefined ? null : { type, line: data["line"] };
  if (type === "bad") {
    const why = BAD_LINES.find((name) => name === data["why"]);
    return why ? { type, why } : null;
  }
  if (type !== "show" || !isExternalWidget(widget) || !(size === "bar" || isTileSize(size)) || !(now instanceof Date)) return null;
  return PHASES.includes(phase) && isRoot(root) ? { type, widget, size, now, data: live, phase: phase as FrameLife["phase"], root } : null;
}
