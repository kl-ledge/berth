import { Tile } from "@berth/widgets";
import type { WidgetSize } from "@berth/widgets";
import { intents } from "../../lib/ipc";
import { ExternalMessage } from "./ExternalMessage";

/**
 * The tile shown for a widget kind that is neither Berth's nor installed: says so and lets
 * the person remove it (unless the layout is locked).
 * @param props - `id` and `kind` of the tile, `size` it is stored at, `locked`, the layout lock.
 */
export function UnavailableTile({ id, kind, size = "small", locked }: { id: number; kind: string; size?: WidgetSize; locked: boolean }) {
  const remove = () => {
    void intents.remove(id).catch((error: unknown) => console.error("widget_remove failed", error));
  };
  return (
    <Tile size={size}>
      <ExternalMessage name="Widget indisponible" text={kind} action="Retirer" disabled={locked} onAction={remove} />
    </Tile>
  );
}
