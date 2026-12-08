// @vitest-environment jsdom
import { act, cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { fake, renderBar, resetFake, sentBy, TRAY } from "../testing";

const invoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => undefined) }));
/** The handlers the bar window listens with, by event name. */
const windowEvents = new Map<string, () => void>();
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({
    listen: (name: string, handler: () => void) => {
      windowEvents.set(name, handler);
      return Promise.resolve(() => undefined);
    },
  }),
}));

const STEAM = "data:image/png;base64,STEAM";

beforeEach(() => {
  resetFake(invoke);
  fake.bar = { ...fake.bar, tray: TRAY };
  fake.trayImages = { "img-steam": STEAM };
});
afterEach(cleanup);

const sent = () => sentBy(invoke).filter((call) => call[0] !== "tray_image" && call[0] !== "app_icon");
const chevron = () => screen.getByRole("button", { name: /^Icônes masquées/ });

test("chevron shows the hidden count and opens the compact list", async () => {
  await renderBar();
  expect(chevron().getAttribute("aria-label")).toBe("Icônes masquées (2)");
  expect(chevron().textContent).toBe("2");
  expect(chevron().getAttribute("aria-expanded")).toBe("false");
  fireEvent.click(chevron());
  const list = await screen.findByRole("menu", { name: "Icônes masquées" });
  expect(chevron().getAttribute("aria-expanded")).toBe("true");
  expect(list.querySelectorAll('[role="menuitem"]')).toHaveLength(2);
  expect(sent()).toEqual([["bar_panel", { open: true }]]);
  fireEvent.click(chevron());
  expect(screen.queryByRole("menu")).toBeNull();
  expect(sent()).toEqual([
    ["bar_panel", { open: true }],
    ["bar_panel", { open: false }],
  ]);
});

test("with every icon pinned the chevron shows 0 and opens nothing", async () => {
  fake.bar = { ...fake.bar, tray: { pinned: [...TRAY.pinned, ...TRAY.hidden], hidden: [] } };
  await renderBar();
  expect(chevron().getAttribute("aria-label")).toBe("Icônes masquées (0)");
  fireEvent.click(chevron());
  expect(screen.queryByRole("menu")).toBeNull();
  expect(sent()).toEqual([]);
});

