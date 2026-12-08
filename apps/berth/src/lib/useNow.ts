import { useEffect, useState } from "react";

/**
 * The current time, refreshed at every exact minute.
 * @returns A date that changes on the minute boundary.
 */
export function useNow(): Date {
  const [now, setNow] = useState(() => new Date());
  useEffect(() => {
    let timer: ReturnType<typeof setTimeout>;
    const schedule = () => {
      const current = new Date();
      setNow(current);
      timer = setTimeout(schedule, 60_000 - (current.getSeconds() * 1000 + current.getMilliseconds()));
    };
    const first = new Date();
    timer = setTimeout(schedule, 60_000 - (first.getSeconds() * 1000 + first.getMilliseconds()));
    return () => clearTimeout(timer);
  }, []);
  return now;
}
