import { useRef, type MouseEvent } from "react";
import { intents } from "../../lib/ipc";
import type { DockItemView } from "../../lib/snapshot";
import { send } from "../bar/send";
import { useTipClamp } from "./tip";

/** The ids of the hidden texts that describe an app's state. */
export interface StateIds {
  /** « ouverte »: the app has a window. */
  running: string;
  /** « au premier plan »: the app is in front. */
  active: string;
  /** « demande votre attention »: a window of the app asks for attention. */
  attention: string;
}

/** What a {@link DockItem} needs. */
export interface DockItemProps {
  /** The slot from the snapshot. */
  item: DockItemView;
  /** The monitor of the dock the slot is in, whose windows a click aims at. */
  monitor: string | null;
  /** The icon's size in logical px, magnified or not; unused by separators. */
  size: number;
  /** The icon's data URL; `null` or absent while there is none. */
  image: string | null | undefined;
  /** Where the state descriptions live. */
  states: StateIds;
  /** 0 for the toolbar's one Tab stop, -1 for the others. */
  tabIndex: number;
  /** How far a drag moves the slot sideways, in logical px. */
  offset: number;
  /** Whether this app is the one being dragged. */
  dragged: boolean;
  /** Whether a dock menu or the previews' panel is open: the name pill stays hidden under it. */
  tipHidden: boolean;
}

/** The style that moves a slot aside during a drag; none at rest. */
const shift = (offset: number) => (offset === 0 ? undefined : `translateX(${offset}px)`);

/**
 * The stable identity of a slot, which also names its focus in the toolbar.
 * @param item - The slot.
 * @returns The app's key, or the separator's place.
 */
export function slotKey(item: DockItemView): string {
  if (item.kind === "app") return item.key;
  return item.after === null ? "separator:auto" : `separator:${item.after}`;
}

/** The first letter of `name`, for an app whose icon has not come. */
function initial(name: string): string {
  return Array.from(name.trim())[0]?.toUpperCase() ?? "?";
}

/**
 * One slot of the dock. An app is a button named after it: left click brings it forward
 * (Shift asks a new instance, like the middle button); its icon grows with `size`, its
 * name shows above it on hover (shifted inward at the window's sides), and a mark under it tells it is open (grey dot) or in
 * front (coral line), which `aria-describedby` says in words. A badge in the accent beats
 * on the icon's corner while a window of the app asks for attention, said in words too;
 * it lives inside the button, so it follows the magnified size. A user separator is a
 * button that removes itself; the automatic one is decoration.
 * @param props - See {@link DockItemProps}.
 * @returns The slot's element.
 */
export function DockItem({ item, monitor, size, image, states, tabIndex, offset, dragged, tipHidden }: DockItemProps) {
  if (item.kind === "separator") {
    const style = { transform: shift(offset) };
    if (!item.removable || item.after === null) return <span className="sp" aria-hidden="true" style={style} />;
    const after = item.after;
    return (
      <button
        type="button"
        className="sp"
        tabIndex={tabIndex}
        aria-label="Séparateur : cliquer pour le retirer"
        data-slot={slotKey(item)}
        style={style}
        onClick={() => send("dock_separator", intents.dockSeparator(after, false))}
      />
    );
  }

  return (
    <DockApp
      app={item}
      monitor={monitor}
      size={size}
      image={image}
      states={states}
      tabIndex={tabIndex}
      offset={offset}
      dragged={dragged}
      tipHidden={tipHidden}
    />
  );
}

/** An app of the dock: {@link DockItemProps} with the slot narrowed to an app. */
type DockAppProps = Omit<DockItemProps, "item"> & { app: Extract<DockItemView, { kind: "app" }> };

/** An app's button, with its name pill kept inside the window. */
function DockApp({ app: item, monitor, size, image, states, tabIndex, offset, dragged, tipHidden }: DockAppProps) {
  const button = useRef<HTMLButtonElement>(null);
  const tip = useRef<HTMLSpanElement>(null);
  useTipClamp(button, tip);
  const click = (newInstance: boolean) => send("dock_click", intents.dockClick(item.key, newInstance, monitor));
  const state = item.active ? states.active : item.running ? states.running : undefined;
  const described = [state, item.attention ? states.attention : undefined].filter(Boolean).join(" ") || undefined;
  return (
    <button
      ref={button}
      type="button"
      className="dk"
      tabIndex={tabIndex}
      aria-label={item.name}
      aria-describedby={described}
      data-on={item.active}
      data-slot={slotKey(item)}
      data-dragging={dragged || undefined}
      style={{ width: `${size}px`, height: `${size}px`, transform: shift(offset) }}
      onClick={(event) => click(event.shiftKey)}
      // The middle button would start the webview's autoscroll.
      onMouseDown={(event: MouseEvent) => {
        if (event.button === 1) event.preventDefault();
      }}
      onAuxClick={(event) => {
        if (event.button === 1) click(true);
      }}
    >
      {image ? (
        <img src={image} alt="" draggable={false} />
      ) : (
        <span className="dk-initial" aria-hidden="true" style={{ fontSize: `${Math.round(size * 0.45)}px` }}>
          {initial(item.name)}
        </span>
      )}
      {tipHidden ? null : (
        <span ref={tip} className="tip" aria-hidden="true">
          {item.name}
        </span>
      )}
      {item.running || item.active ? <span className="dot" aria-hidden="true" /> : null}
      {item.attention ? <span className="badge" aria-hidden="true" /> : null}
    </button>
  );
}
