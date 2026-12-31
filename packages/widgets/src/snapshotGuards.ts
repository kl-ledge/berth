/**
 * Runtime checks that a value received over IPC has the shape of the
 * {@link Snapshot} mirrored in `./snapshot`.
 */

import { isBar } from "./barGuards";
import { isExternalWidget } from "./externalGuards";
import { isNullableString, isRecord } from "./guardBasics";
import { isTileSize } from "./sizes";
import type {
  AccentPair,
  AccentView,
  Day,
  DockItemView,
  DockView,
  Forecast,
  MediaState,
  ScreenDock,
  SearchView,
  SettingsView,
  Snapshot,
  SnapshotAppearance,
  SystemAccent,
  TileView,
  UpdateView,
  WeatherView,
} from "./snapshot";

const ACCENTS: readonly string[] = ["coral", "amber", "sage", "blue", "lavender", "windows", "custom"];
const HEX = /^#[0-9a-f]{6}$/i;

function isAccentPair(value: unknown): value is AccentPair {
  return (
    isRecord(value) &&
    typeof value.accent === "string" &&
    HEX.test(value.accent) &&
    typeof value.ink === "string" &&
    HEX.test(value.ink) &&
    typeof value.hover === "string" &&
    HEX.test(value.hover) &&
    typeof value.adjusted === "boolean"
  );
}

function isAccentView(value: unknown): value is AccentView {
  return isRecord(value) && isAccentPair(value.light) && isAccentPair(value.dark);
}

function isSystemAccent(value: unknown): value is SystemAccent {
  return isRecord(value) && typeof value.light === "string" && HEX.test(value.light) && typeof value.dark === "string" && HEX.test(value.dark);
}

function isAppearance(value: unknown): value is SnapshotAppearance {
  return isRecord(value) && isAccentView(value.accent) && (value.systemAccent === null || isSystemAccent(value.systemAccent));
}

const MOTIONS: readonly string[] = ["system", "reduced", "none"];
const DOCK_HIDES: readonly string[] = ["maximized", "touching", "always"];
const SURFACES: readonly string[] = ["opaque", "translucent"];
const SKIES: readonly string[] = ["clear", "partlyCloudy", "cloudy", "fog", "drizzle", "rain", "snow", "showers", "thunder"];

function isTile(value: unknown): value is TileView {
  return (
    isRecord(value) &&
    typeof value.id === "number" &&
    typeof value.kind === "string" &&
    value.kind.length > 0 &&
    isTileSize(value.size) &&
    Array.isArray(value.sizes) &&
    value.sizes.every(isTileSize) &&
    Array.isArray(value.canGrow) &&
    value.canGrow.every(isTileSize) &&
    typeof value.resizable === "boolean"
  );
}

function isWorn(value: unknown): value is Record<string, unknown> {
  return isRecord(value) && ["topbar", "widgets", "dock", "windows"].every((part) => typeof value[part] === "number");
}

function isTransparency(value: unknown): boolean {
  return isWorn(value) && (value.mode === "together" || value.mode === "separate") && typeof value.all === "number";
}

function isBareParts(value: unknown): boolean {
  return isRecord(value) && typeof value.topbar === "boolean" && typeof value.widgets === "boolean" && typeof value.dock === "boolean";
}

function isSettings(value: unknown): value is SettingsView {
  return (
    isRecord(value) &&
    typeof value.surface === "string" &&
    SURFACES.includes(value.surface) &&
    (value.theme === "auto" || value.theme === "light" || value.theme === "dark") &&
    typeof value.accent === "string" &&
    ACCENTS.includes(value.accent) &&
    typeof value.accentCustom === "string" &&
    HEX.test(value.accentCustom) &&
    isTransparency(value.transparency) &&
    isWorn(value.worn) &&
    typeof value.glassPct === "number" &&
    isBareParts(value.bare) &&
    typeof value.motion === "string" &&
    MOTIONS.includes(value.motion) &&
    typeof value.widgetPct === "number" &&
    typeof value.locked === "boolean" &&
    typeof value.autostart === "boolean" &&
    (value.place === null || isRecord(value.place)) &&
    typeof value.barPct === "number" &&
    typeof value.fullscreenHidesBar === "boolean" &&
    typeof value.dockPct === "number" &&
    typeof value.dockGap === "number" &&
    typeof value.dockMagnify === "boolean" &&
    (value.dockScreens === "primary" || value.dockScreens === "all") &&
    (value.dockApps === "all" || value.dockApps === "screen") &&
    typeof value.dockHide === "string" &&
    DOCK_HIDES.includes(value.dockHide) &&
    typeof value.searchHotkey === "boolean" &&
    typeof value.windowGap === "number" &&
    isAircraftSettings(value.aircraft) &&
    isLolSettings(value.lol) &&
    isMercedesSettings(value.mercedes) &&
    Array.isArray(value.barWidgets) &&
    value.barWidgets.every((kind) => typeof kind === "string") &&
    isFileManager(value.fileManager) &&
    typeof value.filesInDock === "boolean"
  );
}

