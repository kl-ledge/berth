import { expect, test } from "vitest";
import fixture from "../../../../crates/berth-core/tests/fixtures/snapshot.json";
import { isSnapshot } from "./snapshot";

test("the Rust fixture is a valid Snapshot", () => {
  expect(isSnapshot(fixture)).toBe(true);
  expect(fixture.tiles).toHaveLength(5);
});

test("isSnapshot rejects a tile with an unknown size", () => {
  const bad = { ...fixture, tiles: [{ ...fixture.tiles[0], size: "huge" }] };
  expect(isSnapshot(bad)).toBe(false);
});

test("isSnapshot rejects a tile with an old size name", () => {
  const bad = { ...fixture, tiles: [{ ...fixture.tiles[0], size: "wide" }] };
  expect(isSnapshot(bad)).toBe(false);
});

test("isSnapshot rejects non-objects and missing parts", () => {
  expect(isSnapshot(null)).toBe(false);
  expect(isSnapshot({ ...fixture, settings: undefined })).toBe(false);
});

const forecast = {
  temperature: 12,
  sky: "partlyCloudy",
  todayMin: 7,
  todayMax: 13,
  days: [{ weekday: 0, min: 6, max: 11, sky: "rain" }],
  fetchedAtMs: 1,
};

test("isSnapshot accepts the four weather states", () => {
  for (const weather of [
    { state: "unset" },
    { state: "loading", place: "Paris" },
    { state: "ready", place: "Paris", forecast, stale: true },
    { state: "unavailable", place: "Paris" },
  ]) {
    expect(isSnapshot({ ...fixture, weather })).toBe(true);
  }
});

test("isSnapshot rejects a malformed weather state", () => {
  for (const weather of [
    { state: "sunny" },
    { state: "loading" },
    { state: "ready", place: "Paris", stale: false },
    { state: "ready", place: "Paris", forecast: { ...forecast, sky: "hail" }, stale: false },
    { state: "ready", place: "Paris", forecast: { ...forecast, days: [{ weekday: 0 }] }, stale: false },
  ]) {
    expect(isSnapshot({ ...fixture, weather })).toBe(false);
  }
});

test("isSnapshot accepts no media and a media state with or without art", () => {
  const media = { title: "T", artist: "A", playing: true, positionMs: 1, durationMs: 2, artId: null };
  expect(isSnapshot({ ...fixture, media: null })).toBe(true);
  expect(isSnapshot({ ...fixture, media })).toBe(true);
  expect(isSnapshot({ ...fixture, media: { ...media, artId: "9f2c" } })).toBe(true);
});

test("isSnapshot rejects a malformed media state", () => {
  const media = { title: "T", artist: "A", playing: true, positionMs: 1, durationMs: 2, artId: null };
  for (const bad of [{}, { ...media, title: 1 }, { ...media, playing: "yes" }, { ...media, positionMs: null }, { ...media, artId: 3 }]) {
    expect(isSnapshot({ ...fixture, media: bad })).toBe(false);
  }
});

const controlFields = { outputs: [], bluetooth: "absent", darkMode: null, dnd: null } as const;

test("the fixture carries an empty bar with an unknown network and a brightness still being read", () => {
  expect(fixture.bar).toEqual({
    app: null,
    tray: { pinned: [], hidden: [] },
    status: { volume: null, network: { kind: "unknown" }, battery: null, ...controlFields },
    brightness: [{ monitor: "primary", brightness: { kind: "reading" } }],
    panel: null,
  });
});

