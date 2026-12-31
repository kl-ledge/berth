import { sizeLabel } from "@berth/widgets";
import { useState } from "react";
import { intents } from "../../lib/ipc";
import type { TileSize, TileView } from "../../lib/snapshot";
import { close, send } from "./rows";
import { NO_ROOM } from "./sizes";

/**
 * The tile menu's size segment: one choice per size the core offers, the tile's own
 * checked, a size without a free cell disabled with {@link NO_ROOM}. Its focus stop roves with
 * the focus (the menu's ← → move it); a choice resizes the tile, then closes the menu.
 * @param props - `tile`, the tile to resize.
 * @returns The segment.
 */
export function SizeSegment({ tile }: { tile: TileView }) {
  // A tile may have a size that is not among the choices (a corner dragged to 3×3): the stop starts on the first.
  // So does one whose size the widget stops offering while the menu is open.
  const [focused, setFocused] = useState(tile.size);
  const roving = tile.sizes.includes(focused) ? focused : tile.sizes[0];

  const choose = (size: TileSize) => {
    if (!tile.canGrow.includes(size)) return;
    if (size !== tile.size) send("widget_resize", intents.resize(tile.id, size));
    close();
  };

  return (
    <div className="berth-seg berth-seg-size" role="group" aria-label="Taille">
      {tile.sizes.map((size) => {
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
            onFocus={() => setFocused(size)}
            onClick={() => choose(size)}
          >
            {sizeLabel(size)}
          </button>
        );
      })}
    </div>
  );
}
