import type { KeyboardEvent, MouseEvent, PointerEvent } from "react";
import { intents, type TrayButton } from "../../../lib/ipc";
import type { TrayIcon } from "../../../lib/snapshot";
import { useImages } from "../../../lib/useImages";
import { PixelImage } from "../PixelImage";
import { send } from "../send";
import type { TrayDragState, TrayZone } from "./useTrayDrag";

/**
 * The name an icon goes by: the one Rust gives it (its tooltip's first line, else its
 * application's name), or a placeholder when it has none.
 * @param icon - The icon from the snapshot.
 * @returns For example « Discord », or « Icône sans nom ».
 */
export function trayName(icon: TrayIcon): string {
  return icon.name || "Icône sans nom";
}

/**
 * The tray images as data URLs, by image id: each id is asked for once, while it is in
 * use; an id that leaves `icons` is forgotten. An id still loading is absent; one Rust
 * no longer has maps to `null`.
 * @param icons - Every icon on screen, pinned and hidden.
 * @returns The images received so far.
 */
export function useTrayImages(icons: readonly TrayIcon[]): ReadonlyMap<string, string | null> {
  return useImages(
    icons.map((icon) => icon.imageId),
    intents.trayImage,
    "tray_image",
  );
}

/**
 * An icon's 16 px image on whole device pixels ({@link PixelImage}), or a raised square
 * while there is none.
 * @param props - `url`: the image's data URL, `null` or absent for none; `zoom`: the CSS
 * zoom of the surface, the bar scale over 100 in the bar, 1 (the default) in the list.
 * @returns The decorative image.
 */
export function TrayImage({ url, zoom }: { url: string | null | undefined; zoom?: number }) {
  return url ? (
    <PixelImage src={url} zoom={zoom} />
  ) : (
    <span className="berth-tray-placeholder" aria-hidden="true" />
  );
}

/** What each zone tells assistive technology about its keys. */
const KEYS: Record<TrayZone, { shortcuts: string; description: string }> = {
  bar: {
    shortcuts: "Alt+ArrowDown Shift+F10",
    description: "Alt+Flèche bas : ranger dans les icônes masquées. Maj+F10 : menu de l'icône.",
  },
  hidden: {
    shortcuts: "Alt+ArrowUp Shift+F10",
    description: "Alt+Flèche haut : épingler dans la barre. Maj+F10 : menu de l'icône.",
  },
};

/**
 * The input props of an icon, in the bar or in the list. A press may become a drag;
 * otherwise left click, double click and right click are forwarded to the icon's
 * application. The right click also comes from Shift+F10 and the Menu key, which the
 * browser turns into a `contextmenu` event on the focused element. Alt+↑ pins a hidden
 * icon, Alt+↓ hides a pinned one.
 * @param icon - The icon.
 * @param zone - Where it is shown.
 * @param drag - The tray's drag state.
 * @param forward - Sends a click to the icon's application.
 * @returns Props to spread on the icon's element.
 */
export function iconInput(
  icon: TrayIcon,
  zone: TrayZone,
  drag: TrayDragState,
  forward: (key: string, button: TrayButton) => void,
) {
  const move = zone === "bar" ? "ArrowDown" : "ArrowUp";
  return {
    "aria-keyshortcuts": KEYS[zone].shortcuts,
    "aria-description": KEYS[zone].description,
    onPointerDown: (event: PointerEvent) => drag.start(event, icon.key, zone),
    // The second click of a double click comes as `dblclick`; a keyboard click has detail 0.
    onClick: (event: MouseEvent) => {
      if (event.detail <= 1) forward(icon.key, "left");
    },
    onDoubleClick: () => forward(icon.key, "double"),
    onContextMenu: (event: MouseEvent) => {
      event.preventDefault();
      forward(icon.key, "right");
    },
    onKeyDown: (event: KeyboardEvent) => {
      if (!event.altKey || event.key !== move) return;
      // Kept from the list's own arrow handling, which would move the focus.
      event.preventDefault();
      event.stopPropagation();
      send("tray_pin", intents.trayPin(icon.key, zone === "hidden"));
    },
  };
}
