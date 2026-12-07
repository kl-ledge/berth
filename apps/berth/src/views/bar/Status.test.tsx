// @vitest-environment jsdom
import { cleanup, fireEvent, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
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
});
afterEach(() => {
  cleanup();
  window.history.replaceState(null, "", "/");
});

const button = () => screen.getByRole("button", { name: "Centre de contrôle : volume 65 %, réseau par câble" });

test("the status group is one button that opens and closes the control center", async () => {
  await renderBar();
  const group = screen.getByRole("group", { name: "État du système" });
  expect(group.querySelectorAll("button")).toHaveLength(1);
  expect(button().getAttribute("aria-haspopup")).toBe("dialog");
  expect(button().getAttribute("aria-expanded")).toBe("false");

  fireEvent.click(button());
  expect(sentBy(invoke)).toContainEqual(["bar_panel", { open: true }]);
  expect(screen.getByRole("dialog", { name: "Centre de contrôle" })).toBeTruthy();
  expect(button().getAttribute("aria-expanded")).toBe("true");

  fireEvent.pointerDown(button());
  fireEvent.click(button());
  expect(sentBy(invoke)).toContainEqual(["bar_panel", { open: false }]);
  expect(screen.queryByRole("dialog")).toBeNull();
});

test("↓ opens it from the keyboard; Escape closes it and gives the focus back", async () => {
  await renderBar();
  button().focus();
  fireEvent.keyDown(button(), { key: "ArrowDown" });
  const dialog = screen.getByRole("dialog", { name: "Centre de contrôle" });
  expect(dialog.contains(document.activeElement)).toBe(true);
  expect(document.activeElement).not.toBe(dialog);
  fireEvent.keyDown(document.activeElement as HTMLElement, { key: "Escape" });
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(document.activeElement).toBe(button());
});

test("the brightness is the one of the bar's own monitor", async () => {
  window.history.replaceState(null, "", `/?view=bar&monitor=${encodeURIComponent("\\\\?\\DISPLAY#2")}`);
  await renderBar();
  fireEvent.click(button());
  expect(screen.getByRole<HTMLInputElement>("slider", { name: "Luminosité" }).value).toBe("55");
});

test("without an entry for its monitor, the brightness is still being read", async () => {
  window.history.replaceState(null, "", "/?view=bar&monitor=gone");
  await renderBar();
  fireEvent.click(button());
  expect(screen.getByRole<HTMLInputElement>("slider", { name: "Luminosité" }).disabled).toBe(true);
  expect(screen.getByText("Lecture…")).toBeTruthy();
});

test("the pictograms follow the readouts; no battery, no battery pictogram", async () => {
  fake.bar = { ...fake.bar, status: { ...CONTROL_STATUS, volume: { percent: 0, muted: true }, network: { kind: "wifi", bars: 2 } } };
  await renderBar();
  const group = screen.getByRole("group", { name: "État du système" });
  expect(group.querySelector('[data-icon="muted"]')).not.toBeNull();
  expect(group.querySelector('[data-icon="wifi"]')).not.toBeNull();
  expect(group.querySelector('[data-icon="battery"]')).toBeNull();
  cleanup();
  fake.bar = { ...fake.bar, status: { ...CONTROL_STATUS, battery: { percent: 80, charging: false } } };
  await renderBar();
  expect(screen.getByRole("button", { name: /, batterie 80 %$/ }).querySelector('[data-icon="battery"]')).not.toBeNull();
});

test("a Settings page opened from the panel folds it without giving the foreground back", async () => {
  await renderBar();
  for (const name of ["Mélangeur de volume", "Réseau"]) {
    fireEvent.click(button());
    invoke.mockClear();
    fireEvent.click(screen.getByRole("button", { name: new RegExp(`^${name}`) }));
    expect(sentBy(invoke).map(([command, args]) => [command, args])).toEqual([
      ["open_system_page", expect.anything()],
      ["bar_panel", { open: false, giveBack: false }],
    ]);
    expect(screen.queryByRole("dialog")).toBeNull();
  }
});
