import type { PanelTarget } from "../../lib/snapshot";

/** What the panel window is told to draw, by its address first, then by `berth://panel`; Rust's `PanelOpening`. */
export interface PanelOpening {
  /** What to draw. */
  target: PanelTarget;
  /** The monitor of the bar it hangs from. */
  monitor: string;
  /** The card's left edge, in logical px from the bar's left edge. */
  anchorX: number;
  /** Number of this opening, sent back with `show_panel`; two openings of one target differ by it. */
  count: number;
  /** Whether the first item takes the focus (a keyboard opening); otherwise the panel does. */
  focusFirst: boolean;
}

/** Every panel kind Rust knows. */
const KINDS = new Set(["berthMenu", "appMenu", "windowMenu", "help", "tray", "control", "clock", "barWidget", "barEdit"]);

/**
 * Whether `value` is a panel target: a known kind, an index for an application menu and a
 * widget kind for a bar widget's menu.
 * @param value - What arrived.
 * @returns `true` for a target Rust could have sent.
 */
function isPanelTarget(value: unknown): value is PanelTarget {
  if (typeof value !== "object" || value === null) return false;
  const { kind, index, widget } = value as { kind?: unknown; index?: unknown; widget?: unknown };
  if (typeof kind !== "string" || !KINDS.has(kind)) return false;
  if (kind === "barWidget") return typeof widget === "string";
  return kind !== "appMenu" || (typeof index === "number" && Number.isInteger(index) && index >= 0);
}

/**
 * Whether `value` is a {@link PanelOpening}.
 * @param value - The event's payload, or the address's parsed JSON.
 * @returns `true` for an opening Rust could have sent.
 */
export function isPanelOpening(value: unknown): value is PanelOpening {
  if (typeof value !== "object" || value === null) return false;
  const opening = value as Partial<Record<keyof PanelOpening, unknown>>;
  return (
    isPanelTarget(opening.target) &&
    typeof opening.monitor === "string" &&
    typeof opening.anchorX === "number" &&
    typeof opening.count === "number" &&
    typeof opening.focusFirst === "boolean"
  );
}

/**
 * The first opening, from the window's address (`opening=`, its JSON): Rust puts it there
 * because the view would miss it as an event while it loads.
 * @param params - The window's query parameters.
 * @returns The opening, or `null` when it is missing or malformed.
 */
export function openingFromParams(params: URLSearchParams): PanelOpening | null {
  const json = params.get("opening");
  if (json === null) return null;
  try {
    const value: unknown = JSON.parse(json);
    return isPanelOpening(value) ? value : null;
  } catch {
    return null;
  }
}
