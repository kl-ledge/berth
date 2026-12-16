// @vitest-environment jsdom
import { cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { fake, resetFake, sentBy, TRAY } from "../bar/testing";
import { listeners, renderPanel, type Handler } from "./testing";

const invoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, handler: Handler) => {
    listeners.set(name, handler);
    return Promise.resolve(() => undefined);
  },
}));
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({ listen: () => Promise.resolve(() => undefined) }),
}));

const STEAM = "data:image/png;base64,STEAM";

beforeEach(() => {
  resetFake(invoke);
  listeners.clear();
  fake.bar = { ...fake.bar, tray: TRAY };
  fake.trayImages = { "img-steam": STEAM };
});
afterEach(cleanup);

/** What the list sent: its clicks, pins and closes. */
const sent = () => sentBy(invoke).filter((call) => ["tray_click", "tray_pin", "close_panel"].includes(call[0] as string));

test("list rows have icon, name and grip, no other text", async () => {
  await renderPanel({ kind: "tray" });
  const list = screen.getByRole("menu", { name: "Icônes masquées" });
  const rows = Array.from(list.querySelectorAll('[role="menuitem"]'));
  expect(rows.map((row) => row.textContent)).toEqual(["Steam", "Keystone"]);
  expect(list.textContent).toBe("SteamKeystone");
  for (const row of rows) expect(row.querySelector(".berth-tray-grip")).not.toBeNull();
  await waitFor(() => expect(rows[0]?.querySelector(`img[src="${STEAM}"]`)).not.toBeNull());
  expect(rows[1]?.querySelector(".berth-tray-placeholder")).not.toBeNull();
});

test("an icon goes by the name Rust gives it, never its raw tooltip", async () => {
  fake.bar = { ...fake.bar, tray: { pinned: [], hidden: [...TRAY.hidden, { key: "exe:c:\\x.exe#1", tip: "", name: "", imageId: null }] } };
  await renderPanel({ kind: "tray" });
  const names = [...document.querySelectorAll(".berth-tray-name")].map((name) => name.textContent);
  expect(names).toEqual(["Steam", "Keystone", "Icône sans nom"]);
});

test("a left click in the list closes the list before it is forwarded", async () => {
  await renderPanel({ kind: "tray" });
  fireEvent.click(screen.getByRole("menuitem", { name: "Steam" }), { detail: 1 });
  expect(screen.queryByRole("menu")).toBeNull();
  expect(sent()).toEqual([
    ["close_panel", { choice: "dismiss", count: expect.any(Number) }],
    ["tray_click", { key: "guid:{57ea}", button: "left" }],
  ]);
});

test("a right click in the list keeps it open: Rust holds it through the application's menu", async () => {
  await renderPanel({ kind: "tray" });
  const steam = screen.getByRole("menuitem", { name: "Steam" });
  fireEvent.contextMenu(steam);
  expect(screen.getByRole("menu", { name: "Icônes masquées" })).toBeTruthy();
  expect(sent()).toEqual([["tray_click", { key: "guid:{57ea}", button: "right" }]]);
});

test("Alt+ArrowUp pins, Enter clicks", async () => {
  await renderPanel({ kind: "tray" }, true);
  const steam = screen.getByRole("menuitem", { name: "Steam" });
  expect(steam.getAttribute("aria-keyshortcuts")).toContain("Alt+ArrowUp");
  await waitFor(() => expect(document.activeElement).toBe(steam));
  fireEvent.keyDown(steam, { key: "ArrowUp", altKey: true });
  expect(document.activeElement).toBe(steam);
  fireEvent.keyDown(steam, { key: "Enter" });
  expect(screen.queryByRole("menu")).toBeNull();
  expect(sent()).toEqual([
    ["tray_pin", { key: "guid:{57ea}", pinned: true }],
    ["close_panel", { choice: "dismiss", count: expect.any(Number) }],
    ["tray_click", { key: "guid:{57ea}", button: "left" }],
  ]);
});

/** Presses on `row`, moves it 10 px, then releases it at `y` in the window. */
function dragTo(row: Element, y: number) {
  fireEvent.pointerDown(row, { button: 0, clientX: 100, clientY: 10 });
  fireEvent.pointerMove(row, { clientX: 110, clientY: 10 });
  fireEvent.pointerMove(document, { clientX: 110, clientY: y });
  fireEvent.pointerUp(document, { clientX: 110, clientY: y });
  fireEvent.click(document.body, { detail: 1 });
}

test("a row dragged up out of the panel, onto the bar above it, is pinned", async () => {
  await renderPanel({ kind: "tray" });
  dragTo(screen.getByRole("menuitem", { name: "Steam" }), -12);
  expect(sent()).toEqual([["tray_pin", { key: "guid:{57ea}", pinned: true }]]);
});

test("a row dropped back inside the panel stays hidden", async () => {
  await renderPanel({ kind: "tray" });
  dragTo(screen.getByRole("menuitem", { name: "Steam" }), 40);
  expect(sent()).toEqual([]);
});
