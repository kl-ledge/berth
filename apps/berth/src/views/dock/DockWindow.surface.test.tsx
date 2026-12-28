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

test("glass surfaces give the shell radius 8 and no pill shadow", async () => {
  fake.surface = "translucent";
  const { container } = await renderDock();
  const shell = shellOf(container);
  expect(document.documentElement.dataset.surface).toBe("translucent");
  expect(shell.dataset.shape).toBe("glass");
  expect(shell.style.getPropertyValue("--glass-radius")).toBe("8px");
});

test("opaque keeps the 22 px pill", async () => {
  const { container } = await renderDock();
  expect(document.documentElement.dataset.surface).toBe("opaque");
  expect(shellOf(container).dataset.shape).toBe("pill");
});

test("the shell is see-through only once Rust says the plate's acrylic is on", async () => {
  fake.surface = "translucent";
  const { container } = await renderDock();
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("dock_glass"));
  expect(shellOf(container).dataset.glass).toBeUndefined();
  act(() => windowEvents.get("dock-glass")?.({ payload: true }));
  expect(shellOf(container).dataset.glass).toBe("on");
  act(() => windowEvents.get("dock-glass")?.({ payload: false }));
  expect(shellOf(container).dataset.glass).toBeUndefined();
});

test("with the acrylic on, the shell reports its rectangle to Rust", async () => {
  fake.surface = "translucent";
  fake.glass = true;
  await renderDock();
  await waitFor(() =>
    expect(invoke).toHaveBeenCalledWith("dock_shell", {
      rect: { x: 0, y: 0, width: 0, height: 0, viewHeight: window.innerHeight, ratio: window.devicePixelRatio || 1 },
      stamp: { session: expect.any(String), seq: expect.any(Number) },
    }),
  );
});

test("under opaque the shell reports its rectangle too: the cursor watch needs it", async () => {
  await renderDock();
  await waitFor(() =>
    expect(invoke).toHaveBeenCalledWith("dock_shell", {
      rect: { x: 0, y: 0, width: 0, height: 0, viewHeight: window.innerHeight, ratio: window.devicePixelRatio || 1 },
      stamp: { session: expect.any(String), seq: expect.any(Number) },
    }),
  );
});

test("after the acrylic goes off, the shell keeps reporting its changes", async () => {
  fake.surface = "translucent";
  fake.glass = true;
  const { container } = await renderDock();
  await waitFor(() => expect(invoke.mock.calls.some((call) => call[0] === "dock_shell")).toBe(true));
  act(() => windowEvents.get("dock-glass")?.({ payload: false }));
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

test("a bare dock is the pill, dark and opaque whatever the theme and the slider, and goes back to them", async () => {
  Object.assign(fake, { surface: "translucent", theme: "light", bare: { topbar: false, widgets: false, dock: true } });
  const { container } = await renderDock();
  const root = document.documentElement;
  expect(root.hasAttribute("data-bare")).toBe(true);
  expect([root.dataset.theme, root.dataset.surface]).toEqual(["dark", "opaque"]);
  expect(shellOf(container).dataset.shape).toBe("pill");
  fake.bare = { topbar: false, widgets: false, dock: false };
  act(() => pushSnapshot?.({ payload: snapshotNow() }));
  expect(root.hasAttribute("data-bare")).toBe(false);
  expect([root.dataset.theme, root.dataset.surface]).toEqual(["light", "translucent"]);
  expect(shellOf(container).dataset.shape).toBe("glass");
});

test("a bare bar leaves the dock as it is", async () => {
  Object.assign(fake, { surface: "translucent", theme: "light", bare: { topbar: true, widgets: false, dock: false } });
  const { container } = await renderDock();
  const root = document.documentElement;
  expect(root.hasAttribute("data-bare")).toBe(false);
  expect([root.dataset.theme, root.dataset.surface]).toEqual(["light", "translucent"]);
  expect(shellOf(container).dataset.shape).toBe("glass");
});
