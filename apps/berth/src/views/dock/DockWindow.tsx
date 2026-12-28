import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import {
  useEffect,
  useId,
  useRef,
  useState,
  type CSSProperties,
  type FocusEvent,
  type KeyboardEvent,
  type MouseEvent,
  type PointerEvent,
} from "react";
import { intents } from "../../lib/ipc";
import type { DockItemView } from "../../lib/snapshot";
import { glassRadius, partSurface, shellShape, useRootBare, useRootGlass, useRootSurface } from "../../lib/surface";
import { useGlass } from "../../lib/useGlass";
import { useImages } from "../../lib/useImages";
import { useRootMotion } from "../../lib/motion";
import { useRootTheme } from "../../lib/theme";
import { useRootAccent } from "../../lib/accent";
import { useSnapshot } from "../../lib/useSnapshot";
import { send } from "../bar/send";
import { DockItem, slotKey } from "./DockItem";
import { dockItems } from "./dockItems";
import { magnifiedSize, pointerRank } from "./magnify";
import { rankMove } from "./reorder";
import { nextStamp } from "./stamp";
import { useDockDrag } from "./useDockDrag";
import { useDockHover } from "./useDockHover";
import { useShellRect } from "./useShellRect";
import "./dock.css";

/** Icon size at 100 %, in logical px. */
const ICON = 32;
/** What the shell adds to the icon's height: 13 px under it, 13 above. */
const SHELL_EXTRA = 26;
/** The items before the first snapshot: one array, so effects keyed on `items` do not rerun each render. */
const NO_ITEMS: DockItemView[] = [];
/** Sent by Rust to the dock window each time the plate's acrylic goes on or off. */
export const DOCK_GLASS_EVENT = "dock-glass";
/** Sent by Rust when a dock menu is shown (`true`) or hidden (`false`). */
export const DOCK_MENU_EVENT = "dock-menu";

/** Sent by Rust when the window previews' panel is shown (`true`) or hidden (`false`). */
export const DOCK_PREVIEW_EVENT = "dock-preview";

/** Whether Rust last said `true` with the event `name`, which carries a boolean; `false` until it says. */
function useFlag(name: string): boolean {
  const [open, setOpen] = useState(false);
  useEffect(() => {
    let live = true;
    const unlisten = getCurrentWebviewWindow().listen<boolean>(name, (event) => {
      if (live) setOpen(event.payload === true);
    });
    return () => {
      live = false;
      void unlisten.then((stop) => stop());
    };
  }, [name]);
  return open;
}

/** Where each key moves the focus, from rank `at` among `count` buttons. */
const MOVES: Record<string, (at: number, count: number) => number> = {
  ArrowRight: (at, count) => (at + 1) % count,
  ArrowLeft: (at, count) => (at - 1 + count) % count,
  Home: () => 0,
  End: (_, count) => count - 1,
};

/**
 * The view of the dock window: the pill-shaped shell, centred 10 px above the bottom
 * edge, with the pinned apps, the user's separators, then the automatic separator and the
 * running apps that are not pinned, all of them or those of its screen
 * ({@link dockItems}). Icons are 32 px at 100 % and scale with the dock's
 * percentage; under the pointer they grow (when the magnifier is on) and rise above the
 * shell, which keeps its height. The window stays the size of the magnified dock.
 * The shell reports its rectangle under every surface ({@link useShellRect}): Rust lets
 * clicks through the window while the pointer is off it, and keeps the window clickable
 * until a first rectangle arrives. Hover never moves the window. Only the app under the
 * pointer is sent to Rust, to open its window previews ({@link useDockHover}).
 * The dock is a toolbar with one Tab stop: ← → (Home, End) move the focus, Enter or Space
 * clicks. A right click opens the menu of the app under it, or the dock's own menu on the
 * shell between the icons; a left press closes an open menu, any press closes the
 * previews' panel, and the focus stays where it was, as the dock never takes it. An app
 * dragged sideways, or moved with Alt+← →, changes place ({@link useDockDrag}).
 * Under a glass surface the shell is a card with DWM's 8 px corners and no drop shadow,
 * over a glass plate that Rust fits under the same reported rectangle; it is see-through
 * only while Rust says the plate's acrylic is on, and stands on a full base otherwise. A bare
 * dock is the pill's layout with no shell drawn, always in the dark theme.
 * @returns The dock window's content.
 */
