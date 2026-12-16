import { useState, type KeyboardEvent, type MouseEvent } from "react";
import { intents, type TrayButton } from "../../../lib/ipc";
import type { TrayView } from "../../../lib/snapshot";
import { send } from "../send";
import type { BarPanelState } from "../useBarPanel";
import { iconInput, TrayImage, trayName, useTrayImages } from "./TrayIcon";
import { LIST_WIDTH } from "./TrayList";
import { useTrayDrag } from "./useTrayDrag";
import "./tray.css";

/** What a {@link Tray} needs. */
export interface TrayProps {
  /** The icons from the snapshot. */
  tray: TrayView;
  /** The bar scale in percent, for the icons' pixels. */
  pct: number;
  /** The bar's panel; the list of hidden icons is one of them. */
  panel: BarPanelState;
}

/**
 * The bar's notification area: the chevron with the number of hidden icons, which opens
 * their compact list in the panel window under the chevron, then the pinned icons. Icons
 * move between the two by dragging (or Alt+↑ and Alt+↓): a pinned icon dropped on the
 * chevron, or below the strip onto the open list, is hidden; dropped anywhere else, it stays. Clicks go to the icons'
 * applications, after an open panel closes, as it would cover the window or menu the
 * application opens. With nothing hidden the list does not open. The list itself is
 * drawn by the panel window (`views/panel`).
 * @param props - See {@link TrayProps}.
 * @returns The chevron and the pinned icons.
 */
export function Tray({ tray, pct, panel }: TrayProps) {
  const listOpen = panel.open?.kind === "tray";
  // The list's left edge, as the chevron stood when it opened it: the panel window puts the
  // card there, kept inside the screen.
  const [listLeft, setListLeft] = useState(0);
  const listFrom = Math.max(0, Math.min(listLeft, window.innerWidth - LIST_WIDTH));
  const drag = useTrayDrag(listOpen ? { below: { zone: "hidden", from: listFrom, to: listFrom + LIST_WIDTH } } : {});
  const images = useTrayImages(tray.pinned);
  const count = tray.hidden.length;

  const forward = (key: string, button: TrayButton) => {
    panel.close();
    send("tray_click", intents.trayClick(key, button));
  };
  const anchorX = (event: { currentTarget: Element }) => {
    const left = event.currentTarget.getBoundingClientRect().left;
    setListLeft(left);
    return left;
  };
  const toggle = (event: MouseEvent) => {
    // A click from the keyboard (Enter, Space) has no pointer position: detail 0.
    if (listOpen || count > 0) panel.toggle({ kind: "tray" }, anchorX(event), event.detail === 0);
  };
  const onChevronKey = (event: KeyboardEvent) => {
    if (event.key !== "ArrowDown" || count === 0) return;
    event.preventDefault();
    panel.show({ kind: "tray" }, anchorX(event), true);
  };

  return (
    <div className="berth-bar-group">
      <button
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
    </div>
  );
}
