import { Tile } from "@berth/widgets";
import type { WidgetSize } from "@berth/widgets";
import { intents } from "../../lib/ipc";

/**
 * The tile shown for a widget kind this build does not know: says so and lets
 * the person remove it (unless the layout is locked).
 * @param props - `id` and `kind` of the tile, `size` it is stored at, `locked`, the layout lock.
 */
export function UnavailableTile({ id, kind, size = "small", locked }: { id: number; kind: string; size?: WidgetSize; locked: boolean }) {
  const remove = () => {
    if (locked) return;
    void intents.remove(id).catch((error: unknown) => console.error("widget_remove failed", error));
  };
  return (
    <Tile size={size}>
      <div style={{ color: "var(--at-ink2)", display: "flex", flexDirection: "column", gap: 6, height: "100%", justifyContent: "center" }}>
        <strong>Widget indisponible</strong>
        <span>{kind}</span>
        <button type="button" className="berth-button" aria-disabled={locked} onClick={remove}>
          Retirer
        </button>
      </div>
    </Tile>
  );
}