test("isSnapshot checks the open bar panel", () => {
  const withPanel = (panel: unknown) => ({ ...fixture, bar: { ...fixture.bar, panel } });
  for (const target of [
    { kind: "berthMenu" },
    { kind: "appMenu", index: 2 },
    { kind: "windowMenu" },
    { kind: "help" },
    { kind: "tray" },
    { kind: "control" },
    { kind: "clock" },
    { kind: "barWidget", widget: "music" },
    { kind: "barEdit" },
  ]) {
    expect(isSnapshot(withPanel({ monitor: "a", target }))).toBe(true);
  }
  expect(isSnapshot(withPanel(null))).toBe(true);
  for (const bad of [
    undefined,
    { monitor: "a", target: { kind: "dock" } },
    { monitor: "a", target: { kind: "appMenu" } },
    { monitor: "a", target: { kind: "barWidget" } },
    { monitor: "a", target: { kind: "barWidget", widget: 3 } },
    { monitor: 1, target: { kind: "help" } },
    { monitor: "a" },
  ]) {
    expect(isSnapshot(withPanel(bad))).toBe(false);
  }
});

test("isSnapshot checks the control center's readouts and brightness", () => {
  const withStatus = (patch: object) => ({
    ...fixture,
    bar: { ...fixture.bar, status: { ...fixture.bar.status, ...patch } },
  });
  const output = { id: "{0}", name: "Speakers", current: true };
  expect(isSnapshot(withStatus({ outputs: [output], bluetooth: "on", darkMode: true, dnd: false }))).toBe(true);
  for (const bad of [{ outputs: [{ ...output, current: "yes" }] }, { outputs: null }, { bluetooth: "maybe" }, { darkMode: "dark" }, { dnd: 1 }]) {
    expect(isSnapshot(withStatus(bad))).toBe(false);
  }
  const withBrightness = (brightness: unknown) => ({ ...fixture, bar: { ...fixture.bar, brightness } });
  const level = { monitor: "a", brightness: { kind: "level", percent: 40 } };
  expect(isSnapshot(withBrightness([level, { monitor: "b", brightness: { kind: "unsupported" } }]))).toBe(true);
  for (const bad of [
    [{ monitor: "a", brightness: { kind: "level" } }],
    [{ monitor: "a", brightness: { kind: "dim" } }],
    [{ monitor: 1, brightness: { kind: "reading" } }],
    "none",
  ]) {
    expect(isSnapshot(withBrightness(bad))).toBe(false);
  }
});

test("isSnapshot rejects an unknown network kind", () => {
  const status = { ...fixture.bar.status, network: { kind: "satellite" } };
  expect(isSnapshot({ ...fixture, bar: { ...fixture.bar, status } })).toBe(false);
  expect(isSnapshot({ ...fixture, bar: { ...fixture.bar, status: { ...fixture.bar.status, network: { kind: "wifi" } } } })).toBe(false);
});

test("isSnapshot accepts a bar with an app and tray icons", () => {
  const icon = { key: "guid:{a}", tip: "A", name: "A", imageId: null };
  const bar = {
    app: { name: "Code", iconId: "i1", startMenu: false },
    tray: { pinned: [icon], hidden: [icon] },
    status: {
      volume: { percent: 3, muted: true },
      network: { kind: "wifi", bars: 2 },
      battery: { percent: 9, charging: false, filling: false, minutesLeft: 25 },
      ...controlFields,
    },
    brightness: [],
    panel: null,
  };
  expect(isSnapshot({ ...fixture, bar })).toBe(true);
  expect(isSnapshot({ ...fixture, bar: { ...bar, app: { name: "Code", iconId: "i1" } } })).toBe(false);
  expect(isSnapshot({ ...fixture, bar: { ...bar, tray: { pinned: [{ key: 1 }], hidden: [] } } })).toBe(false);
});

test("isSnapshot rejects a battery without its charge state or with a malformed time left", () => {
  const withBattery = (battery: unknown) => ({ ...fixture, bar: { ...fixture.bar, status: { ...fixture.bar.status, battery } } });
  expect(isSnapshot(withBattery({ percent: 80, charging: true, filling: true, minutesLeft: null }))).toBe(true);
  expect(isSnapshot(withBattery({ percent: 80, charging: true }))).toBe(false);
  expect(isSnapshot(withBattery({ percent: 80, charging: false, filling: false, minutesLeft: "3 h" }))).toBe(false);
});

