import type { CSSProperties } from "react";
import type { WidgetProps } from "../types";
import { Tile } from "../Tile";
import { handAngles } from "./hands";

const pad = (n: number) => String(n).padStart(2, "0");
const capitalize = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);
const WEEKDAY = new Intl.DateTimeFormat("fr-FR", { weekday: "long" });
const DAY_MONTH = new Intl.DateTimeFormat("fr-FR", { day: "numeric", month: "long" });

/** The analogue dial: ring, four ticks, two hands and a coral pivot. */
function Dial({ now, px }: { now: Date; px: number }) {
  const { hour, minute } = handAngles(now);
  return (
    <svg
      role="img"
      aria-label={`${now.getHours()} h ${pad(now.getMinutes())}`}
      width={px}
      height={px}
      viewBox="0 0 100 100"
      style={{ flex: "none" }}
    >
      <circle cx="50" cy="50" r="46" fill="none" stroke="var(--at-line2)" strokeWidth="2" />
      <path
        d="M50 8v6M50 86v6M8 50h6M86 50h6"
        stroke="var(--at-ink2)"
        strokeWidth="2"
        strokeLinecap="round"
      />
      <line x1="50" y1="50" x2="50" y2="26" stroke="var(--at-ink)" strokeWidth="4" strokeLinecap="round" transform={`rotate(${hour} 50 50)`} />
      <line x1="50" y1="50" x2="50" y2="16" stroke="var(--at-ink)" strokeWidth="2.5" strokeLinecap="round" transform={`rotate(${minute} 50 50)`} />
      <circle cx="50" cy="50" r="3.5" fill="var(--at-coral)" />
    </svg>
  );
}

const time = (now: Date) => `${pad(now.getHours())}:${pad(now.getMinutes())}`;

const digits: CSSProperties = {
  fontWeight: 600,
  letterSpacing: "-0.02em",
  fontVariantNumeric: "tabular-nums",
};

/**
 * The clock widget: dial only when small, dial and digits when wide,
 * a large dial with digits and full date when large.
 * @param props - Tile size and the current time.
 */
export function Clock({ size, now }: WidgetProps<null>) {
  if (size === "small") {
    return (
      <Tile size={size}>
        <div className="berth-fill berth-center">
          <Dial now={now} px={110} />
        </div>
      </Tile>
    );
  }
  if (size === "wide") {
    return (
      <Tile size={size} padding="14px 20px">
        <div className="berth-fill" style={{ display: "flex", alignItems: "center", gap: 22 }}>
          <Dial now={now} px={110} />
          <div style={{ display: "flex", flexDirection: "column", justifyContent: "space-between", height: 110 }}>
            <div style={{ color: "var(--at-coral)", fontWeight: 600, fontSize: 12 }}>
              {capitalize(WEEKDAY.format(now))}
            </div>
            <div style={{ ...digits, fontSize: 44, lineHeight: "46px" }}>{time(now)}</div>
            <div style={{ fontSize: 12, color: "var(--at-ink2)" }}>{DAY_MONTH.format(now)}</div>
          </div>
        </div>
      </Tile>
    );
  }
  return (
    <Tile size={size} padding="20px 14px 16px">
      <div
        className="berth-fill"
        style={{ display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "space-between" }}
      >
        <Dial now={now} px={196} />
        <div style={{ textAlign: "center" }}>
          <div style={{ ...digits, fontSize: 32, lineHeight: "36px" }}>{time(now)}</div>
          <div style={{ fontSize: 12, color: "var(--at-ink2)" }}>{`${WEEKDAY.format(now)} ${DAY_MONTH.format(now)}`}</div>
        </div>
      </div>
    </Tile>
  );
}
