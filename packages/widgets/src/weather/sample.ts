import type { Day, WeatherView } from "../snapshot";

const DAYS: readonly Omit<Day, "weekday">[] = [
  { min: 6, max: 11, sky: "rain" },
  { min: 4, max: 9, sky: "cloudy" },
  { min: 5, max: 10, sky: "showers" },
  { min: 7, max: 13, sky: "clear" },
  { min: 8, max: 14, sky: "fog" },
];

/**
 * Made-up weather in Paris, for the gallery's preview.
 * @param now - The current time: the five days follow it.
 * @returns A ready view.
 */
export function weatherSample(now: Date): WeatherView {
  // `getDay` counts from Sunday and `weekday` from Monday: today's number is already tomorrow's.
  const days = DAYS.map((day, i) => ({ ...day, weekday: (now.getDay() + i) % 7 }));
  return {
    state: "ready",
    place: "Paris",
    forecast: { temperature: 12, sky: "partlyCloudy", todayMin: 7, todayMax: 13, days, fetchedAtMs: now.getTime() },
    stale: false,
  };
}
