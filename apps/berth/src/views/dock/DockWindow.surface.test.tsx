// @vitest-environment jsdom
import { act, cleanup, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { fake, renderDock, resetFake, snapshotNow } from "./testing";

type Handler = (event: { payload: unknown }) => void;
/** The dock window's own event listeners, by event name. */
const windowEvents = new Map<string, Handler>();
const invoke = vi.fn();
let pushSnapshot: Handler | undefined;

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
  for (const name of ["surface", "theme", "bare"]) delete document.documentElement.dataset[name];
});
afterEach(cleanup);

const shellOf = (container: HTMLElement) => container.querySelector(".berth-dock-shell") as HTMLElement;

test("the shell asks for no glass", async () => {
  await renderDock();
  expect(invoke.mock.calls.some((call) => call[0] === "dock_glass")).toBe(false);
  expect([...windowEvents.keys()]).not.toContain("dock-glass");
});

test("the shell reports its rectangle to Rust: the cursor watch needs it", async () => {
  await renderDock();
  await waitFor(() =>
    expect(invoke).toHaveBeenCalledWith("dock_shell", {
      rect: { x: 0, y: 0, width: 0, height: 0, viewHeight: window.innerHeight, ratio: window.devicePixelRatio || 1 },
      stamp: { session: expect.any(String), seq: expect.any(Number) },
    }),
  );
});

test("the shell keeps reporting its changes", async () => {
  const { container } = await renderDock();
  await waitFor(() => expect(invoke.mock.calls.some((call) => call[0] === "dock_shell")).toBe(true));
  const shell = shellOf(container);
  shell.getBoundingClientRect = () => ({ left: 20, width: 203, top: 4, height: 58, right: 223, bottom: 62, x: 20, y: 4, toJSON: () => ({}) });
  act(() => {
    window.dispatchEvent(new Event("resize"));
  });
  await waitFor(() =>
    expect(invoke).toHaveBeenCalledWith("dock_shell", {
      rect: { x: 20, y: 4, width: 203, height: 58, viewHeight: window.innerHeight, ratio: window.devicePixelRatio || 1 },
      stamp: { session: expect.any(String), seq: expect.any(Number) },
    }),
  );
});

test("the dock fades by its own transparency, down to no background, in the Theme setting's theme", async () => {
  Object.assign(fake, { theme: "light", worn: { topbar: 0, widgets: 0, dock: 60, windows: 0 } });
  await renderDock();
  const root = document.documentElement;
  const seen = () => [root.style.getPropertyValue("--t"), root.dataset["fade"], root.hasAttribute("data-bare"), root.dataset.theme];
  expect(seen()).toEqual(["0.6", "far", false, "light"]);
  fake.worn = { topbar: 0, widgets: 0, dock: 100, windows: 0 };
  act(() => pushSnapshot?.({ payload: snapshotNow() }));
  expect(seen()).toEqual(["1", undefined, true, "light"]);
  fake.worn = { topbar: 100, widgets: 100, dock: 0, windows: 100 };
  act(() => pushSnapshot?.({ payload: snapshotNow() }));
  expect(seen()).toEqual(["0", undefined, false, "light"]);
  expect(root.dataset.surface).toBeUndefined();
});
