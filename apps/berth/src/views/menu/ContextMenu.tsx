import { manifestFor, renderSize } from "@berth/widgets";
import { useLayoutEffect, useRef, useState, type KeyboardEvent } from "react";
import { intents } from "../../lib/ipc";
import type { TileView, WidgetSize } from "../../lib/snapshot";
import "./menu.css";
import { close, next, send } from "./rows";

/** The segment's choices, in display order. */
const SIZES: readonly { size: WidgetSize; label: string }[] = [
  { size: "small", label: "Petite" },
  { size: "wide", label: "Large" },
  { size: "large", label: "Grande" },
];

const NO_ROOM = "Pas de place sur cet écran";

/** The focus stops of the menu, top to bottom: the segment's roving size, then each enabled item. */
function stops(menu: HTMLElement): HTMLElement[] {
  return Array.from(menu.querySelectorAll<HTMLElement>('[role="menuitemradio"][tabindex="0"], [role="menuitem"]:not([aria-disabled="true"])'));
}

/**
 * The right-click menu of a tile: size, add, remove, lock, settings, quit.
 * Every choice sends its command, then closes the menu. Focuses its first
 * row when it mounts; remount it (with a new `key`) for each opening.
 * @param props - `tile` the menu acts on; `locked`, the layout lock.
 */
export function ContextMenu({ tile, locked }: { tile: TileView; locked: boolean }) {
  const menu = useRef<HTMLDivElement>(null);
  const offered = manifestFor(tile.kind)?.sizes ?? [tile.size];
  // A tile stored at an undeclared size has no button of its own: the roving stop starts on the size it is drawn at.
  const [roving, setRoving] = useState<WidgetSize>(offered.includes(tile.size) ? tile.size : renderSize(offered, tile.size));

  useLayoutEffect(() => {
    if (menu.current) stops(menu.current)[0]?.focus();
  }, []);

  const hasRoom = (size: WidgetSize) => tile.canGrow.includes(size);

  const choose = (size: WidgetSize) => {
    if (!hasRoom(size)) return;
    if (size !== tile.size) send("widget_resize", intents.resize(tile.id, size));
    close();
  };

  const act = (name: string, call: () => Promise<unknown>) => () => {
    send(name, call());
    close();
  };

  const remove = () => {
    if (locked) return;
    act("widget_remove", () => intents.remove(tile.id))();
  };

  const onKeyDown = (event: KeyboardEvent) => {
    const root = menu.current;
    const active = document.activeElement;
    if (!root) return;
    switch (event.key) {
      case "ArrowDown":
      case "ArrowUp":
        next(stops(root), active, event.key === "ArrowDown" ? 1 : -1)?.focus();
        break;
      case "ArrowLeft":
      case "ArrowRight": {
        if (active?.getAttribute("role") !== "menuitemradio") return;
        const radios = Array.from(root.querySelectorAll<HTMLElement>('[role="menuitemradio"]:not([aria-disabled="true"])'));
        const target = next(radios, active, event.key === "ArrowRight" ? 1 : -1);
        const size = target?.dataset.size as WidgetSize | undefined;
        if (!target || !size) return;
        setRoving(size);
        target.focus();
        break;
      }
      case "Enter":
      case " ":
        // Handled here so that the native activation of a focused button does not fire twice.
        if (active instanceof HTMLElement && root.contains(active)) active.click();
        break;
      case "Escape":
        close();
        break;
      default:
        return;
    }
    event.preventDefault();
  };

  return (
    <div ref={menu} className="berth-menu berth-tile-menu" role="menu" aria-label="Menu du widget" onKeyDown={onKeyDown}>
      <div className="berth-mi" role="none">
        <span aria-hidden="true">Taille</span>
        <div className="berth-seg" role="group" aria-label="Taille">
          {SIZES.filter(({ size }) => offered.includes(size)).map(({ size, label }) => {
            const room = hasRoom(size);
            return (
              <button
                key={size}
                type="button"
                role="menuitemradio"
                data-size={size}
                aria-checked={size === tile.size}
                aria-disabled={!room}
                title={room ? undefined : NO_ROOM}
                tabIndex={size === roving ? 0 : -1}
                onClick={() => choose(size)}
              >
                {label}
              </button>
            );
          })}
        </div>
      </div>
      <button type="button" className="berth-mi" role="menuitem" tabIndex={-1} onClick={act("open_settings", () => intents.openSettings("widgets"))}>
        Ajouter un widget…
      </button>
      <button type="button" className="berth-mi" role="menuitem" tabIndex={-1} aria-disabled={locked} onClick={remove}>
        Retirer ce widget
      </button>
      <div className="berth-rule" role="separator" />
      <button type="button" className="berth-mi" role="menuitem" tabIndex={-1} onClick={act("set_locked", () => intents.setLocked(!locked))}>
        {locked ? "Déverrouiller la disposition" : "Verrouiller la disposition"}
      </button>
      <button type="button" className="berth-mi" role="menuitem" tabIndex={-1} onClick={act("open_settings", () => intents.openSettings())}>
        Réglages…
      </button>
      <div className="berth-rule" role="separator" />
      <button type="button" className="berth-mi" role="menuitem" tabIndex={-1} onClick={act("quit", () => intents.quit())}>
        Quitter Berth
      </button>
    </div>
  );
}