test("the fixture carries a dock of two pinned apps, a separator and a running app in front", () => {
  const { items, ...look } = fixture.dock;
  expect(look).toEqual({ screens: [], pct: 100, gap: 12, magnify: true });
  expect(items.map((i) => (i.kind === "app" ? [i.name, i.pinned, i.running, i.active] : [i.kind, i.removable]))).toEqual([
    ["Explorateur de fichiers", true, false, false],
    ["separator", true],
    ["Bloc-notes", true, false, false],
    ["separator", false],
    ["Terminal", false, true, true],
  ]);
  expect(fixture.settings).toMatchObject({ dockPct: 100, dockGap: 12, dockMagnify: true, dockScreens: "primary", dockApps: "all", theme: "auto" });
});

test("isSnapshot rejects a malformed dock", () => {
  const app = fixture.dock.items[0];
  for (const dock of [
    undefined,
    { ...fixture.dock, items: [{ kind: "spacer" }] },
    { ...fixture.dock, items: [{ ...app, pinned: "yes" }] },
    { ...fixture.dock, items: [{ ...app, iconId: 3 }] },
    { ...fixture.dock, items: [{ kind: "separator", removable: true, after: 1 }] },
    { ...fixture.dock, magnify: 1 },
  ]) {
    expect(isSnapshot({ ...fixture, dock })).toBe(false);
  }
  expect(isSnapshot({ ...fixture, settings: { ...fixture.settings, dockGap: "12" } })).toBe(false);
});

test("the fixture carries the file manager and the Files slot", () => {
  expect(fixture.settings.fileManager).toEqual({ kind: "explorer" });
  expect(typeof fixture.settings.filesInDock).toBe("boolean");
});

test("isSnapshot accepts every file manager and rejects an incomplete one", () => {
  const custom = { kind: "custom", name: "FM", exe: "x", openArgs: "{path}", revealArgs: "{path}" };
  for (const fileManager of [{ kind: "explorer" }, { kind: "totalCommander", exe: "tc.exe" }, { kind: "hold", exe: "hold.exe" }, custom]) {
    expect(isSnapshot({ ...fixture, settings: { ...fixture.settings, fileManager } })).toBe(true);
  }
  for (const fileManager of [{ kind: "custom", exe: "x" }, { kind: "totalCommander" }, { kind: "hold" }, { kind: "other" }, null]) {
    expect(isSnapshot({ ...fixture, settings: { ...fixture.settings, fileManager } })).toBe(false);
  }
  expect(isSnapshot({ ...fixture, settings: { ...fixture.settings, filesInDock: "yes" } })).toBe(false);
});

test("isSnapshot rejects a dock app without files", () => {
  const [first, ...rest] = fixture.dock.items;
  const without: Record<string, unknown> = { ...first };
  delete without.files;
  expect(isSnapshot({ ...fixture, dock: { ...fixture.dock, items: [without, ...rest] } })).toBe(false);
});

test("isSnapshot rejects a malformed appearance", () => {
  expect(isSnapshot({ ...fixture, appearance: undefined })).toBe(false);
  expect(isSnapshot({ ...fixture, appearance: { accent: { light: fixture.appearance.accent.light } } })).toBe(false);
  const bad = { ...fixture.appearance.accent.dark, accent: "red" };
  expect(isSnapshot({ ...fixture, appearance: { accent: { ...fixture.appearance.accent, dark: bad } } })).toBe(false);
  expect(isSnapshot({ ...fixture, appearance: { accent: fixture.appearance.accent } })).toBe(false);
  expect(isSnapshot({ ...fixture, appearance: { ...fixture.appearance, systemAccent: "red" } })).toBe(false);
  // Both themes' shade of the Windows accent, not the light one alone.
  expect(isSnapshot({ ...fixture, appearance: { ...fixture.appearance, systemAccent: "#c21c14" } })).toBe(false);
  expect(isSnapshot({ ...fixture, appearance: { ...fixture.appearance, systemAccent: { light: "#c21c14" } } })).toBe(false);
  expect(isSnapshot({ ...fixture, appearance: { ...fixture.appearance, systemAccent: { light: "#c21c14", dark: "red" } } })).toBe(false);
  expect(isSnapshot({ ...fixture, appearance: { ...fixture.appearance, systemAccent: { light: "#c21c14", dark: "#f38064" } } })).toBe(true);
});

