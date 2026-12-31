/**
 * TypeScript mirror of the snapshot the Rust core publishes
 * (`crates/berth-core/src/snapshot.rs`). Keep it in step with the
 * blessed fixture `crates/berth-core/tests/fixtures/snapshot.json`.
 * The runtime check, `isSnapshot`, lives in `./snapshotGuards`.
 */

import type { TileSize } from "./sizes";

/** The id of a widget kind; the registry lists the ones the app can render. */
export type WidgetKind = string;

/** The three sizes a widget of Berth is drawn at: 1 cell, 2 × 1 cells, 2 × 2 cells. */
export type WidgetSize = "small" | "wide" | "large";

/** How Berth's windows are painted, derived by Rust from `worn.windows`: opaque at 0, translucent above. */
export type Surface = "opaque" | "translucent";

/** A part of Berth with a transparency of its own; `windows` is the menus and Berth's windows. */
export type SurfacePart = "topbar" | "widgets" | "dock" | "windows";

/** One « Transparence » slider: the common value, or a part's own. */
export type TransparencySlider = "all" | SurfacePart;

/** Whether one slider drives every part, or each part has its own. */
export type TransparencyMode = "together" | "separate";

/** The transparency each part wears, 0 (opaque) to 100 (no background), the mode applied. */
export type WornTransparency = Record<SurfacePart, number>;

/** The transparency as stored: both sets of values are kept, `mode` says which is worn. */
export type Transparency = { mode: TransparencyMode } & Record<TransparencySlider, number>;

/** The theme of Berth's windows: the system's, or always light or dark. */
export type ThemeChoice = "auto" | "light" | "dark";

/** How much Berth moves: as Windows says, reduced, or none. */
export type Motion = "system" | "reduced" | "none";

/** The accent Berth's windows wear: one of five presets, the Windows accent, or a free colour. */
export type AccentChoice = "coral" | "amber" | "sage" | "blue" | "lavender" | "windows" | "custom";

/** One theme's accent, as `#rrggbb` strings. */
export interface AccentPair {
  /** The accent itself. */
  accent: string;
  /** The ink to draw on the accent. */
  ink: string;
  /** The hover variant of the accent. */
  hover: string;
  /** Whether the colour was changed to stay legible on this theme. */
  adjusted: boolean;
}

/** The accent in both themes, resolved by Rust. */
export interface AccentView {
  light: AccentPair;
  dark: AccentPair;
}

/** The Windows accent as each theme would wear it, as `#rrggbb` strings. */
export interface SystemAccent {
  light: string;
  dark: string;
}

/** The colours the views wear, resolved from the settings. */
export interface SnapshotAppearance {
  accent: AccentView;
  /** The accent the « Windows » choice would give each theme, read from Windows whatever the choice; `null` when Windows gave no palette. */
  systemAccent: SystemAccent | null;
}

/** Which screens show a dock: the primary one alone, or every connected screen. */
export type DockScreens = "primary" | "all";

/**
 * Which open apps each screen's dock shows: all of them, or, on a secondary screen, those of
 * that screen (the primary screen's dock always shows all).
 */
export type DockApps = "all" | "screen";

/**
 * When the dock steps aside (« Masquer le dock »): before a maximized window, also before
 * the window in front when it touches the dock, or always; the pointer at the bottom of
 * the screen brings it back.
 */
export type DockHide = "maximized" | "touching" | "always";

/** The place weather is looked up for. */
export interface Place {
  name: string;
  region: string;
  latitude: number;
  longitude: number;
}

