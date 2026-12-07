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
    [() => intents.barPanel(true), "bar_panel", { open: true }],
    [() => intents.setBarPct(120), "set_bar_pct", { pct: 120 }],
    [() => intents.setFullscreenHidesBar(false), "set_fullscreen_hides_bar", { on: false }],
    [() => intents.openStatusSettings("network"), "open_status_settings", { target: "network" }],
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
  for (const [call, command, args] of calls) {
    invoke.mockClear();
    await call();
    expect(invoke).toHaveBeenCalledTimes(1);
    expect(invoke.mock.calls[0]).toEqual(args === undefined ? [command] : [command, args]);
  }
});
