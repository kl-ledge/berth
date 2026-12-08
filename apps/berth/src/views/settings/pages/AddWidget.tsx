import { registry, type WidgetManifest } from "@berth/widgets";
import { useId, useState } from "react";
import { intents, type Refusal } from "../../../lib/ipc";
import type { WidgetSize } from "../../../lib/snapshot";

/** The size buttons, in display order. */
const SIZES: readonly { size: WidgetSize; label: string }[] = [
  { size: "small", label: "Petite" },
  { size: "wide", label: "Large" },
  { size: "large", label: "Grande" },
];

const NO_ROOM = "Pas de place sur l'écran principal";

/** One registry entry: name, description and a button per size it supports. */
function AddRow({ manifest }: { manifest: WidgetManifest }) {
  const nameId = useId();
  const [noRoom, setNoRoom] = useState(false);
  const add = (size: WidgetSize) => {
    intents.add(manifest.kind, size).then(
      () => setNoRoom(false),
      (refusal: Refusal) => {
        if (refusal === "noRoom") setNoRoom(true);
        else console.error("widget_add refused", refusal);
      },
    );
  };
  return (
    <div className="berth-row berth-add-row" role="group" aria-labelledby={nameId}>
      <span>
        <span id={nameId} className="berth-row-label">
          {manifest.name}
        </span>
        <span className="berth-row-desc">{manifest.description}</span>
        <span className="berth-row-desc berth-no-room" role="status">
          {noRoom && NO_ROOM}
        </span>
      </span>
      <span className="berth-add-sizes">
        {SIZES.filter(({ size }) => manifest.sizes.includes(size)).map(({ size, label }) => (
          <button key={size} type="button" className="berth-small" onClick={() => add(size)}>
            {label}
          </button>
        ))}
      </span>
    </div>
  );
}

/**
 * « Ajouter un widget »: one row per registry entry; each size button places a
 * new tile at the first free cell of the primary monitor.
 */
export function AddWidget() {
  const titleId = useId();
  return (
    <section aria-labelledby={titleId}>
      <h2 id={titleId} className="berth-section">
        Ajouter un widget
      </h2>
      <div className="berth-group">
        {registry.map((manifest) => (
          <AddRow key={manifest.kind} manifest={manifest} />
        ))}
      </div>
    </section>
  );
}
