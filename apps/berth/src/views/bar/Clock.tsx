import { useRef, type KeyboardEvent, type MouseEvent } from "react";
import { createPortal } from "react-dom";
import { useNow } from "../../lib/useNow";
import { ClockPanel, type ClockClosedBy } from "./clock/ClockPanel";
import type { OpenMenuState } from "./useOpenMenu";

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

/** Room between the bar's bottom edge and the panel, at any scale, from the mockup. */
const PANEL_GAP = 6;
/** The bar's height at 100 %. */
const BAR_HEIGHT = 32;

/** What a {@link Clock} needs. */
export interface ClockProps {
  /** The bar scale in percent, which places the panel under the bar. */
  pct: number;
  /** The bar's open menu; the clock panel is one of them. */
  menus: OpenMenuState;
}

/**
 * The date in the second ink and the time in tabular digits, refreshed on the minute: one
 * button that opens the clock panel, like a menu of the bar (↓ too). The panel is drawn
 * outside the bar's zoom, so its size does not follow the bar scale.
 * @param props - See {@link ClockProps}.
 * @returns The clock of the bar and, when open, its panel.
 */
export function Clock({ pct, menus }: ClockProps) {
  const now = useNow();
  const { open, show, close } = menus;
  const button = useRef<HTMLButtonElement>(null);
  const panelOpen = open?.menu === "clock";
  const stamp = `${now.getFullYear()}-${two(now.getMonth() + 1)}-${two(now.getDate())}T${two(now.getHours())}:${two(now.getMinutes())}`;

  const toggle = (event: MouseEvent) => {
    if (panelOpen) close();
    // A click from the keyboard (Enter, Space) has no pointer position: detail 0.
    else show("clock", event.detail === 0);
  };
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key !== "ArrowDown") return;
    event.preventDefault();
    show("clock", true);
  };
  const onClose = (by: ClockClosedBy) => {
    close();
    if (by === "escape") button.current?.focus();
  };

  return (
    <>
      <button
        ref={button}
        type="button"
        className="bb berth-bar-clock"
        aria-haspopup="dialog"
        aria-expanded={panelOpen}
        onClick={toggle}
        onKeyDown={onKeyDown}
      >
        <time dateTime={stamp}>
          <span className="berth-bar-date">{formatBarDate(now)}</span>
          <span className="berth-bar-time">{formatBarTime(now)}</span>
        </time>
      </button>
      {panelOpen
        ? createPortal(
            <ClockPanel top={Math.round((BAR_HEIGHT * pct) / 100) + PANEL_GAP} focusFirst={open.focusFirst} onClose={onClose} />,
            document.body,
          )
        : null}
    </>
  );
}
