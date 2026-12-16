// @vitest-environment jsdom
import { cleanup, fireEvent, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { formatBarDate, formatBarTime } from "./Clock";
import { CONTROL_BRIGHTNESS, CONTROL_STATUS, fake, renderBar, resetFake, sentBy } from "./testing";

const invoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => undefined) }));
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({ listen: () => Promise.resolve(() => undefined) }),
}));

beforeEach(() => {
  resetFake(invoke);
  fake.bar = { ...fake.bar, status: CONTROL_STATUS, brightness: CONTROL_BRIGHTNESS };
  // Only the date is faked: findByRole keeps its real timers.
  vi.useFakeTimers({ now: new Date(2026, 11, 6, 14, 32, 10), toFake: ["Date"] });
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  window.history.replaceState(null, "", "/");
});

const clock = () => screen.getByRole("button", { name: /14:32/ });

test("formats the date as « dim. 6 déc. »", () => {
  expect(formatBarDate(new Date(2026, 11, 6, 14, 32))).toBe("dim. 6 déc.");
  expect(formatBarDate(new Date(2027, 0, 1, 0, 0))).toBe("ven. 1 janv.");
});

test("formats the time on 24 hours with two digits", () => {
  expect(formatBarTime(new Date(2026, 11, 6, 14, 32))).toBe("14:32");
  expect(formatBarTime(new Date(2026, 11, 6, 9, 5))).toBe("09:05");
});

test("the date and time are one button that opens and closes the clock panel", async () => {
  await renderBar();
  expect(clock().textContent).toBe("dim. 6 déc.14:32");
  expect(clock().querySelector("time")?.getAttribute("datetime")).toBe("2026-12-06T14:32");
  expect(clock().getAttribute("aria-haspopup")).toBe("dialog");
  expect(clock().getAttribute("aria-expanded")).toBe("false");

  fireEvent.click(clock());
  expect(sentBy(invoke)).toContainEqual(["bar_panel", { open: true }]);
  expect(screen.getByRole("dialog", { name: "Date et heure" }).style.top).toBe("38px");
  expect(clock().getAttribute("aria-expanded")).toBe("true");

  fireEvent.pointerDown(clock());
  fireEvent.click(clock());
  expect(sentBy(invoke)).toContainEqual(["bar_panel", { open: false }]);
  expect(screen.queryByRole("dialog")).toBeNull();
});

test("↓ opens it on « Mois précédent »; Escape closes it and gives the focus back", async () => {
  await renderBar();
  clock().focus();
  fireEvent.keyDown(clock(), { key: "ArrowDown" });
  screen.getByRole("dialog", { name: "Date et heure" });
  expect(document.activeElement).toBe(screen.getByRole("button", { name: "Mois précédent" }));
  fireEvent.keyDown(document.activeElement as HTMLElement, { key: "Escape" });
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(document.activeElement).toBe(clock());
});

test("opening it while the control center is open replaces the control center", async () => {
  await renderBar();
  fireEvent.click(screen.getByRole("button", { name: /^Centre de contrôle/ }));
  screen.getByRole("dialog", { name: "Centre de contrôle" });
  fireEvent.pointerDown(clock());
  fireEvent.click(clock());
  expect(screen.getAllByRole("dialog").map((dialog) => dialog.getAttribute("aria-label"))).toEqual(["Date et heure"]);
  expect(sentBy(invoke).filter(([name, args]) => name === "bar_panel" && (args as { open: boolean }).open)).toHaveLength(1);
});

test("at a bar scale of 110 %, the panel sits 41 px down", async () => {
  fake.pct = 110;
  await renderBar();
  fireEvent.click(clock());
  expect(screen.getByRole("dialog", { name: "Date et heure" }).style.top).toBe("41px");
});
