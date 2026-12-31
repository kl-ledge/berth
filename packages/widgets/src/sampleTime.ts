/**
 * An instant before `now`, for a widget's sample.
 * @param now - The current time.
 * @param minutes - How many minutes before.
 * @returns The instant.
 */
export function minutesBefore(now: Date, minutes: number): Date {
  return new Date(now.getTime() - minutes * 60_000);
}