test("list rows have icon, name and grip, no other text", async () => {
  await renderBar();
  fireEvent.click(chevron());
  const list = await screen.findByRole("menu");
  const rows = Array.from(list.querySelectorAll('[role="menuitem"]'));
  expect(rows.map((row) => row.textContent)).toEqual(["Steam", "Keystone"]);
  expect(list.textContent).toBe("SteamKeystone");
  for (const row of rows) expect(row.querySelector(".berth-tray-grip")).not.toBeNull();
  await waitFor(() => expect(rows[0]?.querySelector(`img[src="${STEAM}"]`)).not.toBeNull());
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

test("a left click in the list closes the list before it is forwarded", async () => {
  await renderBar();
  fireEvent.click(chevron());
  fireEvent.click(await screen.findByRole("menuitem", { name: "Steam" }), { detail: 1 });
  expect(screen.queryByRole("menu")).toBeNull();
  expect(sent()).toEqual([
    ["bar_panel", { open: true }],
    ["bar_panel", { open: false }],
    ["tray_click", { key: "guid:{57ea}", button: "left" }],
  ]);
});

test("a right click in the list keeps it open through the application's menu", async () => {
  await renderBar();
  fireEvent.click(chevron());
  const steam = await screen.findByRole("menuitem", { name: "Steam" });
  steam.focus();
  fireEvent.contextMenu(steam);
  // The application's menu takes the keyboard: the list stays.
  fireEvent.blur(window);
  expect(screen.getByRole("menu", { name: "Icônes masquées" })).toBeTruthy();
  expect(sent()).toEqual([
    ["bar_panel", { open: true }],
    ["tray_click", { key: "guid:{57ea}", button: "right" }],
  ]);
  // Back in the bar, arrows and Escape work again, and a later loss of the keyboard closes.
  fireEvent.focus(window);
  fireEvent.keyDown(steam, { key: "ArrowDown" });
  expect(document.activeElement?.textContent).toContain("Keystone");
  fireEvent.keyDown(document.activeElement as Element, { key: "Escape" });
  expect(screen.queryByRole("menu")).toBeNull();
  fireEvent.click(chevron());
  await screen.findByRole("menu", { name: "Icônes masquées" });
  fireEvent.blur(window);
  expect(screen.queryByRole("menu")).toBeNull();
});

test("a held list lets go once the application's menu ends elsewhere", async () => {
  await renderBar();
  fireEvent.click(chevron());
  const steam = await screen.findByRole("menuitem", { name: "Steam" });
  fireEvent.contextMenu(steam);
  fireEvent.blur(window);
  expect(screen.getByRole("menu", { name: "Icônes masquées" })).toBeTruthy();
  // Windows gives the keyboard to another window and never back: Rust folds the panel.
  act(() => windowEvents.get("bar-panel-folded")?.());
  expect(screen.queryByRole("menu")).toBeNull();
  expect(sent().at(-1)).toEqual(["bar_panel", { open: false }]);
});

test("the hold covers one loss of the keyboard only", async () => {
  await renderBar();
  fireEvent.click(chevron());
  fireEvent.contextMenu(await screen.findByRole("menuitem", { name: "Steam" }));
  fireEvent.blur(window);
  fireEvent.blur(window);
  expect(screen.queryByRole("menu")).toBeNull();
});

test("Alt+ArrowUp pins, Alt+ArrowDown hides, Enter clicks", async () => {
  await renderBar();
  const discord = screen.getByRole("button", { name: "Discord" });
  expect(discord.getAttribute("aria-keyshortcuts")).toContain("Alt+ArrowDown");
  expect(discord.getAttribute("aria-description")).toBeTruthy();
  fireEvent.keyDown(discord, { key: "ArrowDown", altKey: true });
  // Shift+F10 and the Menu key reach the icon as the browser's `contextmenu` event.
  fireEvent.contextMenu(discord);

  fireEvent.keyDown(chevron(), { key: "ArrowDown" });
  const steam = await screen.findByRole("menuitem", { name: "Steam" });
  expect(steam.getAttribute("aria-keyshortcuts")).toContain("Alt+ArrowUp");
  await waitFor(() => expect(document.activeElement).toBe(steam));
  fireEvent.keyDown(steam, { key: "ArrowUp", altKey: true });
  expect(document.activeElement).toBe(steam);
  fireEvent.keyDown(steam, { key: "Enter" });
  expect(screen.queryByRole("menu")).toBeNull();
  expect(sent()).toEqual([
    ["tray_pin", { key: "guid:{d15c0}", pinned: false }],
    ["tray_click", { key: "guid:{d15c0}", button: "right" }],
    ["bar_panel", { open: true }],
    ["tray_pin", { key: "guid:{57ea}", pinned: true }],
    ["bar_panel", { open: false }],
    ["tray_click", { key: "guid:{57ea}", button: "left" }],
  ]);
});

test("an icon without image shows the placeholder", async () => {
  await renderBar();
  const discord = screen.getByRole("button", { name: "Discord" });
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("tray_image", { id: "img-discord" }));
  // `tray_image` answered null for Discord: the placeholder stays.
  expect(discord.querySelector("img")).toBeNull();
  expect(discord.querySelector(".berth-tray-placeholder")).not.toBeNull();
  fireEvent.click(chevron());
  const keystone = await screen.findByRole("menuitem", { name: "Keystone" });
  expect(keystone.querySelector(".berth-tray-placeholder")).not.toBeNull();
  expect(invoke.mock.calls.filter((call) => call[0] === "tray_image")).toEqual([
    ["tray_image", { id: "img-discord" }],
    ["tray_image", { id: "img-steam" }],
  ]);
});

test("a click on a pinned icon closes an open bar menu before it is forwarded", async () => {
  await renderBar();
  fireEvent.click(screen.getByRole("button", { name: "Bloc-notes" }));
  await screen.findByRole("menu");
  const discord = screen.getByRole("button", { name: "Discord" });
  fireEvent.pointerDown(discord, { button: 0, clientX: 100, clientY: 10 });
  fireEvent.pointerUp(discord, { clientX: 100, clientY: 10 });
  fireEvent.click(discord, { detail: 1 });
  expect(screen.queryByRole("menu")).toBeNull();
  expect(sent()).toEqual([
    ["bar_panel", { open: true }],
    ["bar_panel", { open: false }],
    ["tray_click", { key: "guid:{d15c0}", button: "left" }],
  ]);
});

test("a right click on a pinned icon closes an open bar menu before it is forwarded", async () => {
  await renderBar();
  fireEvent.click(screen.getByRole("button", { name: "Aide" }));
  await screen.findByRole("menu");
  // No press first: the keyboard's Shift+F10 reaches the icon as `contextmenu` alone.
  fireEvent.contextMenu(screen.getByRole("button", { name: "Discord" }));
  expect(screen.queryByRole("menu")).toBeNull();
  expect(sent()).toEqual([
    ["bar_panel", { open: true }],
    ["bar_panel", { open: false }],
    ["tray_click", { key: "guid:{d15c0}", button: "right" }],
  ]);
});

test("an icon goes by the name Rust gives it, never its raw tooltip", async () => {
  fake.bar = {
    ...fake.bar,
    tray: { pinned: [], hidden: [...TRAY.hidden, { key: "exe:c:\\x.exe#1", tip: "", name: "", imageId: null }] },
  };
  await renderBar();
  fireEvent.click(chevron());
  const list = await screen.findByRole("menu", { name: "Icônes masquées" });
  const names = [...list.querySelectorAll(".berth-tray-name")].map((name) => name.textContent);
  expect(names).toEqual(["Steam", "Keystone", "Icône sans nom"]);
});
