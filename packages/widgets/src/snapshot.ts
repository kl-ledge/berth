/**
 * TypeScript mirror of the snapshot the Rust core publishes
 * (`crates/berth-core/src/snapshot.rs`). Keep it in step with the
 * blessed fixture `crates/berth-core/tests/fixtures/snapshot.json`.
 */

/** The kinds of widget a tile can show. */
export type WidgetKind = "clock" | "weather" | "music" | "calendar";

/** The three tile sizes: 1 cell, 2 × 1 cells, 2 × 2 cells. */
export type WidgetSize = "small" | "wide" | "large";

/** How tiles are painted. */
export type Surface = "opaque" | "translucent" | "liquid";

/** The place weather is looked up for. */
export interface Place {
  name: string;
  region: string;
  latitude: number;
  longitude: number;
}

/** The persisted settings the views may show. */
export interface SettingsView {
  surface: Surface;
  /** Widget scale in percent, within 75..150. */
  widgetPct: number;
  locked: boolean;
  autostart: boolean;
  place: Place | null;
}

/** One placed widget instance. */
export interface TileView {
  id: number;
  kind: WidgetKind;
  size: WidgetSize;
  /** Sizes this tile can take right now without moving anything. */
  canGrow: WidgetSize[];
}

/** The kind of sky a forecast shows, one pictogram each. */
export type Sky =
  | "clear"
  | "partlyCloudy"
  | "cloudy"
  | "fog"
  | "drizzle"
  | "rain"
  | "snow"
  | "showers"
  | "thunder";

/** One of the days after today; temperatures in whole degrees Celsius. */
export interface Day {
  /** Day of the week, 0 = Monday. */
  weekday: number;
  min: number;
  max: number;
  sky: Sky;
}

/** The weather now, today's range and up to five following days. */
export interface Forecast {
  /** Current temperature in whole degrees Celsius. */
  temperature: number;
  sky: Sky;
  todayMin: number;
  todayMax: number;
  days: Day[];
  /** When the forecast was received, in milliseconds since the Unix epoch. */
  fetchedAtMs: number;
}

/**
 * What the weather widget shows: no place chosen, the first forecast on its
 * way, a forecast (`stale` once a refresh failed), or nothing could be fetched.
 */
export type WeatherView =
  | { state: "unset" }
  | { state: "loading"; place: string }
  | { state: "ready"; place: string; forecast: Forecast; stale: boolean }
  | { state: "unavailable"; place: string };

/** What the system media session is playing. */
export interface MediaState {
  title: string;
  artist: string;
  playing: boolean;
  positionMs: number;
  durationMs: number;
  /**
   * Fingerprint of the cover, `null` without one. The cover itself is fetched
   * once per id with the `media_art` command, never carried in the snapshot.
   */
  artId: string | null;
}

/** Everything a view renders from. */
export interface Snapshot {
  settings: SettingsView;
  tiles: TileView[];
  weather: WeatherView;
  media: MediaState | null;
  appVersion: string;
}

const KINDS: readonly string[] = ["clock", "weather", "music", "calendar"];
const SIZES: readonly string[] = ["small", "wide", "large"];
const SURFACES: readonly string[] = ["opaque", "translucent", "liquid"];
const SKIES: readonly string[] = [
  "clear",
  "partlyCloudy",
  "cloudy",
  "fog",
  "drizzle",
  "rain",
  "snow",
  "showers",
  "thunder",
];

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function isTile(value: unknown): value is TileView {
  return (
    isRecord(value) &&
    typeof value.id === "number" &&
    typeof value.kind === "string" &&
    KINDS.includes(value.kind) &&
    typeof value.size === "string" &&
    SIZES.includes(value.size) &&
    Array.isArray(value.canGrow) &&
    value.canGrow.every((s) => typeof s === "string" && SIZES.includes(s))
  );
}

function isSettings(value: unknown): value is SettingsView {
  return (
    isRecord(value) &&
    typeof value.surface === "string" &&
    SURFACES.includes(value.surface) &&
    typeof value.widgetPct === "number" &&
    typeof value.locked === "boolean" &&
    typeof value.autostart === "boolean" &&
    (value.place === null || isRecord(value.place))
  );
}

const isSky = (value: unknown) => typeof value === "string" && SKIES.includes(value);

function isDay(value: unknown): value is Day {
  return (
    isRecord(value) &&
    typeof value.weekday === "number" &&
    typeof value.min === "number" &&
    typeof value.max === "number" &&
    isSky(value.sky)
  );
}

function isForecast(value: unknown): value is Forecast {
  return (
    isRecord(value) &&
    typeof value.temperature === "number" &&
    isSky(value.sky) &&
    typeof value.todayMin === "number" &&
    typeof value.todayMax === "number" &&
    Array.isArray(value.days) &&
    value.days.every(isDay) &&
    typeof value.fetchedAtMs === "number"
  );
}

function isWeather(value: unknown): value is WeatherView {
  if (!isRecord(value)) return false;
  switch (value.state) {
    case "unset":
      return true;
    case "loading":
    case "unavailable":
      return typeof value.place === "string";
    case "ready":
      return typeof value.place === "string" && typeof value.stale === "boolean" && isForecast(value.forecast);
    default:
      return false;
  }
}

function isMedia(value: unknown): value is MediaState {
  return (
    isRecord(value) &&
    typeof value.title === "string" &&
    typeof value.artist === "string" &&
    typeof value.playing === "boolean" &&
    typeof value.positionMs === "number" &&
    typeof value.durationMs === "number" &&
    (value.artId === null || typeof value.artId === "string")
  );
}

/**
 * Checks that a value coming over IPC has the shape of a {@link Snapshot}.
 * @param value - Anything received from the Rust side.
 * @returns Whether `value` can be used as a snapshot.
 */
export function isSnapshot(value: unknown): value is Snapshot {
  return (
    isRecord(value) &&
    isSettings(value.settings) &&
    Array.isArray(value.tiles) &&
    value.tiles.every(isTile) &&
    isWeather(value.weather) &&
    (value.media === null || isMedia(value.media)) &&
    typeof value.appVersion === "string"
  );
}
