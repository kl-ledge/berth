// @vitest-environment jsdom
import { act, cleanup, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { fake, renderBar, resetFake, snapshotOf, withPanel } from "./testing";
import { BarWindow } from "./BarWindow";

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
  for (const name of ["surface", "theme", "bare"]) delete document.documentElement.dataset[name];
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

test("the strip stays the same, and asks for no glass, when the windows turn see-through", async () => {
  const { container } = await renderBar();
  publish("translucent");
  await waitFor(() => expect(document.documentElement.dataset.surface).toBe("opaque"));
  expect((container.querySelector(".berth-bar") as HTMLElement).dataset.glass).toBeUndefined();
  expect(invoke.mock.calls.some((call) => call[0] === "bar_glass")).toBe(false);
  expect([...windowEvents.keys()]).not.toContain("bar-glass");
});

test("an open panel is drawn in its own window, not in the bar's", async () => {
  await renderBar();
  act(() => pushSnapshot?.({ payload: snapshotOf(withPanel({ kind: "berthMenu" })) }));
  expect(screen.getByRole("button", { name: "Menu Berth" }).getAttribute("aria-expanded")).toBe("true");
  expect(document.querySelector(".berth-panel")).toBeNull();
});

/** Publishes the fake bar in the light theme at Transparence 100, with the parts of `bare` bare. */
const publishBare = (bare: Partial<Record<"topbar" | "widgets" | "dock", boolean>>) =>
  act(() => {
    const snapshot = snapshotOf(fake.bar);
    const settings = {
      ...snapshot.settings,
      theme: "light",
      surface: "translucent",
      glassPct: 100,
      bare: { topbar: false, widgets: false, dock: false, ...bare },
    };
    pushSnapshot?.({ payload: { ...snapshot, settings } });
  });

test("a bare bar is dark and opaque whatever the theme and the slider, and goes back to them", async () => {
  await renderBar();
  const root = document.documentElement;
  publishBare({ topbar: true });
  expect(root.hasAttribute("data-bare")).toBe(true);
  expect([root.dataset.theme, root.dataset.surface]).toEqual(["dark", "opaque"]);
  publishBare({});
  expect(root.hasAttribute("data-bare")).toBe(false);
  expect([root.dataset.theme, root.dataset.surface]).toEqual(["light", "opaque"]);
});

test("bare widgets and a bare dock leave the bar as it is", async () => {
  await renderBar();
  const root = document.documentElement;
  publishBare({ widgets: true, dock: true });
  expect(root.hasAttribute("data-bare")).toBe(false);
  expect([root.dataset.theme, root.dataset.surface]).toEqual(["light", "opaque"]);
});

test("no strip is painted before the first snapshot: a bare bar would flash a solid one", async () => {
  let answer: (() => void) | undefined;
  const routed = invoke.getMockImplementation()!;
  invoke.mockImplementation((cmd: string, args?: unknown) =>
    cmd === "get_snapshot" ? new Promise((resolve) => (answer = () => resolve(routed(cmd, args)))) : routed(cmd, args),
  );
  const { container } = render(<BarWindow />);
  await waitFor(() => expect(answer).toBeDefined());
  expect(container.querySelector(".berth-bar")).toBeNull();
  await act(async () => answer!());
  await waitFor(() => expect(container.querySelector(".berth-bar")).not.toBeNull());
});
