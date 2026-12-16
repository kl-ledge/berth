import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { useCallback, useEffect, useRef } from "react";
import { intents } from "../../lib/ipc";
import type { BarPanelView, PanelTarget } from "../../lib/snapshot";
import { send } from "./send";

/**
 * Sent by Rust to the bar under the open panel when ← or → is pressed in it; the payload
 * is a {@link PanelWalk}. The bar opens the neighbouring menu, since only it knows where
 * its buttons are.
 */
export const PANEL_WALK_EVENT = "bar-panel-walk";

/** A step of the ← → walk between the bar's menus, from the panel open on `target`. */
export interface PanelWalk {
  /** The panel open when the arrow was pressed. */
  target: PanelTarget;
  /** `1` for →, `-1` for ←. */
  step: 1 | -1;
}

/**
 * Whether `payload` is a {@link PanelWalk}.
 * @param payload - What the event carried.
 * @returns `true` for a walk Rust could have sent.
 */
export function isPanelWalk(payload: unknown): payload is PanelWalk {
  if (typeof payload !== "object" || payload === null) return false;
  const { target, step } = payload as Partial<PanelWalk>;
  return (step === 1 || step === -1) && typeof target === "object" && target !== null && typeof target.kind === "string";
}

/**
 * Whether two panel targets are the same panel; the application menus also compare their
 * index, the bar widgets' menus their widget.
 * @param a - A target, or `null` for none.
 * @param b - Another target.
 * @returns `true` when both name the same panel.
 */
export function sameTarget(a: PanelTarget | null, b: PanelTarget): boolean {
  if (a === null || a.kind !== b.kind) return false;
  if (a.kind === "appMenu" && b.kind === "appMenu") return a.index === b.index;
  if (a.kind === "barWidget" && b.kind === "barWidget") return a.widget === b.widget;
  return true;
}

/** The panel of a bar and the ways the bar changes it. */
export interface BarPanelState {
  /** The panel open under this bar, from the snapshot; `null` when none is (or it hangs from another bar). */
  open: PanelTarget | null;
  /**
   * Opens `target`'s panel in place of any other, its card's left edge `anchorX`
   * logical px from the bar's left edge (as `getBoundingClientRect` measures it, through
   * the strip's zoom); its first item takes the focus when `focusFirst`.
   */
  show: (target: PanelTarget, anchorX: number, focusFirst: boolean) => void;
  /** Closes `target`'s panel when it is the open one, else opens it as {@link BarPanelState.show} does. */
  toggle: (target: PanelTarget, anchorX: number, focusFirst: boolean) => void;
  /** Closes the open panel, dismissed; once per opening, nothing when none is open. */
  close: () => void;
}

/**
 * The bar's side of its panel, which the panel window draws (`views/panel`): the bar
 * sends `open_panel` and `close_panel`, and reads which panel is open from the snapshot
 * (`bar.panel`), to press its button. The bar window is no-activate and never holds the
 * keyboard, so it closes the panel itself on a press anywhere on the strip but a button
 * with a popup (`aria-haspopup`, whose own click switches or closes) or an element
 * marked `data-keeps-popup` (the pinned tray icons while the list is open, which may be
 * dragged onto it).
 * @param monitor - The bar's monitor, from its address; `null` sends nothing.
 * @param panel - The snapshot's open panel, `undefined` before the first snapshot.
 * @returns The open panel and the functions that change it.
 */
export function useBarPanel(monitor: string | null, panel: BarPanelView | null | undefined): BarPanelState {
  const open = panel && panel.monitor === monitor ? panel.target : null;
  const openKey = open ? JSON.stringify(open) : null;
  // A press on a pinned icon closes, then its click would close again before the snapshot catches up.
  const closed = useRef(false);
  useEffect(() => {
    closed.current = false;
  }, [openKey]);

  const show = useCallback(
    (target: PanelTarget, anchorX: number, focusFirst: boolean) => {
      if (monitor === null) return;
      send("open_panel", intents.openPanel(monitor, target, anchorX, focusFirst));
    },
    [monitor],
  );

  const isOpen = open !== null;
  const close = useCallback(() => {
    if (!isOpen || closed.current) return;
    closed.current = true;
    send("close_panel", intents.closePanel("dismiss"));
  }, [isOpen]);

  const toggle = (target: PanelTarget, anchorX: number, focusFirst: boolean) => {
    if (sameTarget(open, target)) close();
    else show(target, anchorX, focusFirst);
  };

  useEffect(() => {
    if (!isOpen) return;
    const onPress = (event: PointerEvent) => {
      const target = event.target;
      if (target instanceof Element && target.closest("[aria-haspopup], [data-keeps-popup]")) return;
      close();
    };
    document.addEventListener("pointerdown", onPress, true);
    return () => document.removeEventListener("pointerdown", onPress, true);
  }, [isOpen, close]);

  return { open, show, toggle, close };
}

/**
 * Calls `onWalk` each time Rust relays ← or → from the panel ({@link PANEL_WALK_EVENT});
 * the latest `onWalk` is called, without subscribing again.
 * @param onWalk - What the bar does with the step.
 */
export function usePanelWalk(onWalk: (walk: PanelWalk) => void): void {
  const latest = useRef(onWalk);
  useEffect(() => {
    latest.current = onWalk;
  });
  useEffect(() => {
    const unlisten = getCurrentWebviewWindow().listen<unknown>(PANEL_WALK_EVENT, (event) => {
      if (isPanelWalk(event.payload)) latest.current(event.payload);
    });
    return () => {
      void unlisten.then((stop) => stop());
    };
  }, []);
}
