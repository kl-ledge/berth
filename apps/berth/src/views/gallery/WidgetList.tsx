import type { WidgetManifest } from "@berth/widgets";
import { useEffect } from "react";

/**
 * The DOM id of a widget's row, which the field names as its active option.
 * @param listId - The list's id.
 * @param kind - The widget's kind.
 * @returns The row's id.
 */
export function rowId(listId: string, kind: string): string {
  return `${listId}-${kind}`;
}

/**
 * The gallery's list of widgets: icon, name, and « posé » on those a screen already shows. The
 * search field drives it and keeps the focus; the chosen row is kept in sight.
 * @param props - The list's `id`, its `manifests`, the kind `chosen` (`null` for none), the kinds `placed`, and `onChoose`.
 * @returns The list, or a line saying that no widget has this name.
 */
export function WidgetList({
  id,
  manifests,
  chosen,
  placed,
  onChoose,
}: {
  id: string;
  manifests: readonly WidgetManifest[];
  chosen: string | null;
  placed: ReadonlySet<string>;
  onChoose: (kind: string) => void;
}) {
  useEffect(() => {
    if (chosen !== null) document.getElementById(rowId(id, chosen))?.scrollIntoView?.({ block: "nearest" });
  }, [id, chosen]);

  return (
    <div className="berth-gallery-scroll">
      <div id={id} role="listbox" aria-label="Widgets">
        {manifests.map((manifest) => (
          <div
            key={manifest.kind}
            id={rowId(id, manifest.kind)}
            role="option"
            aria-selected={manifest.kind === chosen}
            className="berth-gallery-row"
            // The field keeps the focus, so that the arrows and Enter still work after a click.
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => onChoose(manifest.kind)}
          >
            <svg aria-hidden="true" viewBox="0 0 24 24">
              <path d={manifest.glyph} />
            </svg>
            <span className="berth-gallery-row-name">{manifest.name}</span>
            {placed.has(manifest.kind) && <span className="berth-gallery-placed">posé</span>}
          </div>
        ))}
      </div>
      <p className="berth-gallery-none" role="status">
        {manifests.length === 0 ? "Aucun widget de ce nom." : ""}
      </p>
    </div>
  );
}
