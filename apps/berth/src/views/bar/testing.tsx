import { act, render, screen } from "@testing-library/react";
import type { Mock } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";
import type { AppWindowItem } from "../../lib/ipc";
import type { BarView, ExternalWidget, MonitorBrightness, PanelTarget, StatusView, TrayView, UpdateView, WidgetKind } from "../../lib/snapshot";
import { BarWindow } from "./BarWindow";

/** The monitor of the bar under test, as its window's address gives it. */
export const MONITOR = "\\\\.\\DISPLAY1";

/** The active application of the bar tests. */
export const NOTEPAD: BarView["app"] = { name: "Bloc-notes", iconId: "icon-1", startMenu: false };

/** The Start menu in front, as Rust publishes it. */
export const START_MENU: BarView["app"] = { name: "Démarrer", iconId: null, startMenu: true };

/** The icon the mocked `app_icon` answers. */
export const ICON = "data:image/png;base64,AAAA";

/** Notification icons for the tray tests: Discord pinned; Steam and a nameless icon hidden. */
export const TRAY: TrayView = {
  pinned: [{ key: "guid:{d15c0}", tip: "Discord", name: "Discord", imageId: "img-discord" }],
  hidden: [
    { key: "guid:{57ea}", tip: "Steam\nConnecté", name: "Steam", imageId: "img-steam" },
    { key: "exe:c:\\tools\\keystone.exe#2", tip: "", name: "Keystone", imageId: null },
  ],
};

/** Readouts for the control center tests: sound on two outputs, wired network, Bluetooth off. */
export const CONTROL_STATUS: StatusView = {
  volume: { percent: 65, muted: false },
  network: { kind: "wired" },
  battery: null,
  outputs: [
    { id: "out-speakers", name: "Haut-parleurs", current: true },
    { id: "out-headset", name: "Casque", current: false },
  ],
  bluetooth: "off",
  darkMode: true,
  dnd: false,
};

/** Two monitors' brightness for the control center tests; the second one's id needs encoding in a URL. */
export const CONTROL_BRIGHTNESS: MonitorBrightness[] = [
  { monitor: "\\\\?\\DISPLAY#1", brightness: { kind: "level", percent: 30 } },
  { monitor: "\\\\?\\DISPLAY#2", brightness: { kind: "level", percent: 55 } },
];

/** What the mocked bridge answers; {@link resetFake} restores the defaults. */
export const fake = {
  bar: { ...(fixture.bar as BarView), app: NOTEPAD } as BarView,
  pct: 100,
  binEmpty: false,
  windows: [] as AppWindowItem[],
  /** Replaces the window list's answer, for a list that is still loading. */
  windowsReply: null as (() => Promise<AppWindowItem[]>) | null,
  /** What `tray_image` answers per image id; a missing id answers `null`. */
  trayImages: {} as Record<string, string>,
  /** What `popup_glass` answers: whether Rust put the glass behind the panel window. */
  popupGlass: false,
  /** What `app_maximized` answers: whether the window in front is maximized. */
  maximized: false,
  /** Where Berth's own update stands. */
  update: { state: "idle" } as UpdateView,
  /** The settings' `barWidgets`: the fixture's own unless a test sets others. */
  barWidgets: [...fixture.settings.barWidgets] as WidgetKind[],
  /** The snapshot's `media`: nothing playing unless a test sets a session. */
  media: null as unknown,
  /** The installed widgets: the fixture's own unless a test sets others. */
  external: fixture.external as ExternalWidget[],
};

/**
 * A snapshot of the fixture with `bar` and the fake bar scale.
 * @param bar - The bar to show.
 * @returns The snapshot, as Rust would send it.
 */
export function snapshotOf(bar: BarView) {
  return {
    ...fixture,
    bar,
    external: fake.external,
    settings: { ...fixture.settings, barPct: fake.pct, barWidgets: fake.barWidgets },
    update: fake.update,
    media: fake.media,
  };
}

/**
 * Restores the defaults of {@link fake} and makes `invoke` answer from it.
 * @param invoke - The mocked `invoke` of `@tauri-apps/api/core`.
 */
export function resetFake(invoke: Mock): void {
  Object.assign(fake, {
    bar: { ...(fixture.bar as BarView), app: NOTEPAD },
    pct: 100,
    binEmpty: false,
    windows: [],
    windowsReply: null,
    trayImages: {},
    popupGlass: false,
    maximized: false,
    update: { state: "idle" },
    barWidgets: [...fixture.settings.barWidgets],
    media: null,
    external: fixture.external,
  });
  invoke.mockReset();
  invoke.mockImplementation((name: string, args?: { id?: string }) => {
    switch (name) {
      case "get_snapshot":
        return Promise.resolve(snapshotOf(fake.bar));
      case "recycle_bin_is_empty":
        return Promise.resolve(fake.binEmpty);
      case "app_windows":
        return fake.windowsReply ? fake.windowsReply() : Promise.resolve(fake.windows);
      case "app_icon":
        return Promise.resolve(ICON);
      case "popup_glass":
        return Promise.resolve(fake.popupGlass);
      case "app_maximized":
        return Promise.resolve(fake.maximized);
      case "tray_image":
        return Promise.resolve(fake.trayImages[args?.id ?? ""] ?? null);
      default:
        return Promise.resolve(undefined);
    }
  });
}

/** Reads that change nothing, left out of {@link sentBy}. */
const READS = new Set(["get_snapshot", "popup_glass", "app_maximized"]);

/**
 * The commands sent so far, with their arguments, without the reads (snapshot, glass,
 * maximized state).
 * @param invoke - The mocked `invoke`.
 * @returns The calls, oldest first.
 */
export const sentBy = (invoke: Mock) => invoke.mock.calls.filter((call) => !READS.has(call[0] as string));

/**
 * Waits one turn of the event loop inside `act`. A commit that follows an awaited reply
 * runs its effects (listeners, requests) in a later task; a test that goes on as soon as
 * the DOM shows can otherwise act before them.
 */
export async function settle(): Promise<void> {
  await act(() => new Promise<void>((done) => setTimeout(done, 0)));
}

/**
 * Renders the bar of {@link MONITOR} (unless the address already names a monitor) and
 * waits for its first snapshot and the effects it starts.
 * @returns The render result.
 */
export async function renderBar() {
  if (!new URLSearchParams(window.location.search).has("monitor")) {
    window.history.replaceState(null, "", `/?view=bar&monitor=${encodeURIComponent(MONITOR)}`);
  }
  const view = render(<BarWindow />);
  await screen.findByRole("button", { name: "Menu Berth" });
  await settle();
  return view;
}

/**
 * The bar with `target`'s panel open on {@link MONITOR}, or none.
 * @param target - The open panel's target, `null` for none.
 * @returns The bar of {@link fake} with that panel.
 */
export function withPanel(target: PanelTarget | null): BarView {
  return { ...fake.bar, panel: target ? { monitor: MONITOR, target } : null };
}

/**
 * The `open_panel` and `close_panel` calls so far.
 * @param invoke - The mocked `invoke`.
 * @returns The calls, oldest first.
 */
export const panelCalls = (invoke: Mock) => invoke.mock.calls.filter((call) => call[0] === "open_panel" || call[0] === "close_panel");
