import { useCallback, useEffect, useLayoutEffect, useRef, type KeyboardEvent } from "react";
import { intents } from "../../../lib/ipc";
import type { Brightness, StatusView } from "../../../lib/snapshot";
import { cycleTab, PANEL_TAB_STOPS, usePressOutside } from "../panelDialog";
import { send } from "../send";
import { BatteryModule } from "./BatteryModule";
import { BrightnessModule } from "./BrightnessModule";
import { Connections } from "./Connections";
import { SoundModule } from "./SoundModule";
import "./control.css";

/** The panel's width in CSS pixels, from the mockup. */
export const PANEL_WIDTH = 364;

/**
 * How the panel was closed: `"escape"` (the keyboard) and `"outside"` (a press
 * elsewhere in the panel window) dismiss it, giving the foreground back to the window in
 * front at the opening; `"page"` (a Windows Settings page opened from the panel) hands
 * nothing back, so the page can come in front of the window that was active.
 */
export type ClosedBy = "escape" | "outside" | "page";

/** What a {@link ControlCenter} needs. */
export interface ControlCenterProps {
  /** The readouts from the snapshot. */
  status: StatusView;
  /** The brightness of the screen of the bar that opens the panel. */
  brightness: Brightness;
  /** Whether the first control takes the focus (keyboard opening); otherwise the panel does. */
  focusFirst: boolean;
  /** Closes the panel; see {@link ClosedBy} for what each way asks of the bar. */
  onClose: (by: ClosedBy) => void;
}

/**
 * The control center, drawn in the panel window under the bar's right end: connections
 * and quick settings, the Son module, the Luminosité module and, on a machine with a
 * battery, the Batterie module. It is a non-modal `role="dialog"` (it holds
 * sliders, so it is no menu): the bar stays usable, Tab and Shift+Tab cycle inside it,
 * Escape closes it, and a press outside closes it, except on a bar button with a popup
 * (`aria-haspopup`), whose own click closes or switches. Opening it asks Rust to read
 * the screen's brightness again, as it may have been changed on the screen itself.
 * @param props - See {@link ControlCenterProps}.
 * @returns The panel.
 */
export function ControlCenter({ status, brightness, focusFirst, onClose }: ControlCenterProps) {
  const panel = useRef<HTMLDivElement>(null);

  useEffect(() => {
    send("read_brightness", intents.readBrightness());
  }, []);

  useLayoutEffect(() => {
    const root = panel.current;
    if (!root) return;
    const first = focusFirst ? root.querySelector<HTMLElement>(PANEL_TAB_STOPS) : null;
    (first ?? root).focus();
    // The opening alone places the focus; later it is the user's.
    // eslint-disable-next-line react-hooks/exhaustive-deps -- runs once, on opening.
  }, []);

  usePressOutside(
    panel,
    useCallback(() => onClose("outside"), [onClose]),
  );

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key === "Escape") {
      event.preventDefault();
      onClose("escape");
      return;
    }
    cycleTab(event);
  };

  return (
    <div
      ref={panel}
      className="berth-panel berth-cc"
      role="dialog"
      aria-label="Centre de contrôle"
      tabIndex={-1}
      style={{ width: PANEL_WIDTH }}
      onKeyDown={onKeyDown}
    >
      <Connections status={status} onClose={onClose} />
      <SoundModule status={status} onClose={onClose} />
      <BrightnessModule brightness={brightness} />
      {status.battery ? <BatteryModule battery={status.battery} onClose={onClose} /> : null}
    </div>
  );
}
