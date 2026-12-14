import { useEffect, useState } from "react";

/** How often {@link useNow} refreshes: on every exact minute, or on every exact second. */
export type NowCadence = "minute" | "second";

const PERIOD: Record<NowCadence, number> = { minute: 60_000, second: 1_000 };

/**
 * The current time, refreshed on the exact boundary of the cadence.
 * @param cadence - `"minute"` (the default) or `"second"`.
 * @returns A date that changes on each minute, or each second, boundary.
 */
export function useNow(cadence: NowCadence = "minute"): Date {
  const [now, setNow] = useState(() => new Date());
  useEffect(() => {
    const period = PERIOD[cadence];
    let timer: ReturnType<typeof setTimeout>;
    const delay = (current: Date) => period - ((current.getSeconds() * 1000 + current.getMilliseconds()) % period);
    const schedule = () => {
      const current = new Date();
      setNow(current);
      timer = setTimeout(schedule, delay(current));
    };
    timer = setTimeout(schedule, delay(new Date()));
    return () => clearTimeout(timer);
  }, [cadence]);
  return now;
}
