import { useEffect, useLayoutEffect, useRef, type KeyboardEvent } from "react";
import { intents } from "../../../lib/ipc";
import type { Brightness, StatusView } from "../../../lib/snapshot";
import { send } from "../send";
import { BrightnessModule } from "./BrightnessModule";
import { Connections } from "./Connections";
import { SoundModule } from "./SoundModule";
import "./control.css";

/** The panel's width in CSS pixels, from the mockup. */
export const PANEL_WIDTH = 364;

/** What Tab stops on inside the panel, in document order. */
const TAB_STOPS = 'button:not([disabled]):not([tabindex="-1"]), input:not([disabled]), [tabindex="0"]';

/**
 * How the panel was closed: `"escape"` gives the focus back to the status button;
 * `"outside"` (a press elsewhere) leaves it where the press put it; `"page"` (a Windows
 * Settings page opened from the panel) also keeps the foreground on the bar, so the page
 * can come in front of the window that was active.
 */
export type ClosedBy = "escape" | "outside" | "page";

/** What a {@link ControlCenter} needs. */
export interface ControlCenterProps {
  /** The readouts from the snapshot. */
  status: StatusView;
  /** The brightness of the screen of the bar that opens the panel. */
  brightness: Brightness;
  /** Top edge in the window, in CSS pixels: under the bar. */
  top: number;
  /** Whether the first control takes the focus (keyboard opening); otherwise the panel does. */
  focusFirst: boolean;
  /** Closes the panel; see {@link ClosedBy} for what each way asks of the bar. */
  onClose: (by: ClosedBy) => void;
}

/**
 * The control center, under the bar on the right: connections and quick settings, the
 * Son module and the Luminosité module. It is a non-modal `role="dialog"` (it holds
 * sliders, so it is no menu): the bar stays usable, Tab and Shift+Tab cycle inside it,
 * Escape closes it, and a press outside closes it, except on a bar button with a popup
 * (`aria-haspopup`), whose own click closes or switches. Opening it asks Rust to read
 * the screen's brightness again, as it may have been changed on the screen itself.
 * @param props - See {@link ControlCenterProps}.
 * @returns The panel.
 */
export function ControlCenter({ status, brightness, top, focusFirst, onClose }: ControlCenterProps) {
  const panel = useRef<HTMLDivElement>(null);

  useEffect(() => {
    send("read_brightness", intents.readBrightness());
  }, []);

  useLayoutEffect(() => {
    const root = panel.current;
    if (!root) return;
    const first = focusFirst ? root.querySelector<HTMLElement>(TAB_STOPS) : null;
    (first ?? root).focus();
    // The opening alone places the focus; later it is the user's.
    // eslint-disable-next-line react-hooks/exhaustive-deps -- runs once, on opening.
  }, []);

  useEffect(() => {
    const onPress = (event: PointerEvent) => {
      const target = event.target;
      if (!(target instanceof Element)) return;
      if (panel.current?.contains(target) || target.closest("[aria-haspopup]")) return;
      onClose("outside");
    };
    document.addEventListener("pointerdown", onPress, true);
    return () => document.removeEventListener("pointerdown", onPress, true);
  }, [onClose]);

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key === "Escape") {
      event.preventDefault();
      onClose("escape");
      return;
    }
    if (event.key !== "Tab") return;
    const stops = Array.from(event.currentTarget.querySelectorAll<HTMLElement>(TAB_STOPS));
    const first = stops[0];
    const last = stops.at(-1);
    if (!first || !last) return;
    const active = document.activeElement;
    if (event.shiftKey && (active === first || active === event.currentTarget)) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && active === last) {
      event.preventDefault();
      first.focus();
    }
  };

  return (
    <div
      ref={panel}
      className="berth-panel berth-cc"
      role="dialog"
      aria-label="Centre de contrôle"
      tabIndex={-1}
      style={{ top, width: PANEL_WIDTH }}
      onKeyDown={onKeyDown}
    >
      <Connections status={status} onClose={onClose} />
      <SoundModule status={status} onClose={onClose} />
      <BrightnessModule brightness={brightness} />
    </div>
  );
}
