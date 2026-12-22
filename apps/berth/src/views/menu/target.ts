import type { MenuTarget } from "../../lib/ipc";

/**
 * Whether `value`, such as an event's payload, is a well-formed {@link MenuTarget}.
 * @param value - What arrived.
 * @returns Whether it names a tile, a dock app or the dock's background.
 */
export function isMenuTarget(value: unknown): value is MenuTarget {
  if (typeof value !== "object" || value === null) return false;
  const target = value as Record<string, unknown>;
  switch (target.kind) {
    case "tile":
      return typeof target.id === "number";
    case "dockApp":
      return typeof target.key === "string" && (target.monitor === null || typeof target.monitor === "string");
    case "dockBackground":
      return true;
    default:
      return false;
  }
}

/**
 * The first target of the menu window, as Rust writes it in the window's URL:
 * `kind=tile&id=3`, `kind=dockApp&key=…&monitor=…` (no `monitor` without one) or
 * `kind=dockBackground`.
 * @param params - The URL's query.
 * @returns The target, or `null` when the query names none.
 */
export function targetFromParams(params: URLSearchParams): MenuTarget | null {
  const id = params.get("id");
  const key = params.get("key");
  switch (params.get("kind")) {
    case "tile":
      return id !== null && /^\d+$/.test(id) ? { kind: "tile", id: Number(id) } : null;
    case "dockApp":
      return key !== null ? { kind: "dockApp", key, monitor: params.get("monitor") } : null;
    case "dockBackground":
      return { kind: "dockBackground" };
    default:
      return null;
  }
}
