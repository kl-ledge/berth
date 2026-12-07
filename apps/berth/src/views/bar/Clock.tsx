import { useNow } from "../../lib/useNow";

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

/**
 * The date in the second ink and the time in tabular digits, refreshed on the minute.
 * @returns The clock of the bar.
 */
export function Clock() {
  const now = useNow();
  const stamp = `${now.getFullYear()}-${two(now.getMonth() + 1)}-${two(now.getDate())}T${two(now.getHours())}:${two(now.getMinutes())}`;
  return (
    <time className="bb berth-bar-clock" dateTime={stamp}>
      <span className="berth-bar-date">{formatBarDate(now)}</span>
      <span className="berth-bar-time">{formatBarTime(now)}</span>
    </time>
  );
}
