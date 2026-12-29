import { useEffect, useRef, useState, type KeyboardEvent, type MouseEvent } from "react";
import { intents } from "../../lib/ipc";
import type { ActiveApp, PanelTarget } from "../../lib/snapshot";
import { BerthLogo, WindowsLogo } from "./icons";
import { PixelImage } from "./PixelImage";
import { sameTarget, usePanelWalk, type BarPanelState } from "./useBarPanel";

/** The Berth menu's left edge from the bar's, from the mockup, whatever the bar scale. */
const BERTH_LEFT = 8;

/** The menus of the left side, by button. */
type LeftMenu = "berth" | "app" | "window" | "help";

/** The panel each left button opens. */
const TARGETS: Record<LeftMenu, PanelTarget> = {
  berth: { kind: "berthMenu" },
  // The application has one menu today: the first of its row.
  app: { kind: "appMenu", index: 0 },
  window: { kind: "windowMenu" },
  help: { kind: "help" },
};

/**
 * The active application's icon as a data URL, fetched once per id; a reply for an id
 * that is no longer current is dropped.
 */
function useAppIcon(iconId: string | null): string | null {
  const [icon, setIcon] = useState<{ id: string; url: string | null } | null>(null);
  useEffect(() => {
    if (iconId === null) return;
    let live = true;
    intents.appIcon(iconId).then(
      (url) => {
        if (live) setIcon({ id: iconId, url });
      },
      (error: unknown) => console.error("app_icon failed", error),
    );
    return () => {
      live = false;
    };
  }, [iconId]);
  return icon !== null && icon.id === iconId ? icon.url : null;
}

/** What {@link LeftMenus} needs. */
export interface LeftMenusProps {
  /** The application in front, or the Start menu; `null` on the desktop. */
  app: ActiveApp | null;
  /** The bar scale in percent, for the application icon's pixels. */
  pct: number;
  /** The bar's panel. */
  panel: BarPanelState;
}

/**
 * The left of the bar: Berth's logo, the active application's icon and name, « Fenêtre »
 * and « Aide », each opening its menu in the panel window, under the button. On the
 * desktop the name reads « Bureau » and opens nothing, and the application menus are
 * gone; the same goes for the Start menu, « Démarrer » beside Windows' logo. While a menu
 * is open, hovering another menu button opens its menu instead, as on macOS; ← and → in
 * the menu (relayed by Rust, {@link usePanelWalk}) open the neighbouring one, wrapping. The panel's anchor is the button's left edge as the
 * browser measures it, through the strip's zoom: logical pixels from the bar's left
 * edge, which Rust only scales by the screen's DPI. The Berth menu stays 8 px in.
 * @param props - See {@link LeftMenusProps}.
 * @returns The menu buttons.
 */
export function LeftMenus({ app, pct, panel }: LeftMenusProps) {
  const { open, show, toggle } = panel;
  const icon = useAppIcon(app?.iconId ?? null);
  const buttons = useRef<Partial<Record<LeftMenu, HTMLButtonElement | null>>>({});
  const menus = app !== null && !app.startMenu;
  const order: LeftMenu[] = menus ? ["berth", "app", "window", "help"] : ["berth"];

  const anchorOf = (menu: LeftMenu) => (menu === "berth" ? BERTH_LEFT : (buttons.current[menu]?.getBoundingClientRect().left ?? BERTH_LEFT));

  usePanelWalk(({ target, step }) => {
    const at = order.findIndex((menu) => sameTarget(target, TARGETS[menu]));
    if (at < 0) return;
    const next = order[(at + step + order.length) % order.length];
    if (next && next !== order[at]) show(TARGETS[next], anchorOf(next), true);
  });

  const trigger = (menu: LeftMenu) => ({
    ref: (element: HTMLButtonElement | null) => {
      buttons.current[menu] = element;
    },
    type: "button" as const,
    className: "bb",
    "aria-haspopup": "menu" as const,
    "aria-expanded": sameTarget(open, TARGETS[menu]),
    // A click from the keyboard (Enter, Space) has no pointer position: detail 0.
    onClick: (event: MouseEvent) => toggle(TARGETS[menu], anchorOf(menu), event.detail === 0),
    onPointerEnter: () => {
      if (open && !sameTarget(open, TARGETS[menu])) show(TARGETS[menu], anchorOf(menu), false);
    },
    onKeyDown: (event: KeyboardEvent) => {
      if (event.key !== "ArrowDown") return;
      event.preventDefault();
      show(TARGETS[menu], anchorOf(menu), true);
    },
  });

  return (
    <div className="berth-bar-group">
      <button {...trigger("berth")} aria-label="Menu Berth">
        <BerthLogo />
      </button>
      {menus ? (
        <>
          <button {...trigger("app")} className="bb berth-bar-app">
            {icon ? <PixelImage src={icon} zoom={pct / 100} /> : null}
            <span>{app.name}</span>
          </button>
          <button {...trigger("window")}>Fenêtre</button>
          <button {...trigger("help")}>Aide</button>
        </>
      ) : (
        <span className="bb berth-bar-app">
          {app ? <WindowsLogo /> : null}
          <span>{app ? app.name : "Bureau"}</span>
        </span>
      )}
    </div>
  );
}
