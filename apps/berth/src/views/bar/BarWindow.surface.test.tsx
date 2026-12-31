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

test("the strip asks for no glass", async () => {
  await renderBar();
  expect(invoke.mock.calls.some((call) => call[0] === "bar_glass")).toBe(false);
  expect([...windowEvents.keys()]).not.toContain("bar-glass");
});

test("an open panel is drawn in its own window, not in the bar's", async () => {
  await renderBar();
  act(() => pushSnapshot?.({ payload: snapshotOf(withPanel({ kind: "berthMenu" })) }));
  expect(screen.getByRole("button", { name: "Menu Berth" }).getAttribute("aria-expanded")).toBe("true");
  expect(document.querySelector(".berth-panel")).toBeNull();
});

/** Publishes the fake bar in the light theme, its parts as transparent as `worn` says. */
const publishWorn = (worn: Partial<Record<"topbar" | "widgets" | "dock" | "windows", number>>) =>
  act(() => {
    const snapshot = snapshotOf(fake.bar);
    const settings = { ...snapshot.settings, theme: "light", worn: { topbar: 0, widgets: 0, dock: 0, windows: 0, ...worn } };
    pushSnapshot?.({ payload: { ...snapshot, settings } });
  });

test("the bar fades by its own transparency, down to no background, in the Theme setting's theme", async () => {
  await renderBar();
  const root = document.documentElement;
  const seen = () => [root.style.getPropertyValue("--t"), root.dataset["fade"], root.hasAttribute("data-bare"), root.dataset.theme];
  publishWorn({ topbar: 60 });
  expect(seen()).toEqual(["0.6", "far", false, "light"]);
  publishWorn({ topbar: 100 });
  expect(seen()).toEqual(["1", undefined, true, "light"]);
  publishWorn({ widgets: 100, dock: 60, windows: 60 });
  expect(seen()).toEqual(["0", undefined, false, "light"]);
  // Windows' glass is for the menus and windows only.
  expect(root.dataset.surface).toBeUndefined();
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
