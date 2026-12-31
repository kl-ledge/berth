import type { WidgetManifest } from "@berth/widgets";
import { manifestIn } from "../../../../lib/manifests";
import type { ExternalBar, ExternalBarLine, ExternalWidget, Snapshot } from "../../../../lib/snapshot";

/**
 * An installed widget as `BarPreview` draws it, with the line its own preview gave instead of the
 * bar's. Waits for the preview frame to give one (lot 4, task 4): only the tests call it.
 * @param widget - An installed widget that declares a line.
 * @param line - What Rust read of it: `null` for nothing to show, `undefined` before the first.
 * @returns Its manifest, and what makes a state that holds this line.
 */
export function readLine(
  widget: ExternalWidget,
  line: ExternalBarLine | null | undefined,
): { manifest: WidgetManifest; snapshot: (state: Snapshot) => Snapshot } {
  const state: ExternalBar["state"] = line === undefined ? { kind: "waiting" } : line === null ? { kind: "hidden" } : { kind: "shown", line };
  const external = [{ ...widget, bar: widget.bar && { ...widget.bar, state } }];
  const manifest = manifestIn({ external }, widget.id);
  if (!manifest) throw new Error(`${widget.id} is not an installed widget`);
  return { manifest, snapshot: (whole) => ({ ...whole, external }) };
}
