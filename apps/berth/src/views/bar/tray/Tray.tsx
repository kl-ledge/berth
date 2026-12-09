import { useEffect, useRef, type KeyboardEvent, type MouseEvent } from "react";
import { createPortal } from "react-dom";
import { intents, type TrayButton } from "../../../lib/ipc";
import type { TrayView } from "../../../lib/snapshot";
import { send } from "../send";
import type { OpenMenuState } from "../useOpenMenu";
import { iconInput, TrayImage, trayName, useTrayImages } from "./TrayIcon";
import { LIST_WIDTH, TrayList } from "./TrayList";
import { useTrayDrag } from "./useTrayDrag";
import "./tray.css";

/** Distance from the chevron's top edge to the list's, at 100 %, from the mockup. */
const LIST_OFFSET = 30;
/** The least room kept between the list and the window's right edge. */
const EDGE = 8;

/** What a {@link Tray} needs. */
export interface TrayProps {
  /** The icons from the snapshot. */
  tray: TrayView;
  /** The bar scale in percent, which places the list under the chevron. */
  pct: number;
  /** The bar's open menu; the list is one of them. */
  menus: OpenMenuState;
}

/**
 * The notification area: the chevron with the number of hidden icons, which opens their
 * compact list, then the pinned icons. Icons move between the two by dragging (or Alt+↑
 * and Alt+↓); clicks go to the icons' applications. The list opens like a menu of the
 * bar, so the panel area is asked for and given back the same way; with nothing hidden
 * it does not open. A right click on an icon while the list is open keeps the list (the
 * application's menu opens over it); any other click closes the open menu first.
 * @param props - See {@link TrayProps}.
 * @returns The chevron, the pinned icons and, when open, the list.
 */
export function Tray({ tray, pct, menus }: TrayProps) {
  const { open, show, close, hold } = menus;
  const drag = useTrayDrag();
  const images = useTrayImages([...tray.pinned, ...tray.hidden]);
  const chevron = useRef<HTMLButtonElement>(null);
  const count = tray.hidden.length;
  const listOpen = open?.menu === "tray" && count > 0;

  // The last hidden icon was pinned: an empty list has nothing to show.
  const emptied = open?.menu === "tray" && count === 0;
  useEffect(() => {
    if (emptied) close();
  }, [emptied, close]);

  const forward = (key: string, button: TrayButton) => {
    // A right click from the list opens the application's menu over the list, which stays
    // for the next choice. Any other click closes any open menu, which would cover the
    // window or menu the application opens.
    if (button === "right" && listOpen) hold();
    else if (open) close();
    send("tray_click", intents.trayClick(key, button));
  };
  const toggle = (event: MouseEvent) => {
    if (listOpen) close();
    // A click from the keyboard (Enter, Space) has no pointer position: detail 0.
    else if (count > 0) show("tray", event.detail === 0);
  };
  const onChevronKey = (event: KeyboardEvent) => {
    if (event.key !== "ArrowDown" || count === 0) return;
    event.preventDefault();
    show("tray", true);
  };

  const list = (() => {
    if (!listOpen) return null;
    const rect = chevron.current?.getBoundingClientRect();
    return (
      <TrayList
        icons={tray.hidden}
        images={images}
        left={Math.max(0, Math.min(rect?.left ?? 0, window.innerWidth - LIST_WIDTH - EDGE))}
        top={(rect?.top ?? 0) + Math.round((LIST_OFFSET * pct) / 100)}
        focusFirst={open.focusFirst}
        drag={drag}
        onClose={close}
        forward={forward}
      />
    );
  })();

  return (
    <div className="berth-bar-group">
      <button
        ref={chevron}
        type="button"
        className="bb berth-tray-chevron"
        aria-label={`Icônes masquées (${count})`}
        aria-haspopup="menu"
        aria-expanded={listOpen}
        aria-disabled={count === 0 || undefined}
        data-tray-zone="hidden"
        data-drop={drag.dragging?.from === "bar"}
        onClick={toggle}
        onKeyDown={onChevronKey}
      >
        <svg
          aria-hidden="true"
          width="14"
          height="14"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
          strokeLinejoin="round"
        >
          <path d="M6 15l6-6 6 6" />
        </svg>
        <span className="berth-tray-count">{count}</span>
      </button>
      {/* `data-keeps-popup` while the list is open: pressing a pinned icon must not close it, as it may take the drop. */}
      <div
        className="berth-tray-pinned"
        data-tray-zone="bar"
        data-keeps-popup={listOpen ? "" : undefined}
        data-drop={drag.dragging?.from === "hidden"}
      >
        {tray.pinned.map((icon) => {
          const name = trayName(icon);
          return (
            <button
              key={icon.key}
              type="button"
              className="bb berth-tray-icon"
              title={name}
              aria-label={name}
              {...iconInput(icon, "bar", drag, forward)}
            >
              <TrayImage url={icon.imageId === null ? null : images.get(icon.imageId)} zoom={pct / 100} />
            </button>
          );
        })}
      </div>
      {list ? createPortal(list, document.body) : null}
    </div>
  );
}
