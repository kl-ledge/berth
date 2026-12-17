import { isoWeek } from "@berth/widgets";
import { useCallback, useLayoutEffect, useRef, useState, type CSSProperties, type KeyboardEvent } from "react";
import { useNow } from "../../../lib/useNow";
import { cycleTab, PANEL_TAB_STOPS, usePressOutside } from "../panelDialog";
import { formatLongDate, formatMonthTitle } from "./format";
import { monthWeeks } from "./weeks";
import "./clock.css";

/** The panel's width in CSS pixels, from the mockup (docs/mockups/berth-clock-panel.html). */
export const CLOCK_PANEL_WIDTH = 308;

/** How the panel was closed: from the keyboard (`"escape"`) or by a press elsewhere in the panel window (`"outside"`); both dismiss it. */
export type ClockClosedBy = "escape" | "outside";

/** What a {@link ClockPanel} needs. */
export interface ClockPanelProps {
  /** Whether the first control takes the focus (keyboard opening); otherwise the panel does. */
  focusFirst: boolean;
  /** Closes the panel. */
  onClose: (by: ClockClosedBy) => void;
}

/** A month on display: its full year and its month, 0 for January. */
interface Shown {
  year: number;
  month: number;
}

const INITIALS = ["L", "M", "M", "J", "V", "S", "D"];
const two = (n: number) => String(n).padStart(2, "0");
const sameDay = (a: Date, b: Date) => a.getFullYear() === b.getFullYear() && a.getMonth() === b.getMonth() && a.getDate() === b.getDate();

/**
 * The clock panel, drawn in the panel window under the bar's right end: the time to the second, the date in full
 * and its ISO week, then a month calendar on six weeks that ‹ ›, PageUp and PageDown
 * browse; « Aujourd'hui » comes back to the current month when another is on display.
 * Like the control center, it is a non-modal `role="dialog"`: Tab and Shift+Tab cycle
 * inside it, Escape closes it, and a press outside closes it, except on a bar button
 * with a popup. It ticks every second only while it is mounted, and each opening starts
 * on the current month.
 * @param props - See {@link ClockPanelProps}.
 * @returns The panel.
 */
export function ClockPanel({ focusFirst, onClose }: ClockPanelProps) {
  const panel = useRef<HTMLDivElement>(null);
  const now = useNow("second");
  const [shown, setShown] = useState<Shown>(() => ({ year: now.getFullYear(), month: now.getMonth() }));
  const current = shown.year === now.getFullYear() && shown.month === now.getMonth();

  const move = (delta: number) =>
    setShown(({ year, month }) => ({ year: year + Math.floor((month + delta) / 12), month: (((month + delta) % 12) + 12) % 12 }));

  useLayoutEffect(() => {
    const root = panel.current;
    if (!root) return;
    const first = focusFirst ? root.querySelector<HTMLElement>(PANEL_TAB_STOPS) : null;
    (first ?? root).focus();
    // The opening alone places the focus; later it is the user's.
    // eslint-disable-next-line react-hooks/exhaustive-deps -- runs once, on opening.
  }, []);

  // « Aujourd'hui » leaves when the current month comes on display, by its own click or at
  // midnight; holding the focus, it would drop it to the body, out of the panel's keys.
  const previous = useRef<HTMLButtonElement>(null);
  const wasCurrent = useRef(current);
  useLayoutEffect(() => {
    if (current && !wasCurrent.current && !panel.current?.contains(document.activeElement)) previous.current?.focus();
    wasCurrent.current = current;
  }, [current]);

  usePressOutside(
    panel,
    useCallback(() => onClose("outside"), [onClose]),
  );

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key === "Escape") {
      event.preventDefault();
      onClose("escape");
    } else if (event.key === "PageUp" || event.key === "PageDown") {
      event.preventDefault();
      move(event.key === "PageUp" ? -1 : 1);
    } else {
      cycleTab(event);
    }
  };

  return (
    <div
      ref={panel}
      className="berth-panel berth-clock"
      role="dialog"
      aria-label="Date et heure"
      tabIndex={-1}
      style={{ width: CLOCK_PANEL_WIDTH }}
      onKeyDown={onKeyDown}
    >
      <div className="berth-clock-module berth-clock-now">
        <div className="berth-clock-time">
          {two(now.getHours())}:{two(now.getMinutes())}
          <span className="berth-clock-seconds">:{two(now.getSeconds())}</span>
        </div>
        <div className="berth-clock-long">{formatLongDate(now)}</div>
        <div className="berth-clock-week">Semaine {isoWeek(now)}</div>
      </div>
      <div className="berth-clock-module berth-clock-calendar">
        <div className="berth-clock-head">
          <span className="berth-clock-title">{formatMonthTitle(shown.year, shown.month)}</span>
          {current ? null : (
            <button type="button" className="berth-clock-today" onClick={() => setShown({ year: now.getFullYear(), month: now.getMonth() })}>
              Aujourd&apos;hui
            </button>
          )}
          <button ref={previous} type="button" className="berth-clock-nav" aria-label="Mois précédent" onClick={() => move(-1)}>
            <svg
              aria-hidden="true"
              width="16"
              height="16"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="2"
              strokeLinecap="round"
              strokeLinejoin="round"
            >
              <path d="M15 6l-6 6 6 6" />
            </svg>
          </button>
          <button type="button" className="berth-clock-nav" aria-label="Mois suivant" onClick={() => move(1)}>
            <svg
              aria-hidden="true"
              width="16"
              height="16"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="2"
              strokeLinecap="round"
              strokeLinejoin="round"
            >
              <path d="M9 6l6 6-6 6" />
            </svg>
          </button>
        </div>
        <div className="berth-clock-grid">
          <span aria-hidden="true" />
          {INITIALS.map((initial, index) => (
            <span key={index} className="berth-clock-initial" aria-hidden="true">
              {initial}
            </span>
          ))}
          {monthWeeks(shown.year, shown.month).map((row, rowIndex) => [
            <span key={`w${row.week}`} className="berth-clock-weeknum" aria-hidden="true">
              {row.week}
            </span>,
            ...row.days.map(({ date, inMonth }) => {
              const today = sameDay(date, now);
              return (
                <span
                  key={date.getTime()}
                  className={`berth-clock-day${inMonth ? "" : " berth-clock-out"}${today ? " berth-clock-current" : ""}`}
                  aria-current={today ? "date" : undefined}
                  style={{ "--row": rowIndex } as CSSProperties}
                >
                  {date.getDate()}
                </span>
              );
            }),
          ])}
        </div>
      </div>
    </div>
  );
}