export function DockWindow() {
  const snapshot = useSnapshot();
  const [pointer, setPointer] = useState<number | null>(null);
  const [focused, setFocused] = useState<string | null>(null);
  const describe = useId();
  // A dock window serves one monitor for its whole life (`index.html?view=dock&monitor=<id>`).
  const [monitor] = useState(() => new URLSearchParams(window.location.search).get("monitor"));
  const items = snapshot ? dockItems(snapshot.dock, monitor) : NO_ITEMS;
  const images = useImages(
    items.map((item) => (item.kind === "app" ? item.iconId : null)),
    intents.dockIcon,
    "dock_icon",
  );
  const base = (ICON * (snapshot?.dock.pct ?? 100)) / 100;
  const gap = snapshot?.dock.gap ?? 0;
  const drag = useDockDrag(items, { base, gap });
  const surface = partSurface(snapshot?.settings, "dock");
  const bare = snapshot?.settings.bare.dock;
  useRootBare(bare);
  useRootSurface(surface);
  useRootTheme(bare ? "dark" : snapshot?.settings.theme);
  useRootAccent(snapshot?.appearance.accent);
  useRootGlass(snapshot?.settings.glassPct);
  useRootMotion(snapshot?.settings.motion);
  const glass = useGlass(DOCK_GLASS_EVENT, intents.dockGlass);
  // The pointer is still over the icon while a menu or the panel is open: hover would keep the name pill visible under it.
  const menuOpen = useFlag(DOCK_MENU_EVENT);
  const panelOpen = useFlag(DOCK_PREVIEW_EVENT);
  const tipHidden = menuOpen || panelOpen;
  const hover = useDockHover(drag.dragging !== null);
  const [shell, setShell] = useState<HTMLDivElement | null>(null);
  useShellRect(shell);
  const toolbar = useRef<HTMLDivElement>(null);
  const moved = useRef<string | null>(null);
  useEffect(() => {
    // Chromium blurs the focused button when React moves it right: focus it again in its new place.
    const key = moved.current;
    if (key === null) return;
    moved.current = null;
    const buttons = toolbar.current?.querySelectorAll<HTMLButtonElement>("button[data-slot]") ?? [];
    const button = Array.from(buttons).find((candidate) => candidate.dataset.slot === key);
    if (button && document.activeElement !== button) button.focus();
  }, [items]);
  if (!snapshot) return null;

  const { magnify } = snapshot.dock;
  const states = { running: `${describe}-running`, active: `${describe}-active`, attention: `${describe}-attention` };
  const focusable = items.filter((item) => item.kind === "app" || (item.removable && item.after !== null));
  const stop = focusable.some((item) => slotKey(item) === focused) ? focused : focusable[0] && slotKey(focusable[0]);

  const onPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    const slots = Array.from(event.currentTarget.children, (slot) => slot.getBoundingClientRect());
    setPointer(pointerRank(event.clientX, slots));
  };
  const onPointerLeave = () => {
    // The shell holds the pointer during a drag: the magnifier stays with it.
    if (drag.dragging) return;
    setPointer(null);
  };
  const onLostPointerCapture = (event: PointerEvent<HTMLDivElement>) => {
    drag.handlers.onLostPointerCapture();
    // A drag released outside the shell: no leave event may follow the capture.
    const rect = event.currentTarget.getBoundingClientRect();
    const { clientX: x, clientY: y } = event;
    if (x < rect.left || x >= rect.right || y < rect.top || y >= rect.bottom) {
      setPointer(null);
    }
  };
  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.altKey && (event.key === "ArrowLeft" || event.key === "ArrowRight")) {
      event.preventDefault();
      const key = (event.target as HTMLElement).closest<HTMLElement>("button.dk")?.dataset.slot;
      const to = key ? rankMove(items, key, event.key === "ArrowLeft" ? -1 : 1) : null;
      if (key && to !== null) {
        moved.current = key;
        send("dock_move", intents.dockMove(key, to));
      }
      return;
    }
    const move = MOVES[event.key];
    if (!move) return;
    const buttons = Array.from(event.currentTarget.querySelectorAll<HTMLButtonElement>("button[data-slot]"));
    const at = buttons.findIndex((button) => button === document.activeElement);
    if (at < 0) return;
    event.preventDefault();
    buttons[move(at, buttons.length)]?.focus();
  };
  const onContextMenu = (event: MouseEvent<HTMLDivElement>) => {
    event.preventDefault();
    if (drag.dragging) return;
    const target = event.target as Element;
    const key = target.closest<HTMLElement>("button.dk")?.dataset.slot;
    if (key) send("open_menu", intents.openMenu({ kind: "dockApp", key, monitor }));
    // Around the shell, the window is transparent: the desktop shows there, not the dock.
    else if (target.closest(".berth-dock-shell")) send("open_menu", intents.openMenu({ kind: "dockBackground" }));
  };
  const onMouseDown = (event: MouseEvent<HTMLDivElement>) => {
    if (event.button === 0) send("close_menu", intents.closeMenu());
    send("dock_dismiss_preview", intents.dockDismissPreview(nextStamp()));
  };
  const onFocus = (event: FocusEvent<HTMLDivElement>) => {
    const slot = (event.target as HTMLElement).dataset.slot;
    if (slot) setFocused(slot);
  };

  return (
    <div className="berth-dock" onContextMenu={onContextMenu} onMouseDown={onMouseDown}>
      <div ref={toolbar} role="toolbar" aria-label="Dock" onKeyDown={onKeyDown} onFocus={onFocus}>
        <div
          ref={setShell}
          className="berth-dock-shell"
          data-dragging={drag.offsets !== null}
          data-shape={shellShape(surface)}
          data-glass={glass ? "on" : undefined}
          style={{ gap: `${gap}px`, height: `${base + SHELL_EXTRA}px`, "--glass-radius": glassRadius(100) } as CSSProperties}
          {...drag.handlers}
          onPointerMove={(event) => {
            onPointerMove(event);
            drag.handlers.onPointerMove(event);
            hover.onPointerMove(event);
          }}
          onPointerLeave={() => {
            onPointerLeave();
            hover.onPointerLeave();
          }}
          onLostPointerCapture={onLostPointerCapture}
        >
          {items.map((item, index) => (
            <DockItem
              key={slotKey(item)}
              item={item}
              monitor={monitor}
              size={magnifiedSize(index, drag.offsets ? null : pointer, base, magnify)}
              offset={drag.offsets?.[index] ?? 0}
              dragged={item.kind === "app" && item.key === drag.dragging}
              tipHidden={tipHidden}
              image={item.kind === "app" && item.iconId !== null ? images.get(item.iconId) : null}
              states={states}
              tabIndex={slotKey(item) === stop ? 0 : -1}
            />
          ))}
        </div>
      </div>
      <span id={states.running} hidden>
        ouverte
      </span>
      <span id={states.attention} hidden>
        demande votre attention
      </span>
      <span id={states.active} hidden>
        au premier plan
      </span>
    </div>
  );
}
