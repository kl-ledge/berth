/**
 * Runtime checks that a value received over IPC has the shape of the
 * {@link Snapshot} mirrored in `./snapshot`.
 */

import type {
  BarView,
  Brightness,
  Day,
  DockItemView,
  DockView,
  Forecast,
  MediaState,
  MonitorBrightness,
  NetworkView,
  OutputView,
  SearchView,
  SettingsView,
  Snapshot,
  StatusView,
  TileView,
  TrayIcon,
  WeatherView,
  WindowsView,
} from "./snapshot";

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
    value.kind.length > 0 &&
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
    typeof value.fullscreenHidesBar === "boolean" &&
    typeof value.dockPct === "number" &&
    typeof value.dockGap === "number" &&
    typeof value.dockMagnify === "boolean" &&
    typeof value.searchHotkey === "boolean" &&
    typeof value.windowGap === "number"
  );
}

const HOTKEY_STATES: readonly string[] = ["active", "taken", "off"];

function isSearch(value: unknown): value is SearchView {
  return (
    isRecord(value) && typeof value.hotkey === "string" && HOTKEY_STATES.includes(value.hotkey)
  );
}

const PLACE_KEYS: readonly string[] = [
  "leftHalf",
  "rightHalf",
  "fill",
  "center",
  "topLeft",
  "topRight",
  "bottomLeft",
  "bottomRight",
  "firstThird",
  "middleThird",
  "lastThird",
  "firstTwoThirds",
  "lastTwoThirds",
];

function isWindows(value: unknown): value is WindowsView {
  return (
    isRecord(value) &&
    Array.isArray(value.taken) &&
    value.taken.every((key) => typeof key === "string" && PLACE_KEYS.includes(key))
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
        typeof value.battery.charging === "boolean")) &&
    Array.isArray(value.outputs) &&
    value.outputs.every(isOutput) &&
    (value.bluetooth === "absent" || value.bluetooth === "on" || value.bluetooth === "off") &&
    isNullableBoolean(value.darkMode) &&
    isNullableBoolean(value.dnd)
  );
}

const isNullableBoolean = (value: unknown) => value === null || typeof value === "boolean";

function isOutput(value: unknown): value is OutputView {
  return (
    isRecord(value) &&
    typeof value.id === "string" &&
    typeof value.name === "string" &&
    typeof value.current === "boolean"
  );
}

function isBrightness(value: unknown): value is Brightness {
  if (!isRecord(value)) return false;
  switch (value.kind) {
    case "reading":
    case "unsupported":
      return true;
    case "level":
      return typeof value.percent === "number";
    default:
      return false;
  }
}

function isMonitorBrightness(value: unknown): value is MonitorBrightness {
  return isRecord(value) && typeof value.monitor === "string" && isBrightness(value.brightness);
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
    isStatus(value.status) &&
    Array.isArray(value.brightness) &&
    value.brightness.every(isMonitorBrightness)
  );
}

function isDockItem(value: unknown): value is DockItemView {
  if (!isRecord(value)) return false;
  switch (value.kind) {
    case "app":
      return (
        typeof value.key === "string" &&
        typeof value.name === "string" &&
        isNullableString(value.iconId) &&
        typeof value.pinned === "boolean" &&
        typeof value.running === "boolean" &&
        typeof value.active === "boolean" &&
        typeof value.separatorAfter === "boolean"
      );
    case "separator":
      return typeof value.removable === "boolean" && isNullableString(value.after);
    default:
      return false;
  }
}

function isDock(value: unknown): value is DockView {
  return (
    isRecord(value) &&
    Array.isArray(value.items) &&
    value.items.every(isDockItem) &&
    typeof value.pct === "number" &&
    typeof value.gap === "number" &&
    typeof value.magnify === "boolean"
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
    isDock(value.dock) &&
    isSearch(value.search) &&
    isWindows(value.windows) &&
    isRecord(value.widgets) &&
    !Array.isArray(value.widgets) &&
    typeof value.appVersion === "string"
  );
}