/** The persisted settings the views may show. */
export interface SettingsView {
  /** Derived from `worn.windows` (0 opaque, else translucent); never stored. */
  surface: Surface;
  theme: ThemeChoice;
  accent: AccentChoice;
  /** The free colour of the « Personnalisée » accent, as `#rrggbb`. */
  accentCustom: string;
  /** The « Transparence » sliders as stored, for the settings page. */
  transparency: Transparency;
  /** What each part wears: read this one to draw. */
  worn: WornTransparency;
  /** How much Berth moves. */
  motion: Motion;
  /** Widget scale in percent, within 75..150. */
  widgetPct: number;
  locked: boolean;
  autostart: boolean;
  place: Place | null;
  /** Top bar scale in percent, within 75..150. */
  barPct: number;
  /** Whether a fullscreen window hides the bar on its monitor. */
  fullscreenHidesBar: boolean;
  /** Dock scale in percent, within 75..150, by steps of 5. */
  dockPct: number;
  /** Gap between dock icons in pixels, within 4..24. */
  dockGap: number;
  /** Whether dock icons grow under the pointer. */
  dockMagnify: boolean;
  /** Which screens show a dock: the primary one, or every screen. */
  dockScreens: DockScreens;
  /** Which open apps each screen's dock shows. */
  dockApps: DockApps;
  /** When the dock steps aside. */
  dockHide: DockHide;
  /** Whether Berth registers its global search shortcut. */
  searchHotkey: boolean;
  /** Margin around windows placed by Berth in pixels, within 0..24. */
  windowGap: number;
  /** The aircraft widget's settings; the adsb.lol key itself never reaches the views. */
  aircraft: AircraftSettingsView;
  /** The League of Legends widget's settings. */
  lol: LolSettings;
  /** The Mercedes me account's settings; the VINs and tokens never reach the views. */
  mercedes: MercedesSettingsView;
  /** Widgets shown in the middle of the top bar, in bar order, independent of the tiles. */
  barWidgets: WidgetKind[];
  /** The file manager the Files slot and the search open folders and files with. */
  fileManager: FileManager;
  /** Whether the Files slot is shown in the dock. */
  filesInDock: boolean;
}

/** The file manager the user chose (mirror of the Rust `FileManager`). */
export type FileManager =
  | { kind: "explorer" }
  | { kind: "totalCommander"; exe: string }
  | { kind: "hold"; exe: string }
  | { kind: "custom"; name: string; exe: string; openArgs: string; revealArgs: string };

/** A point on the Earth, in degrees. */
export interface Coords {
  latitude: number;
  longitude: number;
}

/** The aircraft widget's settings (mirror of the Rust `AircraftSettingsView`). */
export interface AircraftSettingsView {
  /** Whether the weather place is searched around instead of `position`. */
  followWeather: boolean;
  /** The house, when entered; kept while the weather place is followed. */
  position: Coords | null;
  /** Radius in km, within 2..30. */
  radiusKm: number;
  /** Whether an adsb.lol key is set. */
  hasKey: boolean;
}

/** The ranked queue the League of Legends tile shows. */
export type LolQueue = "solo" | "flex";

/** The League of Legends widget's settings (mirror of the Rust `LolSettings`). */
export interface LolSettings {
  /** Which ranked queue the tile shows. */
  queue: LolQueue;
}

/** Where the Mercedes me sign-in stands. */
export type MercedesSession = "none" | "active" | "refused";

/** A car of the Mercedes me account the settings page offers. */
export interface MercedesCarChoice {
  /** The FIN identifying the car. */
  fin: string;
  /** A short model name for display. */
  name: string;
}

/** The Mercedes me widget's settings (mirror of the Rust `MercedesSettingsView`). */
export interface MercedesSettingsView {
  /** The account's e-mail address, once signed in. */
  email: string | null;
  /** The cars of the account. */
  cars: MercedesCarChoice[];
  /** The FIN of the chosen car. */
  car: string | null;
  /** Where the sign-in stands. */
  session: MercedesSession;
}

