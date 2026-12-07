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
  /** Top bar scale in percent, within 75..150. */
  barPct: number;
  /** Whether a fullscreen window hides the bar on its monitor. */
  fullscreenHidesBar: boolean;
}

/** The application in front, as the bar names it. */
export interface ActiveApp {
  name: string;
  /** Identifier of the rendered icon, `null` until one exists. */
  iconId: string | null;
}

/** One icon of the notification area. */
export interface TrayIcon {
  /** Stable identity, also what `pin_tray` takes. */
  key: string;
  /** The application's tooltip as it sent it, possibly over several lines. */
  tip: string;
  /** The name to show: the tooltip's first line, else the application's name; may be empty. */
  name: string;
  /** Identifier of the rendered image, `null` until one exists. */
  imageId: string | null;
}

/** The notification area icons split for display. */
export interface TrayView {
  /** Shown in the bar, in the user's order. */
  pinned: TrayIcon[];
  /** Kept in the overflow, in arrival order. */
  hidden: TrayIcon[];
}

/** Network connectivity. */
export type NetworkView =
  | { kind: "wired" }
  | { kind: "wifi"; bars: number }
  | { kind: "offline" }
  | { kind: "unknown" };

/** The bar's status readouts; absent hardware is `null`. */
export interface StatusView {
  volume: { percent: number; muted: boolean } | null;
  network: NetworkView;
  battery: { percent: number; charging: boolean } | null;
}

/** What the top bar shows. */
export interface BarView {
  /** The application in front; `null` means the desktop. */
  app: ActiveApp | null;
  tray: TrayView;
  status: StatusView;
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
  bar: BarView;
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
    (value.place === null || isRecord(value.place)) &&
    typeof value.barPct === "number" &&
    typeof value.fullscreenHidesBar === "boolean"
  );
}

const isNullableString = (value: unknown) => value === null || typeof value === "string";

function isTrayIcon(value: unknown): value is TrayIcon {
  return (
    isRecord(value) &&
    typeof value.key === "string" &&
    typeof value.tip === "string" &&
    isNullableString(value.imageId)
  );
}

function isNetwork(value: unknown): value is NetworkView {
  if (!isRecord(value)) return false;
  switch (value.kind) {
    case "wired":
    case "offline":
    case "unknown":
      return true;
    case "wifi":
      return typeof value.bars === "number";
    default:
      return false;
  }
}

function isStatus(value: unknown): value is StatusView {
  return (
    isRecord(value) &&
    (value.volume === null ||
      (isRecord(value.volume) && typeof value.volume.percent === "number" && typeof value.volume.muted === "boolean")) &&
    isNetwork(value.network) &&
    (value.battery === null ||
      (isRecord(value.battery) &&
        typeof value.battery.percent === "number" &&
        typeof value.battery.charging === "boolean"))
  );
}

function isBar(value: unknown): value is BarView {
  return (
    isRecord(value) &&
    (value.app === null ||
      (isRecord(value.app) && typeof value.app.name === "string" && isNullableString(value.app.iconId))) &&
    isRecord(value.tray) &&
    Array.isArray(value.tray.pinned) &&
    value.tray.pinned.every(isTrayIcon) &&
    Array.isArray(value.tray.hidden) &&
    value.tray.hidden.every(isTrayIcon) &&
    isStatus(value.status)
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
    isBar(value.bar) &&
    typeof value.appVersion === "string"
  );
}