test("isSnapshot knows the five presets, Windows and the free colour, not the retired accents", () => {
  for (const accent of ["coral", "amber", "sage", "blue", "lavender", "windows", "custom"]) {
    expect(isSnapshot({ ...fixture, settings: { ...fixture.settings, accent } })).toBe(true);
  }
  for (const accent of ["lagoon", "rose", "graphite"]) {
    expect(isSnapshot({ ...fixture, settings: { ...fixture.settings, accent } })).toBe(false);
  }
});

test("the fixture is opaque at Transparence 0, and isSnapshot rejects the liquid surface", () => {
  expect([fixture.settings.glassPct, fixture.settings.surface]).toEqual([0, "opaque"]);
  expect(isSnapshot({ ...fixture, settings: { ...fixture.settings, surface: "translucent" } })).toBe(true);
  expect(isSnapshot({ ...fixture, settings: { ...fixture.settings, surface: "liquid" } })).toBe(false);
});

test("isSnapshot rejects a snapshot that does not say which parts are bare", () => {
  for (const bare of [undefined, null, { topbar: false, widgets: false }, { topbar: false, widgets: false, dock: "no" }]) {
    expect(isSnapshot({ ...fixture, settings: { ...fixture.settings, bare } })).toBe(false);
  }
});

test("isSnapshot rejects a snapshot that does not say what each part wears", () => {
  const noDock = { ...fixture.settings.worn, dock: undefined };
  for (const worn of [undefined, null, noDock, { ...fixture.settings.worn, windows: "60" }]) {
    expect(isSnapshot({ ...fixture, settings: { ...fixture.settings, worn } })).toBe(false);
  }
});

test("isSnapshot rejects a transparency with an unknown mode or a missing value", () => {
  const noCommon = { ...fixture.settings.transparency, all: undefined };
  for (const transparency of [undefined, noCommon, { ...fixture.settings.transparency, mode: "alone" }]) {
    expect(isSnapshot({ ...fixture, settings: { ...fixture.settings, transparency } })).toBe(false);
  }
  const separate = { ...fixture.settings.transparency, mode: "separate" };
  expect(isSnapshot({ ...fixture, settings: { ...fixture.settings, transparency: separate } })).toBe(true);
});

test("isSnapshot rejects a glass that is not a number", () => {
  expect(isSnapshot({ ...fixture, settings: { ...fixture.settings, glassPct: "100" } })).toBe(false);
});

test("the fixture's dock hides before a maximized window, and isSnapshot rejects an unknown mode", () => {
  expect(fixture.settings.dockHide).toBe("maximized");
  expect(isSnapshot({ ...fixture, settings: { ...fixture.settings, dockHide: "never" } })).toBe(false);
  expect(isSnapshot({ ...fixture, settings: { ...fixture.settings, dockHide: undefined } })).toBe(false);
});

test("the fixture's motion is Comme Windows, and isSnapshot rejects an unknown one", () => {
  expect(fixture.settings.motion).toBe("system");
  expect(isSnapshot({ ...fixture, settings: { ...fixture.settings, motion: "fast" } })).toBe(false);
});

test("isSnapshot rejects an unknown accent or a bad custom colour", () => {
  expect(isSnapshot({ ...fixture, settings: { ...fixture.settings, accent: "neon" } })).toBe(false);
  expect(isSnapshot({ ...fixture, settings: { ...fixture.settings, accentCustom: "blue" } })).toBe(false);
});
