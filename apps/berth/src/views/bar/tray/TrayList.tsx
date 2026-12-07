import type { TrayButton } from "../../../lib/ipc";
import type { TrayIcon } from "../../../lib/snapshot";
import { Popup } from "../menus/Popup";
import { iconInput, TrayImage, trayName } from "./TrayIcon";
import type { TrayDragState } from "./useTrayDrag";

/** The list's width in CSS pixels, from the mockup. */
export const LIST_WIDTH = 220;

/** What a {@link TrayList} needs. */
export interface TrayListProps {
  /** The hidden icons, in arrival order. */
  icons: TrayIcon[];
  /** The tray images by id. */
  images: ReadonlyMap<string, string | null>;
  /** Left edge in the window, in CSS pixels. */
  left: number;
  /** Top edge in the window, in CSS pixels. */
  top: number;
  /** Whether the first row takes the focus (keyboard opening). */
  focusFirst: boolean;
  /** The tray's drag state. */
  drag: TrayDragState;
  /** Closes the list. */
  onClose: () => void;
  /** Closes the list, then sends the click to the icon's application. */
  forward: (key: string, button: TrayButton) => void;
}

/** The six-dot grip at the end of a row, which says the row can be dragged. */
function Grip() {
  return (
    <svg className="berth-tray-grip" aria-hidden="true" width="12" height="12" viewBox="0 0 24 24" fill="currentColor">
      <path d="M7 4h3v3H7zM14 4h3v3h-3zM7 10.5h3v3H7zM14 10.5h3v3h-3zM7 17h3v3H7zM14 17h3v3h-3z" />
    </svg>
  );
}

/**
 * The compact list of hidden icons under the chevron: one 28 px row per icon with its
 * image, its name and a grip, and nothing else. It is a menu (arrows, Escape, a press
 * outside closes it) and a drop zone for pinned icons, outlined while one is dragged.
 * @param props - See {@link TrayListProps}.
 * @returns The list panel.
 */
export function TrayList({ icons, images, left, top, focusFirst, drag, onClose, forward }: TrayListProps) {
  return (
    // `display: contents`: the wrapper only marks the drop zone and carries its outline flag.
    <div className="berth-tray-list" data-tray-zone="hidden" data-drop={drag.dragging?.from === "bar"}>
      <Popup
        label="Icônes masquées"
        left={left}
        top={top}
        width={LIST_WIDTH}
        focusFirst={focusFirst}
        onClose={onClose}
        onSwitch={() => undefined}
      >
        {icons.map((icon) => (
          <button
            key={icon.key}
            type="button"
            role="menuitem"
            tabIndex={-1}
            className="berth-mi berth-tray-row"
            {...iconInput(icon, "hidden", drag, forward)}
          >
            <span className="berth-tray-cell">
              <TrayImage url={icon.imageId === null ? null : images.get(icon.imageId)} />
            </span>
            <span className="berth-tray-name">{trayName(icon)}</span>
            <Grip />
          </button>
        ))}
      </Popup>
    </div>
  );
}
