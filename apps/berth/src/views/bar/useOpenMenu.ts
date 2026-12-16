import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { useCallback, useEffect, useRef, useState } from "react";
import { intents } from "../../lib/ipc";
import { send } from "./send";

/**
 * Sent by Rust to a bar whose panel it folded, because an application's menu opened from
 * the tray list ended elsewhere and the bar could not take the keyboard back.
 */
export const PANEL_FOLDED_EVENT = "bar-panel-folded";

/**
 * A menu of the bar; `tray` is the list of hidden notification icons, `control` the
 * control center, `clock` the clock panel.
 */
export type BarMenu = "berth" | "app" | "window" | "help" | "tray" | "control" | "clock";

/** The menu on screen and how it was opened. */
export interface OpenMenu {
  /** Which menu. */
  menu: BarMenu;
  /** Whether its first item takes the focus (keyboard opening) or the menu itself (pointer). */
  focusFirst: boolean;
}

/** The open menu of the bar and the two ways to change it. */
export interface OpenMenuState {
  /** The menu on screen, `null` when none is. */
  open: OpenMenu | null;
  /** Shows `menu` in place of any other. */
  show: (menu: BarMenu, focusFirst: boolean) => void;
  /** Closes the open menu; nothing when none is. */
  close: () => void;
  /**
   * Takes the open menu off the screen without asking Rust to close the panel: the
   * intent just sent (`app_action`, `app_activate`) closes it in Rust, in order with what
   * it does.
   */
  dismiss: () => void;
  /**
   * Closes the open menu because it has just opened a Windows Settings page: the panel
   * folds without giving the foreground back, so the page, not the window that was
   * active, comes to the front.
   */
  closeForPage: () => void;
  /**
   * Keeps the open menu through the window's next loss of the keyboard, once: an
   * application's own menu, opened from the tray list, takes it. When that menu ends,
   * Rust gives the bar the keyboard back or folds the panel ({@link PANEL_FOLDED_EVENT}),
   * which closes the menu.
   */
  hold: () => void;
}

/**
 * Which menu of the bar is open; one at most. The panel area follows: the first menu
 * asks for it, switching menus keeps it, closing the last gives it back. The window
 * losing the keyboard (a click on another screen, Alt+F4 or a fullscreen window, which
 * fold the panel in Rust) closes the menu too, unless the menu is held (see
 * {@link OpenMenuState.hold}); so does Rust folding the panel ({@link PANEL_FOLDED_EVENT}).
 * @returns The open menu and the functions that change it.
 */
export function useOpenMenu(): OpenMenuState {
  const [open, setOpen] = useState<OpenMenu | null>(null);
  // The panel's state for the intents, ahead of renders: a click on the backdrop may
  // close the menu twice (its press, then its click).
  const panel = useRef(false);
  const held = useRef(false);

  const show = useCallback((menu: BarMenu, focusFirst: boolean) => {
    if (!panel.current) {
      panel.current = true;
      send("bar_panel", intents.barPanel(true));
    }
    setOpen({ menu, focusFirst });
  }, []);

  const dismiss = useCallback(() => {
    panel.current = false;
    held.current = false;
    setOpen(null);
  }, []);

  const close = useCallback(() => {
    if (!panel.current) return;
    send("bar_panel", intents.barPanel(false));
    dismiss();
  }, [dismiss]);

  const closeForPage = useCallback(() => {
    if (!panel.current) return;
    send("bar_panel", intents.foldBarPanelForPage());
    dismiss();
  }, [dismiss]);

  const hold = useCallback(() => {
    held.current = true;
  }, []);

  const isOpen = open !== null;
  useEffect(() => {
    if (!isOpen) return;
    const onBlur = () => {
      if (held.current) held.current = false;
      else close();
    };
    const onFocus = () => {
      held.current = false;
    };
    window.addEventListener("blur", onBlur);
    window.addEventListener("focus", onFocus);
    return () => {
      window.removeEventListener("blur", onBlur);
      window.removeEventListener("focus", onFocus);
    };
  }, [isOpen, close]);

  useEffect(() => {
    const unlisten = getCurrentWebviewWindow().listen(PANEL_FOLDED_EVENT, close);
    return () => {
      void unlisten.then((stop) => stop());
    };
  }, [close]);

  return { open, show, close, dismiss, closeForPage, hold };
}
