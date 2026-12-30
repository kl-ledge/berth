import { renderSize, SIZE_LABELS } from "@berth/widgets";
import { useState } from "react";
import { intents } from "../../lib/ipc";
import type { Snapshot, TileView, WidgetSize } from "../../lib/snapshot";
import { close, send } from "./rows";
import { NO_ROOM, offeredSizes } from "./sizes";

/**
 * The tile menu's size segment: one choice per size the widget declares, the tile's own
 * checked, a size without a free cell disabled with {@link NO_ROOM}. Its focus stop roves with
 * the focus (the menu's ← → move it); a choice resizes the tile, then closes the menu.
 * @param props - `tile`, the tile to resize; `snapshot`, the state its widget is found in.
 * @returns The segment.
 */
export function SizeSegment({ tile, snapshot }: { tile: TileView; snapshot: Snapshot }) {
  const offered = offeredSizes(snapshot, tile);
  // A tile stored at an undeclared size has no choice of its own: the stop starts on the size it is drawn at.
  const [roving, setRoving] = useState<WidgetSize>(offered.includes(tile.size) ? tile.size : renderSize(offered, tile.size));

  const choose = (size: WidgetSize) => {
    if (!tile.canGrow.includes(size)) return;
    if (size !== tile.size) send("widget_resize", intents.resize(tile.id, size));
    close();
  };

  return (
    <div className="berth-seg berth-seg-size" role="group" aria-label="Taille">
      {offered.map((size) => {
        const room = tile.canGrow.includes(size);
        return (
          <button
            key={size}
            type="button"
            role="menuitemradio"
            aria-checked={size === tile.size}
            aria-disabled={!room}
            title={room ? undefined : NO_ROOM}
            tabIndex={size === roving ? 0 : -1}
            onFocus={() => setRoving(size)}
            onClick={() => choose(size)}
          >
            {SIZE_LABELS[size]}
          </button>
        );
      })}
    </div>
  );
}
