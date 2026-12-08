import { useEffect, useRef, useState, type KeyboardEvent, type MouseEvent } from "react";
import { createPortal } from "react-dom";
import { intents } from "../../lib/ipc";
import type { ActiveApp, UpdateView } from "../../lib/snapshot";
import { BerthLogo } from "./icons";
import { PixelImage } from "./PixelImage";
import { AppMenu } from "./menus/AppMenu";
import { BerthMenu } from "./menus/BerthMenu";
import { HelpMenu } from "./menus/HelpMenu";
import type { MenuFrame } from "./menus/Popup";
import { WindowMenu } from "./menus/WindowMenu";
import type { BarMenu, OpenMenuState } from "./useOpenMenu";

/** The Berth menu's left edge in the window, from the mockup. */
const BERTH_LEFT = 8;
/** Gap between the bar's bottom edge and a menu, from the mockup. */
const MENU_GAP = 6;
/** The bar's height at 100 %. */
const BAR_HEIGHT = 32;
/** The menus that act on the application in front. */
const APP_MENUS: readonly BarMenu[] = ["app", "window", "help"];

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
  /** The application in front; `null` on the desktop. */
  app: ActiveApp | null;
  /** The bar scale in percent, which places the menus under it. */
  pct: number;
  /** The bar's open menu. */
  menus: OpenMenuState;
  /** Where Berth's own update stands, for the Berth menu. */
  update: UpdateView;
}

/**
 * The left of the bar: Berth's logo, the active application's icon and name, « Fenêtre »
 * and « Aide », each opening its menu under it. On the desktop the name reads « Bureau »
 * and opens nothing, and the application menus are gone. While a menu is open, hovering
 * another menu button opens its menu instead, as on macOS. The menus are drawn outside
 * the bar's zoom: they keep their size whatever the bar scale.
 * @param props - See {@link LeftMenusProps}.
 * @returns The menu buttons and the open menu.
 */
export function LeftMenus({ app, pct, menus, update }: LeftMenusProps) {
  const { open, show, close, dismiss } = menus;
  const icon = useAppIcon(app?.iconId ?? null);
  const buttons = useRef<Partial<Record<BarMenu, HTMLButtonElement | null>>>({});
  const order: BarMenu[] = app ? ["berth", "app", "window", "help"] : ["berth"];

  // The desktop came in front under an application menu: that menu has nothing left to act on.
  const orphaned = open !== null && APP_MENUS.includes(open.menu) && app === null;
  useEffect(() => {
    if (orphaned) close();
  }, [orphaned, close]);

  const toggle = (menu: BarMenu) => (event: MouseEvent) => {
    if (open?.menu === menu) close();
    // A click from the keyboard (Enter, Space) has no pointer position: detail 0.
    else show(menu, event.detail === 0);
  };
  const hover = (menu: BarMenu) => () => {
    if (open && open.menu !== menu) show(menu, false);
  };
  const onTriggerKey = (menu: BarMenu) => (event: KeyboardEvent) => {
    if (event.key !== "ArrowDown") return;
    event.preventDefault();
    show(menu, true);
  };
  const trigger = (menu: BarMenu) => ({
    ref: (element: HTMLButtonElement | null) => {
      buttons.current[menu] = element;
    },
    type: "button" as const,
    className: "bb",
    "aria-haspopup": "menu" as const,
    "aria-expanded": open?.menu === menu,
    onClick: toggle(menu),
    onPointerEnter: hover(menu),
    onKeyDown: onTriggerKey(menu),
  });

  const switchMenu = (step: 1 | -1) => {
    if (!open) return;
    const target = order[(order.indexOf(open.menu) + step + order.length) % order.length];
    if (target) show(target, true);
  };

  const frame = (menu: BarMenu): MenuFrame => ({
    left: menu === "berth" ? BERTH_LEFT : (buttons.current[menu]?.getBoundingClientRect().left ?? BERTH_LEFT),
    top: Math.round((BAR_HEIGHT * pct) / 100) + MENU_GAP,
    focusFirst: open?.focusFirst ?? false,
    onClose: close,
    onSwitch: switchMenu,
  });

  // The tray list is drawn by the tray.
  const popup = (() => {
    if (!open) return null;
    const { menu } = open;
    if (menu === "berth") return <BerthMenu key={menu} update={update} {...frame(menu)} />;
    if (!app) return null;
    if (menu === "app") return <AppMenu key={menu} name={app.name} onChosen={dismiss} {...frame(menu)} />;
    if (menu === "window") return <WindowMenu key={menu} onChosen={dismiss} {...frame(menu)} />;
    if (menu === "help") return <HelpMenu key={menu} name={app.name} onChosen={dismiss} {...frame(menu)} />;
    return null;
  })();

  return (
    <div className="berth-bar-group">
      <button {...trigger("berth")} aria-label="Menu Berth">
        <BerthLogo />
      </button>
      {app ? (
        <>
          <button {...trigger("app")} className="bb berth-bar-app">
            {icon ? <PixelImage src={icon} zoom={pct / 100} /> : null}
            <span>{app.name}</span>
          </button>
          <button {...trigger("window")}>Fenêtre</button>
          <button {...trigger("help")}>Aide</button>
        </>
      ) : (
        <span className="bb berth-bar-app">Bureau</span>
      )}
      {popup ? createPortal(popup, document.body) : null}
    </div>
  );
}
