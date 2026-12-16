// @vitest-environment jsdom
import { act, cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { fake, MONITOR, renderBar, resetFake, sentBy, snapshotOf, TRAY, withPanel } from "../testing";

type Handler = (event: { payload: unknown }) => void;
let pushSnapshot: Handler | undefined;
const invoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (_name: string, handler: Handler) => {
    pushSnapshot = handler;
    return Promise.resolve(() => undefined);
  },
}));
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({ listen: () => Promise.resolve(() => undefined) }),
}));

beforeEach(() => {
  resetFake(invoke);
  fake.bar = { ...fake.bar, tray: TRAY };
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

const sent = () => sentBy(invoke).filter((call) => call[0] !== "tray_image" && call[0] !== "app_icon");
const chevron = () => screen.getByRole("button", { name: /^Icônes masquées/ });

test("chevron shows the hidden count and opens the compact list under itself", async () => {
  await renderBar();
  expect(chevron().getAttribute("aria-label")).toBe("Icônes masquées (2)");
  expect(chevron().textContent).toBe("2");
  expect(chevron().getAttribute("aria-expanded")).toBe("false");
  vi.spyOn(chevron(), "getBoundingClientRect").mockReturnValue({
    x: 900,
    y: 4,
    left: 900,
    top: 4,
    right: 940,
    bottom: 28,
    width: 40,
    height: 24,
    toJSON: () => ({}),
  });
  fireEvent.click(chevron(), { detail: 1 });
  expect(sent()).toEqual([["open_panel", { monitor: MONITOR, target: { kind: "tray" }, anchorX: 900, focusFirst: false }]]);
  act(() => pushSnapshot?.({ payload: snapshotOf(withPanel({ kind: "tray" })) }));
  expect(chevron().getAttribute("aria-expanded")).toBe("true");
  fireEvent.click(chevron(), { detail: 1 });
  expect(sent().at(-1)).toEqual(["close_panel", { choice: "dismiss" }]);
});

test("with every icon pinned the chevron shows 0 and opens nothing", async () => {
  fake.bar = { ...fake.bar, tray: { pinned: [...TRAY.pinned, ...TRAY.hidden], hidden: [] } };
  await renderBar();
  expect(chevron().getAttribute("aria-label")).toBe("Icônes masquées (0)");
  fireEvent.click(chevron());
  expect(sent()).toEqual([]);
});

test("a press without 4 px of movement is a click, forwarded with its button", async () => {
  await renderBar();
  const discord = screen.getByRole("button", { name: "Discord" });
  expect(discord.getAttribute("title")).toBe("Discord");
  fireEvent.pointerDown(discord, { button: 0, clientX: 100, clientY: 10 });
  fireEvent.pointerMove(discord, { clientX: 103, clientY: 10 });
  fireEvent.pointerUp(discord, { clientX: 103, clientY: 10 });
  fireEvent.click(discord, { detail: 1 });
  fireEvent.click(discord, { detail: 2 });
  fireEvent.doubleClick(discord);
  fireEvent.contextMenu(discord);
  expect(sent()).toEqual([
    ["tray_click", { key: "guid:{d15c0}", button: "left" }],
    ["tray_click", { key: "guid:{d15c0}", button: "double" }],
    ["tray_click", { key: "guid:{d15c0}", button: "right" }],
  ]);
});

test("Alt+ArrowDown hides a pinned icon; Shift+F10 reaches it as a right click", async () => {
  await renderBar();
  const discord = screen.getByRole("button", { name: "Discord" });
  expect(discord.getAttribute("aria-keyshortcuts")).toContain("Alt+ArrowDown");
  expect(discord.getAttribute("aria-description")).toBeTruthy();
  fireEvent.keyDown(discord, { key: "ArrowDown", altKey: true });
  fireEvent.contextMenu(discord);
  expect(sent()).toEqual([
    ["tray_pin", { key: "guid:{d15c0}", pinned: false }],
    ["tray_click", { key: "guid:{d15c0}", button: "right" }],
  ]);
});

test("an icon without image shows the placeholder", async () => {
  await renderBar();
  const discord = screen.getByRole("button", { name: "Discord" });
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("tray_image", { id: "img-discord" }));
  // `tray_image` answered null for Discord: the placeholder stays.
  expect(discord.querySelector("img")).toBeNull();
  expect(discord.querySelector(".berth-tray-placeholder")).not.toBeNull();
});

test("a click on a pinned icon closes an open panel before it is forwarded", async () => {
  await renderBar();
  act(() => pushSnapshot?.({ payload: snapshotOf(withPanel({ kind: "appMenu", index: 0 })) }));
  const discord = screen.getByRole("button", { name: "Discord" });
  fireEvent.pointerDown(discord, { button: 0, clientX: 100, clientY: 10 });
  fireEvent.pointerUp(discord, { clientX: 100, clientY: 10 });
  fireEvent.click(discord, { detail: 1 });
  expect(sent()).toEqual([
    ["close_panel", { choice: "dismiss" }],
    ["tray_click", { key: "guid:{d15c0}", button: "left" }],
  ]);
});

test("a right click on a pinned icon closes an open panel before it is forwarded", async () => {
  await renderBar();
  act(() => pushSnapshot?.({ payload: snapshotOf(withPanel({ kind: "help" })) }));
  // No press first: the keyboard's Shift+F10 reaches the icon as `contextmenu` alone.
  fireEvent.contextMenu(screen.getByRole("button", { name: "Discord" }));
  expect(sent()).toEqual([
    ["close_panel", { choice: "dismiss" }],
    ["tray_click", { key: "guid:{d15c0}", button: "right" }],
  ]);
});
