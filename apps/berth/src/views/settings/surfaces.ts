import type { Surface } from "../../lib/snapshot";

/** The surface cards of the Appearance page, in display order. */
export const SURFACES: readonly { surface: Surface; label: string }[] = [
  { surface: "opaque", label: "Opaque" },
  { surface: "translucent", label: "Translucide" },
  { surface: "liquid", label: "Verre liquide" },
];

/**
 * The surfaces that can be chosen; any other would be shown as being tried. The glass
 * ones joined after the measurement of task 15 (ADR 0004).
 */
export const AVAILABLE_SURFACES: readonly Surface[] = ["opaque", "translucent", "liquid"];
