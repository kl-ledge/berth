import type { KeyboardEvent, MouseEvent } from "react";
import { useNow } from "../../lib/useNow";
import { CLOCK_PANEL_WIDTH } from "./clock/ClockPanel";
import type { BarPanelState } from "./useBarPanel";

const DATE = new Intl.DateTimeFormat("fr-FR", { weekday: "short", day: "numeric", month: "short" });
const TIME = new Intl.DateTimeFormat("fr-FR", { hour: "2-digit", minute: "2-digit", hourCycle: "h23" });

/**
 * The bar's date: short weekday, day, short month.
 * @param now - The moment to show.
 * @returns For example « dim. 6 déc. ».
 */
export function formatBarDate(now: Date): string {
  return DATE.format(now);
}

/**
 * The bar's time, on 24 hours.
 * @param now - The moment to show.
 * @returns For example « 14:32 ».
 */
export function formatBarTime(now: Date): string {
  return TIME.format(now);
}

/** Two digits, for the `datetime` attribute. */
const two = (n: number) => String(n).padStart(2, "0");

/** The clock panel's room from the bar's right edge, from the mockup. */
const EDGE = 8;

/** What a {@link Clock} needs. */
export interface ClockProps {
  /** The bar's panel; the clock panel is one of them. */
  panel: BarPanelState;
}

/**
 * The date in the second ink and the time in tabular digits, refreshed on the minute: one
 * button that opens the clock panel in the panel window, 8 px from the bar's right edge,
 * like a menu of the bar (↓ too).
 * @param props - See {@link ClockProps}.
 * @returns The clock of the bar.
 */
export function Clock({ panel }: ClockProps) {
  const now = useNow();
  const stamp = `${now.getFullYear()}-${two(now.getMonth() + 1)}-${two(now.getDate())}T${two(now.getHours())}:${two(now.getMinutes())}`;
  const anchorX = () => window.innerWidth - EDGE - CLOCK_PANEL_WIDTH;

  const toggle = (event: MouseEvent) => {
    // A click from the keyboard (Enter, Space) has no pointer position: detail 0.
    panel.toggle({ kind: "clock" }, anchorX(), event.detail === 0);
  };
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key !== "ArrowDown") return;
    event.preventDefault();
    panel.show({ kind: "clock" }, anchorX(), true);
  };

  return (
    <button
      type="button"
      className="bb berth-bar-clock"
      aria-haspopup="dialog"
      aria-expanded={panel.open?.kind === "clock"}
      onClick={toggle}
      onKeyDown={onKeyDown}
    >
      <time dateTime={stamp}>
        <span className="berth-bar-date">{formatBarDate(now)}</span>
        <span className="berth-bar-time">{formatBarTime(now)}</span>
      </time>
    </button>
  );
}
