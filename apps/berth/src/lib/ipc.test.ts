import { beforeEach, expect, test, vi } from "vitest";

const invoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));

import { intents } from "./ipc";

beforeEach(() => {
  invoke.mockReset();
  invoke.mockResolvedValue(undefined);
});

test("every bar command has an intent with its own argument names", async () => {
  const calls: [() => Promise<unknown>, string, Record<string, unknown> | undefined][] = [
    [() => intents.setBarPct(120), "set_bar_pct", { pct: 120 }],
    [() => intents.setBarWidgets(["music", "network"]), "set_bar_widgets", { kinds: ["music", "network"] }],
    [() => intents.setFullscreenHidesBar(false), "set_fullscreen_hides_bar", { on: false }],
    [() => intents.setVolume(40), "set_volume", { percent: 40 }],
    [() => intents.setAudioOutput("{0.0.0}"), "set_audio_output", { id: "{0.0.0}" }],
    [() => intents.setBluetooth(true), "set_bluetooth", { on: true }],
    [() => intents.setDarkMode(false), "set_dark_mode", { on: false }],
    [() => intents.setBrightness(70), "set_brightness", { percent: 70 }],
    [() => intents.readBrightness(), "read_brightness", undefined],
    [() => intents.openSystemPage("volumeMixer"), "open_system_page", { page: "volumeMixer" }],
    [() => intents.trayPin("guid:{ab}", true), "tray_pin", { key: "guid:{ab}", pinned: true }],
    [() => intents.trayClick("guid:{ab}", "right"), "tray_click", { key: "guid:{ab}", button: "right" }],
    [() => intents.trayImage("0f"), "tray_image", { id: "0f" }],
    [() => intents.appIcon("1e"), "app_icon", { id: "1e" }],
    [() => intents.appAction("toggleMaximize"), "app_action", { action: "toggleMaximize" }],
    [() => intents.appWindows(), "app_windows", undefined],
    [() => intents.appActivate(3), "app_activate", { id: 3 }],
    [() => intents.sessionAction("emptyRecycleBin"), "session_action", { action: "emptyRecycleBin" }],
    [() => intents.recycleBinIsEmpty(), "recycle_bin_is_empty", undefined],
  ];
  await expectCalls(calls);
});

test("every dock command has an intent with its own argument names", async () => {
  const key = "exe:c:\\a.exe";
  const shell = { x: 35, y: 0, width: 173, height: 58, viewHeight: 68, ratio: 1 };
  const stamp = { session: "s", seq: 1 };
  const calls: [() => Promise<unknown>, string, Record<string, unknown> | undefined][] = [
    [() => intents.dockClick(key, true, "B"), "dock_click", { key, newInstance: true, monitor: "B" }],
    [() => intents.dockIcon("0f"), "dock_icon", { id: "0f" }],
    [() => intents.dockShell(shell, stamp), "dock_shell", { rect: shell, stamp }],
    [() => intents.dockHover({ key, center: 40 }, stamp), "dock_hover", { hover: { key, center: 40 }, stamp }],
    [() => intents.dockHover(null, stamp), "dock_hover", { hover: null, stamp }],
    [() => intents.previewPeek(7), "preview_peek", { id: 7 }],
    [() => intents.previewPeek(null), "preview_peek", { id: null }],
    [() => intents.dockDismissPreview(stamp), "dock_dismiss_preview", { stamp }],
    [() => intents.dockPin(key, true), "dock_pin", { key, pinned: true }],
    [() => intents.dockSeparator(key, false), "dock_separator", { key, on: false }],
    [() => intents.dockMove(key, 2), "dock_move", { key, to: 2 }],
    [() => intents.dockWindows(key, "B"), "dock_windows", { key, monitor: "B" }],
    [() => intents.dockActivateWindow(4), "dock_activate_window", { id: 4 }],
    [() => intents.dockClose(key, null), "dock_close", { key, monitor: null }],
    [() => intents.setDockPct(130), "set_dock_pct", { pct: 130 }],
    [() => intents.setDockGap(20), "set_dock_gap", { gap: 20 }],
    [() => intents.setDockMagnify(false), "set_dock_magnify", { on: false }],
    [() => intents.setDockApps("screen"), "set_dock_apps", { apps: "screen" }],
    [() => intents.setDockHide("touching"), "set_dock_hide", { mode: "touching" }],
    [() => intents.setTheme("dark"), "set_theme", { theme: "dark" }],
    [() => intents.setAccent("sage"), "set_accent", { accent: "sage" }],
    [() => intents.setTransparency("dock", 40), "set_transparency", { slider: "dock", pct: 40 }],
    [() => intents.setTransparencyMode("separate"), "set_transparency_mode", { mode: "separate" }],
    [() => intents.setMotion("reduced"), "set_motion", { motion: "reduced" }],
    [() => intents.setAccentCustom("#10aa55"), "set_accent_custom", { hex: "#10aa55" }],
  ];
  await expectCalls(calls);
});

