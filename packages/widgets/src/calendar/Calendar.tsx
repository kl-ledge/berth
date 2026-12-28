import type { CSSProperties } from "react";
import type { WidgetProps } from "../types";
import { Tile } from "../Tile";
import { isoWeek, monthGrid } from "./month";

const capitalize = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);
const WEEKDAY = new Intl.DateTimeFormat("fr-FR", { weekday: "long" });
const MONTH = new Intl.DateTimeFormat("fr-FR", { month: "long" });
const INITIALS = ["L", "M", "M", "J", "V", "S", "D"];

const gridStyle = (fontSize: number): CSSProperties => ({
  display: "grid",
  gridTemplateColumns: "repeat(7, minmax(0, 1fr))",
  gap: 1,
  textAlign: "center",
  fontSize,
  fontVariantNumeric: "tabular-nums",
});

/** The weekday initials and the day cells; today is a coral pill. */
function MonthGrid({ now, cell, fontSize }: { now: Date; cell: number; fontSize: number }) {
  const { cells, today } = monthGrid(now);
  return (
    <div style={gridStyle(fontSize)}>
      {INITIALS.map((initial, index) => (
        <span key={index} style={{ color: "var(--at-ink2)" }}>
          {initial}
        </span>
      ))}
      {cells.map((day, index) =>
        day === null ? (
          <span key={index} />
        ) : (
          <span
            key={index}
            className={day === today ? "berth-filled" : undefined}
            aria-current={day === today ? "date" : undefined}
            style={{
              height: cell,
              lineHeight: `${cell}px`,
              borderRadius: cell / 2 + 1,
              background: day === today ? "var(--at-coral)" : "transparent",
              color: day === today ? "var(--at-coral-ink)" : "var(--at-ink)",
              fontWeight: day === today ? 600 : 400,
            }}
          >
            {day}
          </span>
        ),
      )}
    </div>
  );
}

const weekLabel = (now: Date) => `semaine ${isoWeek(now)}`;

/**
 * The calendar widget: today's date when small, the current month with its
 * week number when wide, and the same month on a large grid when large.
 * Today follows `now`, so it rolls over at midnight with the clock.
 * @param props - Tile size and the current time.
 */
export function Calendar({ size, now }: WidgetProps<null>) {
  const month = capitalize(MONTH.format(now));
  if (size === "small") {
    return (
      <Tile size={size}>
        <div style={{ color: "var(--at-coral)", fontWeight: 600, fontSize: 12, letterSpacing: "0.06em" }}>{WEEKDAY.format(now).toUpperCase()}</div>
        <div style={{ fontSize: 72, lineHeight: "76px", fontWeight: 600, letterSpacing: "-0.03em" }}>{now.getDate()}</div>
        <div style={{ fontSize: 12, color: "var(--at-ink2)" }}>{MONTH.format(now)}</div>
      </Tile>
    );
  }
  if (size === "wide") {
    return (
      <Tile size={size} padding="12px 14px">
        <div className="berth-fill" style={{ display: "flex", gap: 14 }}>
          <div style={{ display: "flex", flexDirection: "column", justifyContent: "space-between", width: 84 }}>
            <div style={{ fontWeight: 600 }}>{month}</div>
            <div style={{ fontSize: 12, color: "var(--at-ink2)" }}>{weekLabel(now)}</div>
          </div>
          <div style={{ flexGrow: 1 }}>
            <MonthGrid now={now} cell={17} fontSize={11} />
          </div>
        </div>
      </Tile>
    );
  }
  return (
    <Tile size={size} padding="16px 14px 12px">
      <div className="berth-fill" style={{ display: "flex", flexDirection: "column", justifyContent: "space-between" }}>
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "baseline" }}>
          <div style={{ fontSize: 18, lineHeight: "24px", fontWeight: 600 }}>{month}</div>
          <div style={{ fontSize: 12, color: "var(--at-ink2)" }}>{weekLabel(now)}</div>
        </div>
        <MonthGrid now={now} cell={36} fontSize={13} />
      </div>
    </Tile>
  );
}
