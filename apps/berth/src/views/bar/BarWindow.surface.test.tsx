// @vitest-environment jsdom
import { act, cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { fake, openMenu, renderBar, resetFake, snapshotOf } from "./testing";

type Handler = (event: { payload: unknown }) => void;
let pushSnapshot: Handler | undefined;
/** The bar window's own event listeners, by event name. */
const windowEvents = new Map<string, Handler>();
const invoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (_name: string, handler: Handler) => {
    pushSnapshot = handler;
    return Promise.resolve(() => undefined);
  },
}));
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({
    listen: (name: string, handler: Handler) => {
      windowEvents.set(name, handler);
      return Promise.resolve(() => undefined);
    },
  }),
}));

beforeEach(() => {
  resetFake(invoke);
  windowEvents.clear();
  delete document.documentElement.dataset.surface;
});
afterEach(cleanup);

/** Publishes a snapshot of the fake bar under `surface`, as Rust does after a change. */
const publish = (surface: string) =>
  act(() => {
    const snapshot = snapshotOf(fake.bar);
    pushSnapshot?.({ payload: { ...snapshot, settings: { ...snapshot.settings, surface } } });
  });

test("the bar window takes its surface from the snapshot", async () => {
  await renderBar();
  // The root takes it in a passive effect, which may run after the strip's first paint.
  await waitFor(() => expect(document.documentElement.dataset.surface).toBe("opaque"));
});

test("the bar follows a surface change without a relaunch", async () => {
  await renderBar();
  publish("liquid");
  await waitFor(() => expect(document.documentElement.dataset.surface).toBe("liquid"));
  publish("translucent");
  await waitFor(() => expect(document.documentElement.dataset.surface).toBe("translucent"));
});

test("an open panel switches surface with the bar and stays open", async () => {
  await renderBar();
  const menu = await openMenu("Menu Berth");
  expect(menu.classList.contains("berth-popup")).toBe(true);
  publish("liquid");
  await waitFor(() => expect(document.documentElement.dataset.surface).toBe("liquid"));
  expect(screen.getByRole("menu")).toBe(menu);
});

test("the menus and the control center wear the same panel material in every surface", async () => {
  await renderBar();
  expect((await openMenu("Menu Berth")).classList.contains("berth-panel")).toBe(true);
  fireEvent.click(screen.getByRole("button", { name: "Menu Berth" }));
  fireEvent.click(screen.getByRole("button", { name: /^Centre de contrôle/ }));
  const panel = screen.getByRole("dialog", { name: "Centre de contrôle" });
  for (const surface of ["liquid", "translucent", "opaque"]) {
    publish(surface);
    await waitFor(() => expect(document.documentElement.dataset.surface).toBe(surface));
    expect(screen.getByRole("dialog")).toBe(panel);
    expect(panel.classList.contains("berth-panel")).toBe(true);
  }
});

/** Rust reports whether this bar wears the acrylic, as `dress` does. */
const reportGlass = (on: boolean) => act(() => windowEvents.get("bar-glass")?.({ payload: on }));

const stripOf = (container: HTMLElement) => container.querySelector(".berth-bar") as HTMLElement;

test("the strip is see-through only once Rust says the acrylic is behind it", async () => {
  fake.glass = true;
  const { container } = await renderBar();
  await waitFor(() => expect(stripOf(container).dataset.glass).toBe("on"));
});

test("without the acrylic the strip stands on its full base", async () => {
  const { container } = await renderBar();
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("bar_glass"));
  expect(stripOf(container).dataset.glass).toBeUndefined();
});

test("after a panel closes the strip stays on its full base until the acrylic is back", async () => {
  fake.glass = true;
  const { container } = await renderBar();
  await waitFor(() => expect(stripOf(container).dataset.glass).toBe("on"));
  await openMenu("Menu Berth");
  reportGlass(false);
  expect(stripOf(container).dataset.glass).toBeUndefined();
  fireEvent.click(screen.getByRole("button", { name: "Menu Berth" }));
  expect(screen.queryByRole("menu")).toBeNull();
  expect(stripOf(container).dataset.glass).toBeUndefined();
  reportGlass(true);
  expect(stripOf(container).dataset.glass).toBe("on");
});
