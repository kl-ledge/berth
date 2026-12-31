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

test("the strip keeps its glass while a panel is open under it", async () => {
  fake.glass = true;
  const { container } = await renderBar();
  await waitFor(() => expect(stripOf(container).dataset.glass).toBe("on"));
  act(() => pushSnapshot?.({ payload: snapshotOf(withPanel({ kind: "berthMenu" })) }));
  expect(screen.getByRole("button", { name: "Menu Berth" }).getAttribute("aria-expanded")).toBe("true");
  expect(stripOf(container).dataset.glass).toBe("on");
  // The panel is drawn in its own window: none in the bar's.
  expect(document.querySelector(".berth-panel")).toBeNull();
});

test("the strip goes to its full base whenever Rust takes its acrylic off", async () => {
  fake.glass = true;
  const { container } = await renderBar();
  await waitFor(() => expect(stripOf(container).dataset.glass).toBe("on"));
  reportGlass(false);
  expect(stripOf(container).dataset.glass).toBeUndefined();
  reportGlass(true);
  expect(stripOf(container).dataset.glass).toBe("on");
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