/** The application in front, as the bar names it. */
export interface ActiveApp {
  name: string;
  /** Identifier of the rendered icon, `null` until one exists. */
  iconId: string | null;
  /** Whether it is Windows' Start menu, or its search: a name only, no application to act on. */
  startMenu: boolean;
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
export type NetworkView = { kind: "wired" } | { kind: "wifi"; bars: number } | { kind: "offline" } | { kind: "unknown" };

/** One audio output the user can switch to. */
export interface OutputView {
  id: string;
  name: string;
  /** Whether it is the default output. */
  current: boolean;
}

/** A switch that may not exist on the machine. */
export type Toggle = "absent" | "on" | "off";

/** What is known of one monitor's brightness. */
export type Brightness = { kind: "reading" } | { kind: "unsupported" } | { kind: "level"; percent: number };

/** The brightness of one connected monitor. */
export interface MonitorBrightness {
  monitor: string;
  brightness: Brightness;
}

/** The battery, as the status area and the control center show it. */
export interface BatteryView {
  /** Charge, 0 to 100. */
  percent: number;
  /** Whether the charger is plugged in (the bar's bolt). */
  charging: boolean;
  /** Whether Windows says the battery charges; a plugged-in PC that limits its charge does not. */
  filling: boolean;
  /** Time left on battery in minutes, rounded to 5; `null` while Windows does not know it. */
  minutesLeft: number | null;
}

/** The status readouts; absent hardware is `null`, unknown settings too. */
export interface StatusView {
  volume: { percent: number; muted: boolean } | null;
  network: NetworkView;
  battery: BatteryView | null;
  /** Active audio outputs. */
  outputs: OutputView[];
  bluetooth: Toggle;
  /** Whether apps use the dark theme. */
  darkMode: boolean | null;
  /** Whether do-not-disturb is on; read only. */
  dnd: boolean | null;
}

/** What the top bar shows. */
export interface BarView {
  /** The application in front; `null` means the desktop. */
  app: ActiveApp | null;
  tray: TrayView;
  status: StatusView;
  /** One entry per connected monitor, in monitor order. */
  brightness: MonitorBrightness[];
  /** The open bar panel, so that its button shows pressed; `null` while none is. */
  panel: BarPanelView | null;
}

/**
 * What a bar panel shows: a menu of the bar's left side, the tray list, the control center,
 * the clock's panel, a bar widget's menu or the « Modifier la barre… » drawer.
 */
export type PanelTarget =
  | { kind: "berthMenu" }
  | { kind: "appMenu"; /** Position of the menu in the application's menu row. */ index: number }
  | { kind: "windowMenu" }
  | { kind: "help" }
  | { kind: "tray" }
  | { kind: "control" }
  | { kind: "clock" }
  | { kind: "barWidget"; /** The widget's kind. */ widget: WidgetKind }
  | { kind: "barEdit" };

/** The open bar panel. */
export interface BarPanelView {
  /** The monitor of the bar the panel hangs from. */
  monitor: string;
  /** What the panel shows. */
  target: PanelTarget;
}

/** Stable identity of a dock app, what the dock intents take. */
export type AppKey = string;

/**
 * One slot of the dock: an app (pinned, running or both) or a separator.
 * The separator that is not `removable` is the automatic one before the
 * running apps that are not pinned; it follows no app (`after` is `null`).
 */
export type DockItemView =
  | {
      kind: "app";
      /** Stable identity, what the dock intents take. */
      key: AppKey;
      /** Name shown to the user. */
      name: string;
      /** Identifier of the rendered icon, `null` until one exists. */
      iconId: string | null;
      /** Whether the app is pinned to the dock. */
      pinned: boolean;
      /** Whether the app has an open window. */
      running: boolean;
      /** Whether the app is in front. */
      active: boolean;
      /** Whether a user separator follows it. */
      separatorAfter: boolean;
      /** Whether this is the Files slot, which cannot be unpinned. */
      files: boolean;
      /** Whether a window of the app asks for attention. */
      attention: boolean;
      /** Whether this is the pending UAC prompt, not an app. */
      prompt: boolean;
    }
  | {
      kind: "separator";
      /** `false` for the automatic separator before unpinned running apps. */
      removable: boolean;
      /** The pinned app it follows; `null` for the automatic one. */
      after: AppKey | null;
    };

/** The slots of a secondary dock that shows only its own screen's open apps. */
export interface ScreenDock {
  /** Stable id of the dock's monitor. */
  monitor: string;
  /** Slots from left to right. */
  items: DockItemView[];
}

/** What the docks show and how. */
export interface DockView {
  /** Slots from left to right, every open app included: for any dock without an entry in `screens`. */
  items: DockItemView[];
  /** The docks that show only their own screen's open apps; empty when every dock shows them all. */
  screens: ScreenDock[];
  /** Dock scale in percent. */
  pct: number;
  /** Gap between icons in pixels. */
  gap: number;
  /** Whether icons grow under the pointer. */
  magnify: boolean;
}

/**
 * Whether the global search shortcut is registered: `active` works, `taken`
 * means another program holds it, `off` means disabled or not yet attempted.
 */
export type HotkeyState = "active" | "taken" | "off";

/** What the search settings page shows. */
export interface SearchView {
  /** Whether Alt+Space opens the search; General shows a caption when it is `taken`. */
  hotkey: HotkeyState;
}

/** One placed widget instance. */
export interface TileView {
  id: number;
  kind: WidgetKind;
  /** The size shown; the stored one may be larger than its screen. */
  size: TileSize;
  /** The sizes the pill and the menu offer, in their order. */
  sizes: TileSize[];
  /** Those of `sizes` this tile can take right now without moving anything. */
  canGrow: TileSize[];
  /** Whether the tile has a resize handle. */
  resizable: boolean;
}

/** The kind of sky a forecast shows, one pictogram each. */
export type Sky = "clear" | "partlyCloudy" | "cloudy" | "fog" | "drizzle" | "rain" | "snow" | "showers" | "thunder";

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

/**
 * Where Berth's own update stands: not checked yet, asking the release feed, nothing
 * newer, a newer version downloading, one ready to install, or the last try failed.
 */
export type UpdateView =
  | { state: "idle" }
  | { state: "checking" }
  | { state: "upToDate" }
  | { state: "downloading"; version: string }
  | { state: "ready"; version: string }
  | { state: "failed" };

/** One entry of a choice setting. */
export interface ChoiceOption {
  value: string;
  /** French label shown. */
  label: string;
}

/** One setting an installed widget declares: its type and default. */
export type ExternalSetting = {
  /** Key of the value. */
  id: string;
  /** French label shown in the settings. */
  label: string;
  /** Whether the tile's right click offers it too. */
  menu: boolean;
  /** A line that explains it. */
  help?: string;
  /** The values other settings must have for it to be shown; Rust applies it ({@link ExternalWidget.hidden}). */
  when?: Record<string, unknown>;
} & (
  | { type: "text"; default: string }
  /** With `slider`, `min` and `max` are there; `step` is 1 when absent, and a stored value may be between two. */
  | { type: "number"; default: number; min?: number; max?: number; slider?: boolean; step?: number; unit?: string }
  /** A day, as `YYYY-MM-DD`. */
  | { type: "date"; default: string }
  | { type: "toggle"; default: boolean }
  /** With `optionsFrom`, the options are the program's list of that name ({@link ExternalLive}): none here, and `default` is `null`. */
  | { type: "choice"; default: string | null; options: ChoiceOption[]; optionsFrom?: string }
  /** Its value is `"weather"`, an {@link ExternalPlace}, or `null` for none. Setting `null` keeps « none », even when the default is the weather's; with `optionsFrom`, it forgets the choice. */
  | { type: "place"; default: "weather" | null }
  /** A line of the program, by its name in {@link ExternalLive}. It has no value. */
  | { type: "info"; from: string }
  /** A key. Its value only says whether one is kept: `true` or `false`. */
  | { type: "secret"; optional?: boolean }
  /** An account the program signs in to. Its value only says whether it is signed in. */
  | { type: "account"; fields: AccountField[] }
);

/** What the person types to sign in to an account. */
export type AccountField = "email" | "username" | "password" | "code";

/** A place of a setting's own, as it is stored and as a widget receives it. Latitude in ±90, longitude in ±180, a name of 1 to 100 characters. */
export interface ExternalPlace {
  name: string;
  lat: number;
  lon: number;
}

/** The colour of a program's text, by what it means (mirror of the Rust `Tone`). */
export type Tone = "normal" | "soft" | "accent" | "success" | "warning" | "error";

/** What the program of a widget gives its settings page, by name (mirror of the Rust `LiveView`). A name that is not there did not come yet. */
export interface ExternalLive {
  /** The lists, by the `optionsFrom` of the choices. */
  options: Record<string, ChoiceOption[]>;
  /** The lines, by the `from` of the `info` settings. */
  info: Record<string, { text: string; tone: Tone }>;
  /** The name of each account signed in to, by its setting. Given by Berth, and there while the program does not run. */
  accounts: Record<string, string>;
}

/** What an installed widget asks to be allowed (mirror of the Rust `Access`); sent back as shown when the person agrees. */
export interface ExternalAccess {
  /** The program it runs. */
  program: string | null;
  /** The settings that give something away, such as `place:lieu`. */
  settings: string[];
  /** Its version, so that the agreement is to the one shown. */
  version: string | null;
}

/** What a widget's program does (mirror of the Rust `State`). `waiting`: it failed and starts again in a while. */
export type ExternalProgram = { state: "idle" | "starting" | "running" | "waiting" } | { state: "stopped"; message: string };

/** One part of a line in the top bar (mirror of the Rust `BarPart`): an icon (an SVG path on a 24 × 24 box), a text or a badge. */
export type ExternalBarPart =
  | { icon: string; tone: Tone }
  | { text: string; tone: Tone; strong: boolean; /** Whether it gives way before the others. */ shrink: boolean }
  | { badge: string; tone: Tone };

/** One entry a line adds to its menu (mirror of the Rust `BarEntry`). */
export interface ExternalBarEntry {
  label: string;
  /** What the widget's program is asked for. */
  action: string;
  payload: unknown;
  /** SVG path on a 24 × 24 box. */
  icon: string | null;
  disabled: boolean;
}

/** What an installed widget shows in the top bar, as Rust read it (mirror of the Rust `BarLine`). */
export interface ExternalBarLine {
  parts: ExternalBarPart[];
  /** The tooltip. */
  title: string | null;
  menu: ExternalBarEntry[];
}

/** An installed widget in the top bar (mirror of the Rust `ExternalBar`). */
export interface ExternalBar {
  /** One short line for its menu and the bar's editor. */
  hint: string;
  /** `waiting`: no line yet; `hidden`: nothing to show; `stopped`: its view froze, « Recharger » loads it again. */
  state: { kind: "shown"; line: ExternalBarLine } | { kind: "waiting" | "hidden" | "stopped" };
  /** Grows each time a line asks for attention, never back to zero while Berth runs. */
  flashes: number;
  /** Counts the reloads asked for. */
  attempt: number;
}

/** An installed widget, or a folder that could not be read as one (mirror of the Rust `ExternalView`). */
export interface ExternalWidget {
  /** The folder's name, the widget's kind when `error` is `null`. */
  id: string;
  /** Name shown; the folder's name in error. */
  name: string;
  /** Empty in error. */
  description: string;
  version: string | null;
  author: string | null;
  /** SVG path on a 24 × 24 box. */
  icon: string | null;
  /** The sizes offered in one click; empty in error. */
  sizes: TileSize[];
  /** The ends of its sizes; `null` when it lists them, and in error. */
  sizeRange: { min: TileSize; max: TileSize } | null;
  settings: ExternalSetting[];
  /** Ids of the settings not to show now, for the value of another. */
  hidden: string[];
  /** A sentence shown under the settings, plain text. */
  note: string | null;
  /** What it asks to be allowed; `null` when it needs no agreement, and in error. */
  access: ExternalAccess | null;
  /** Whether it may run; `false` in error. */
  allowed: boolean;
  /** Whether it waits for a new agreement, the person having allowed an earlier version: its settings, keys and accounts are kept meanwhile. `false` in error. */
  allowedBefore: boolean;
  /** Whether that earlier one said the same version: the widget was replaced or changed. */
  replaced: boolean;
  /** Whether Windows keeps a key or an account under its name, even one that `settings` no longer has, and in error too. */
  keepsSecrets: boolean;
  /** What its program does; `null` when it has none, and in error. Its data comes on its own, never here. */
  program: ExternalProgram | null;
  /** Its line in the top bar, whether or not it is there; `null` when it declares none, and in error. */
  bar: ExternalBar | null;
  /** The value of every setting by its id, defaults filled in: for the settings page and the menu, never for the widget's view. */
  values: Record<string, unknown>;
  /** The values as its view receives them: each place an {@link ExternalPlace}, or `null` when there is none and until the person agrees. */
  given: Record<string, unknown>;
  /** The French line saying why the folder is not a widget. */
  error: string | null;
  /** Changes when the folder's files do. */
  revision: number;
}

/** Everything a view renders from. */
export interface Snapshot {
  settings: SettingsView;
  appearance: SnapshotAppearance;
  tiles: TileView[];
  weather: WeatherView;
  media: MediaState | null;
  bar: BarView;
  dock: DockView;
  search: SearchView;
  /** Per-widget data by kind; each widget owns the shape of its entry. */
  widgets: Record<string, unknown>;
  /** Installed widgets, by name; folders in error last. */
  external: ExternalWidget[];
  appVersion: string;
  update: UpdateView;
  /** The version « Voir » opens in the « Quoi de neuf » window, or `null` when no notes exist. */
  whatsNew: string | null;
}
