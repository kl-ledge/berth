// @vitest-environment jsdom
import { act, cleanup, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";

type Handler = (event: { payload: unknown }) => void;
/** The menu window's own event listeners, by event name. */
const windowEvents = new Map<string, Handler>();
const invoke = vi.fn();
let surface = "opaque";

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => undefined) }));
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({
    listen: (name: string, handler: Handler) => {
      windowEvents.set(name, handler);
      return Promise.resolve(() => undefined);
    },
  }),
}));

import menuCss from "./menu.css?inline";
import { glassRadius } from "../../lib/surface";
import { MenuWindow } from "./MenuWindow";

beforeEach(() => {
  windowEvents.clear();
  surface = "opaque";
  delete document.documentElement.dataset.surface;
  invoke.mockReset();
  invoke.mockImplementation((name: string) => {
    if (name === "get_snapshot") return Promise.resolve({ ...fixture, settings: { ...fixture.settings, surface } });
    if (name === "popup_glass") return Promise.resolve(false);
    return Promise.resolve(undefined);
  });
});
afterEach(cleanup);

const glassOf = (container: HTMLElement) => container.querySelector(".berth-menu")?.closest("[data-glass]")?.getAttribute("data-glass");

test("the menu window takes its surface from the snapshot", async () => {
  surface = "translucent";
  render(<MenuWindow target={{ kind: "tile", id: 3 }} />);
  await waitFor(() => expect(document.documentElement.dataset.surface).toBe("translucent"));
});

test("the card is see-through only once Rust says the window's glass is on", async () => {
  surface = "translucent";
  const { container } = render(<MenuWindow target={{ kind: "tile", id: 3 }} />);
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("popup_glass"));
  await waitFor(() => expect(container.querySelector(".berth-menu")).not.toBeNull());
  expect(glassOf(container)).toBeUndefined();
  act(() => windowEvents.get("popup-glass")?.({ payload: true }));
  expect(glassOf(container)).toBe("on");
  act(() => windowEvents.get("popup-glass")?.({ payload: false }));
  expect(glassOf(container)).toBeUndefined();
});

test("under glass the card sits at the window's corner, otherwise 8 px in for its shadow", async () => {
  const style = document.createElement("style");
  style.textContent = menuCss;
  document.head.append(style);
  surface = "translucent";
  const { container } = render(<MenuWindow target={{ kind: "tile", id: 3 }} />);
  await waitFor(() => expect(container.querySelector(".berth-menu")).not.toBeNull());
  const card = container.querySelector(".berth-menu") as HTMLElement;
  expect(getComputedStyle(card).left).toBe("8px");
  act(() => windowEvents.get("popup-glass")?.({ payload: true }));
  expect(getComputedStyle(card).left).toBe("0px");
  expect(getComputedStyle(card).top).toBe("0px");
  // DWM rounds the window at 8 px: the card takes `glassRadius(100)`, not its own 12 px.
  expect(getComputedStyle(card).borderRadius).toBe(glassRadius(100));
  act(() => windowEvents.get("popup-glass")?.({ payload: false }));
  expect(getComputedStyle(card).left).toBe("8px");
  expect(getComputedStyle(card).borderRadius).toBe("12px");
  style.remove();
});