test("the panel commands carry their monitor, target, place and opening", async () => {
  const monitor = "\\\\.\\DISPLAY1";
  const target = { kind: "appMenu", index: 0 } as const;
  const size = { width: 230, height: 248 };
  await expectCalls([
    [() => intents.openPanel(monitor, target, 52.5, true), "open_panel", { monitor, target, anchorX: 52.5, focusFirst: true }],
    [() => intents.showPanel(3, size), "show_panel", { count: 3, size }],
    [() => intents.closePanel("dismiss"), "close_panel", { choice: "dismiss" }],
    [() => intents.closePanel("page"), "close_panel", { choice: "page" }],
    [() => intents.walkPanel(-1), "walk_panel", { step: -1 }],
  ]);
});

test("the menu commands carry their target", async () => {
  const target = { kind: "dockApp", key: "exe:c:\\a.exe", monitor: "B" } as const;
  const card = { width: 220, height: 160 };
  await expectCalls([
    [() => intents.openMenu(target), "open_menu", { target }],
    [() => intents.openMenu({ kind: "tile", id: 3 }), "open_menu", { target: { kind: "tile", id: 3 } }],
    [() => intents.showMenu(target, card), "show_menu", { target, card }],
    [() => intents.closeMenu(), "close_menu", undefined],
    [() => intents.openSettings("dock"), "open_settings", { page: "dock" }],
    [() => intents.openSettings("weather", { highlight: true }), "open_settings", { page: "weather", highlight: true }],
    [() => intents.openSettings("lol", { highlight: false }), "open_settings", { page: "lol" }],
    [
      () => intents.openSettings("widgets", { highlight: true, target: { external: "countdown" } }),
      "open_settings",
      { page: "widgets", highlight: true, target: { external: "countdown" } },
    ],
  ]);
});

test("the gallery commands carry where it opens, its opening and the widget's card", async () => {
  const card = { x: 18, y: 50, width: 147, height: 136 };
  await expectCalls([
    [() => intents.openWidgetGallery(), "open_widget_gallery", {}],
    [() => intents.openWidgetGallery({ kind: "tile", id: 7 }), "open_widget_gallery", { at: { kind: "tile", id: 7 } }],
    [() => intents.openWidgetGallery({ kind: "monitor", id: "DISPLAY1" }), "open_widget_gallery", { at: { kind: "monitor", id: "DISPLAY1" } }],
    [() => intents.showGallery(2), "show_gallery", { count: 2 }],
    [() => intents.closeGallery(), "close_gallery", undefined],
    [() => intents.galleryAdd("weather", "2x1", card), "gallery_add", { kind: "weather", size: "2x1", card }],
    [() => intents.galleryWallpaper(), "gallery_wallpaper", undefined],
  ]);
});

test("the commands that install and remove a widget carry its token or its id", async () => {
  await expectCalls([
    [() => intents.externalPick(), "external_pick", undefined],
    [() => intents.externalInstall("t1"), "external_install", { token: "t1" }],
    [() => intents.externalDiscard("t1"), "external_discard", { token: "t1" }],
    [() => intents.externalUninstall("countdown"), "external_uninstall", { id: "countdown" }],
    [() => intents.externalOpenFolder(), "external_open_folder", undefined],
    [() => intents.addWidget("countdown"), "widget_add", { kind: "countdown" }],
    [() => intents.externalStopPreview("countdown"), "external_stop_preview", { widget: "countdown" }],
  ]);
});

test("the size pill commands carry the tile, the pointer and the card", async () => {
  await expectCalls([
    [() => intents.sizePillHover(3, true), "size_pill_hover", { id: 3, over: true }],
    [() => intents.sizePillPointer(false), "size_pill_pointer", { over: false }],
    [() => intents.showSizePill(3, 2, { width: 132, height: 32 }), "show_size_pill", { id: 3, count: 2, card: { width: 132, height: 32 } }],
  ]);
});

test("the status bubble's commands carry the pictogram, the stamp, the opening and the card", async () => {
  const stamp = { session: "s", seq: 2 };
  await expectCalls([
    [
      () => intents.barStatusHover({ item: "network", center: 812.5 }, stamp),
      "bar_status_hover",
      { hover: { item: "network", center: 812.5 }, stamp },
    ],
    [() => intents.barStatusHover(null, stamp), "bar_status_hover", { hover: null, stamp }],
    [() => intents.barStatusDismiss(stamp), "bar_status_dismiss", { stamp }],
    [() => intents.statusTipContent(), "status_tip_content", undefined],
    [() => intents.statusTipReady(3, { width: 140, height: 42 }), "status_tip_ready", { opening: 3, card: { width: 140, height: 42 } }],
  ]);
});

async function expectCalls(calls: [() => Promise<unknown>, string, Record<string, unknown> | undefined][]) {
  for (const [call, command, args] of calls) {
    invoke.mockClear();
    await call();
    expect(invoke).toHaveBeenCalledTimes(1);
    expect(invoke.mock.calls[0]).toEqual(args === undefined ? [command] : [command, args]);
  }
}