function isFileManager(value: unknown): boolean {
  if (!isRecord(value)) return false;
  switch (value.kind) {
    case "explorer":
      return true;
    case "totalCommander":
    case "hold":
      return typeof value.exe === "string";
    case "custom":
      return (
        typeof value.name === "string" && typeof value.exe === "string" && typeof value.openArgs === "string" && typeof value.revealArgs === "string"
      );
    default:
      return false;
  }
}

const isCoords = (value: unknown) => isRecord(value) && typeof value.latitude === "number" && typeof value.longitude === "number";

function isAircraftSettings(value: unknown): boolean {
  return (
    isRecord(value) &&
    typeof value.followWeather === "boolean" &&
    (value.position === null || isCoords(value.position)) &&
    typeof value.radiusKm === "number" &&
    typeof value.hasKey === "boolean"
  );
}

const LOL_QUEUES: readonly string[] = ["solo", "flex"];

function isLolSettings(value: unknown): boolean {
  return isRecord(value) && typeof value.queue === "string" && LOL_QUEUES.includes(value.queue);
}

const MERCEDES_SESSIONS: readonly string[] = ["none", "active", "refused"];

const isCarChoice = (value: unknown) => isRecord(value) && typeof value.fin === "string" && typeof value.name === "string";

function isMercedesSettings(value: unknown): boolean {
  return (
    isRecord(value) &&
    (value.email === null || typeof value.email === "string") &&
    Array.isArray(value.cars) &&
    value.cars.every(isCarChoice) &&
    (value.car === null || typeof value.car === "string") &&
    typeof value.session === "string" &&
    MERCEDES_SESSIONS.includes(value.session)
  );
}

const HOTKEY_STATES: readonly string[] = ["active", "taken", "off"];

function isSearch(value: unknown): value is SearchView {
  return isRecord(value) && typeof value.hotkey === "string" && HOTKEY_STATES.includes(value.hotkey);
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
        typeof value.separatorAfter === "boolean" &&
        typeof value.files === "boolean" &&
        typeof value.attention === "boolean" &&
        typeof value.prompt === "boolean"
      );
    case "separator":
      return typeof value.removable === "boolean" && isNullableString(value.after);
    default:
      return false;
  }
}

function isScreenDock(value: unknown): value is ScreenDock {
  return isRecord(value) && typeof value.monitor === "string" && Array.isArray(value.items) && value.items.every(isDockItem);
}

function isDock(value: unknown): value is DockView {
  return (
    isRecord(value) &&
    Array.isArray(value.items) &&
    value.items.every(isDockItem) &&
    Array.isArray(value.screens) &&
    value.screens.every(isScreenDock) &&
    typeof value.pct === "number" &&
    typeof value.gap === "number" &&
    typeof value.magnify === "boolean"
  );
}

const isSky = (value: unknown) => typeof value === "string" && SKIES.includes(value);

function isDay(value: unknown): value is Day {
  return isRecord(value) && typeof value.weekday === "number" && typeof value.min === "number" && typeof value.max === "number" && isSky(value.sky);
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

function isUpdate(value: unknown): value is UpdateView {
  if (!isRecord(value)) return false;
  switch (value.state) {
    case "idle":
    case "checking":
    case "upToDate":
    case "failed":
      return true;
    case "downloading":
    case "ready":
      return typeof value.version === "string";
    default:
      return false;
  }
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
    isAppearance(value.appearance) &&
    Array.isArray(value.tiles) &&
    value.tiles.every(isTile) &&
    isWeather(value.weather) &&
    (value.media === null || isMedia(value.media)) &&
    isBar(value.bar) &&
    isDock(value.dock) &&
    isSearch(value.search) &&
    isRecord(value.widgets) &&
    !Array.isArray(value.widgets) &&
    Array.isArray(value.external) &&
    value.external.every(isExternalWidget) &&
    typeof value.appVersion === "string" &&
    isUpdate(value.update) &&
    (value.whatsNew === null || typeof value.whatsNew === "string")
  );
}
