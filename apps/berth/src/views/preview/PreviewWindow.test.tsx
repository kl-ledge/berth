// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";
import type { PreviewContent } from "../../lib/ipc";

type Handler = (event: { payload: unknown }) => void;
const handlers = new Map<string, Handler>();
/** The preview window's own event listeners, by event name. */
const windowHandlers = new Map<string, Handler>();
let surface = "opaque";
const invoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, h: Handler) => {
    handlers.set(name, h);
    return Promise.resolve(() => undefined);
  },
}));

vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({
    listen: (name: string, h: Handler) => {
      windowHandlers.set(name, h);
      return Promise.resolve(() => undefined);
    },
  }),
}));

import previewCss from "./preview.css?inline";
import { glassRadius } from "../../lib/surface";
import { PreviewWindow } from "./PreviewWindow";

const content = (over: Partial<PreviewContent> = {}): PreviewContent => ({
  opening: 1,
  session: 1,
  name: "Google Chrome",
  iconId: "chrome",
  maxHeight: 600,
  layout: { kind: "cards", width: 220 },
  windows: [
    { id: 7, title: "Gmail", current: true, source: { width: 1600, height: 1000 } },
    { id: 8, title: "GitHub", current: false, source: null },
  ],
  ...over,
});

let pending: PreviewContent | null;

beforeEach(() => {
  handlers.clear();
  windowHandlers.clear();
  surface = "opaque";
  delete document.documentElement.dataset.surface;
  pending = content();
  invoke.mockReset();
  invoke.mockImplementation((name: string) => {
    if (name === "get_snapshot") return Promise.resolve({ ...fixture, settings: { ...fixture.settings, surface } });
    if (name === "popup_glass") return Promise.resolve(false);
    if (name === "preview_content") return Promise.resolve(pending);
    if (name === "dock_icon") return Promise.resolve("data:image/png;base64,AAAA");
    return Promise.resolve(undefined);
  });
});

afterEach(cleanup);

const calls = (name: string) => invoke.mock.calls.filter((call) => call[0] === name).map((call) => call[1] as Record<string, unknown>);

test("draws one card per window, the one in front marked", async () => {
  render(<PreviewWindow />);
  const group = await screen.findByRole("group", { name: "Fenêtres de Google Chrome" });
  const buttons = within(group).getAllByRole("button", { name: /^(Gmail|GitHub)$/ });
  expect(buttons.map((button) => button.textContent)).toEqual(["Gmail", "GitHub"]);
  expect(buttons.map((button) => button.getAttribute("aria-current"))).toEqual(["true", null]);
  expect(buttons.every((button) => button.tabIndex === -1)).toBe(true);
});

test("a window without an image shows the app's icon", async () => {
  render(<PreviewWindow />);
  const second = await screen.findByRole("button", { name: "GitHub" });
  await waitFor(() => expect(second.querySelector("img")?.getAttribute("src")).toBe("data:image/png;base64,AAAA"));
  expect(calls("dock_icon")).toEqual([{ id: "chrome" }]);
});

test("reports the opening and one shot per image", async () => {
  render(<PreviewWindow />);
  await waitFor(() => expect(calls("preview_ready")).toHaveLength(1));
  const [ready] = calls("preview_ready");
  expect(ready?.opening).toBe(1);
  expect(ready?.card).toEqual({ width: 0, height: 0 });
  const shots = ready?.shots as { id: number }[];
  expect(shots.map((shot) => shot.id)).toEqual([7]);
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(calls("preview_ready")).toHaveLength(1);
});

test("a click picks the window", async () => {
  render(<PreviewWindow />);
  fireEvent.click(await screen.findByRole("button", { name: "Gmail" }));
  expect(calls("preview_activate")).toEqual([{ id: 7 }]);
  expect(calls("preview_close_window")).toEqual([]);
});

test("the cross closes that window only", async () => {
  render(<PreviewWindow />);
  fireEvent.click(await screen.findByRole("button", { name: "Fermer Gmail" }));
  expect(calls("preview_close_window")).toEqual([{ id: 7 }]);
  expect(calls("preview_activate")).toEqual([]);
});

test("a press moves no focus", async () => {
  render(<PreviewWindow />);
  const button = await screen.findByRole("button", { name: "Gmail" });
  expect(fireEvent.mouseDown(button)).toBe(false);
});

test("a list shows titles without shots", async () => {
  pending = content({ layout: { kind: "list" } });
  render(<PreviewWindow />);
  await screen.findByRole("button", { name: "Gmail" });
  await waitFor(() => expect(calls("preview_ready")).toHaveLength(1));
  expect(calls("preview_ready")[0]?.shots).toEqual([]);
});

test("a list taller than the screen scrolls", async () => {
  pending = content({ layout: { kind: "list" }, maxHeight: 321 });
  render(<PreviewWindow />);
  const group = await screen.findByRole("group", { name: "Fenêtres de Google Chrome" });
  expect(group.style.maxHeight).toBe("321px");
});

test("a new content replaces the old one", async () => {
  render(<PreviewWindow />);
  await waitFor(() => expect(calls("preview_ready")).toHaveLength(1));
  act(() =>
    handlers.get("berth://preview")?.({
      payload: content({
        opening: 2,
        windows: [
          { id: 9, title: "Agenda", current: true, source: null },
          { id: 10, title: "Drive", current: false, source: null },
        ],
      }),
    }),
  );
  await waitFor(() => expect(calls("preview_ready")).toHaveLength(2));
  expect(calls("preview_ready")[1]?.opening).toBe(2);
  expect(screen.queryByRole("button", { name: "Gmail" })).toBeNull();
  expect(screen.getByRole("button", { name: "Agenda" })).toBeTruthy();
  expect(calls("preview_ready")[1]?.shots).toEqual([]);
});

test("a title is text, not markup", async () => {
  pending = content({
    windows: [
      { id: 1, title: "<b>x</b>", current: false, source: null },
      { id: 2, title: "y", current: false, source: null },
    ],
  });
  render(<PreviewWindow />);
  expect((await screen.findByRole("button", { name: "<b>x</b>" })).querySelector("b")).toBeNull();
});

test("a malformed event is ignored", async () => {
  render(<PreviewWindow />);
  await screen.findByRole("button", { name: "Gmail" });
  act(() => handlers.get("berth://preview")?.({ payload: 1 }));
  expect(screen.getByRole("button", { name: "Gmail" })).toBeTruthy();
});

test("the same opening sent again moves the mark and reports nothing more", async () => {
  render(<PreviewWindow />);
  await waitFor(() => expect(calls("preview_ready")).toHaveLength(1));
  const moved = content().windows.map((window) => ({ ...window, current: !window.current }));
  act(() => handlers.get("berth://preview")?.({ payload: content({ windows: moved }) }));
  await waitFor(() => expect(screen.getByRole("button", { name: "GitHub" }).getAttribute("aria-current")).toBe("true"));
  expect(screen.getByRole("button", { name: "Gmail" }).getAttribute("aria-current")).toBeNull();
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(calls("preview_ready")).toHaveLength(1);
});

test("an event that comes before the first answer wins over it", async () => {
  let answer: (value: PreviewContent) => void = () => undefined;
  invoke.mockImplementation((name: string) => {
    if (name === "get_snapshot") return Promise.resolve(fixture);
    if (name === "preview_content") return new Promise((resolve) => (answer = resolve));
    return Promise.resolve(undefined);
  });
  render(<PreviewWindow />);
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("preview_content"));
  const newer = content({
    opening: 2,
    windows: [
      { id: 9, title: "Agenda", current: true, source: null },
      { id: 10, title: "Drive", current: false, source: null },
    ],
  });
  act(() => handlers.get("berth://preview")?.({ payload: newer }));
  await act(async () => answer(content({ opening: 1 })));
  expect(screen.getByRole("button", { name: "Agenda" })).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Gmail" })).toBeNull();
  await waitFor(() => expect(calls("preview_ready").map((ready) => ready.opening)).toEqual([2]));
});

test("the root takes the surface and the card is see-through only while Rust says the glass is on", async () => {
  surface = "translucent";
  render(<PreviewWindow />);
  const group = await screen.findByRole("group", { name: "Fenêtres de Google Chrome" });
  await waitFor(() => expect(document.documentElement.dataset.surface).toBe("translucent"));
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("popup_glass"));
  expect(group.dataset.glass).toBeUndefined();
  act(() => windowHandlers.get("popup-glass")?.({ payload: true }));
  expect(group.dataset.glass).toBe("on");
  act(() => windowHandlers.get("popup-glass")?.({ payload: false }));
  expect(group.dataset.glass).toBeUndefined();
});

test("under glass the card sits at the window's corner, otherwise 8 px in for its shadow", async () => {
  const style = document.createElement("style");
  style.textContent = previewCss;
  document.head.append(style);
  surface = "translucent";
  render(<PreviewWindow />);
  const group = await screen.findByRole("group", { name: "Fenêtres de Google Chrome" });
  expect(getComputedStyle(group).left).toBe("8px");
  act(() => windowHandlers.get("popup-glass")?.({ payload: true }));
  expect(getComputedStyle(group).left).toBe("0px");
  expect(getComputedStyle(group).top).toBe("0px");
  // DWM rounds the window at 8 px: the card takes `glassRadius(100)`, not its own 16 px.
  expect(getComputedStyle(group).borderRadius).toBe(glassRadius(100));
  act(() => windowHandlers.get("popup-glass")?.({ payload: false }));
  expect(getComputedStyle(group).left).toBe("8px");
  expect(getComputedStyle(group).borderRadius).toBe("16px");
  style.remove();
});

/** The element the stylesheet animates the card from: the frame around it. */
const frameEl = () => document.querySelector<HTMLElement>("[data-popup-phase]");

test("the card rises from the dock inside a frame of its own", async () => {
  render(<PreviewWindow />);
  const group = await screen.findByRole("group", { name: "Fenêtres de Google Chrome" });
  expect(group.parentElement).toBe(frameEl());
  expect(frameEl()?.dataset.popupFrom).toBe("rise");
});

test("cards rise one after the other", async () => {
  pending = content({
    windows: [
      { id: 7, title: "Gmail", current: true, source: null },
      { id: 8, title: "GitHub", current: false, source: null },
      { id: 9, title: "Agenda", current: false, source: null },
    ],
  });
  render(<PreviewWindow />);
  await screen.findByRole("button", { name: "Agenda" });
  const cards = Array.from(document.querySelectorAll<HTMLElement>(".berth-preview-card"));
  expect(cards.map((card) => card.style.getPropertyValue("--i"))).toEqual(["0", "1", "2"]);
  expect(cards[0]?.style.width).toBe("220px");
});

test("a new opening is measured before it enters", async () => {
  const phases: (string | undefined)[] = [];
  invoke.mockImplementation((name: string) => {
    if (name === "get_snapshot") return Promise.resolve(fixture);
    if (name === "preview_content") return Promise.resolve(pending);
    if (name === "preview_ready") phases.push(frameEl()?.dataset.popupPhase);
    return Promise.resolve(undefined);
  });
  render(<PreviewWindow />);
  await waitFor(() => expect(phases).toEqual(["before"]));
  act(() => handlers.get("berth://popup-shown")?.({ payload: { x: 40, y: 200 } }));
  expect(frameEl()?.dataset.popupPhase).toBe("in");
  // The same opening sent again keeps the card where it is.
  act(() => handlers.get("berth://preview")?.({ payload: content() }));
  expect(frameEl()?.dataset.popupPhase).toBe("in");
  act(() => handlers.get("berth://preview")?.({ payload: content({ opening: 2, session: 2 }) }));
  await waitFor(() => expect(phases).toEqual(["before", "before"]));
});

test("a refreshed content does not re-enter", async () => {
  const phases: (string | undefined)[] = [];
  invoke.mockImplementation((name: string) => {
    if (name === "get_snapshot") return Promise.resolve(fixture);
    if (name === "preview_content") return Promise.resolve(pending);
    if (name === "preview_ready") phases.push(frameEl()?.dataset.popupPhase);
    return Promise.resolve(undefined);
  });
  render(<PreviewWindow />);
  await waitFor(() => expect(phases).toEqual(["before"]));
  act(() => handlers.get("berth://popup-shown")?.({ payload: { x: 40, y: 200 } }));
  const group = screen.getByRole("group", { name: "Fenêtres de Google Chrome" });
  expect(group.dataset.refreshed).toBeUndefined();
  // A window opened under the same hover: a new opening, measured where the card stands.
  const opened = [...content().windows, { id: 9, title: "Agenda", current: false, source: null }];
  act(() => handlers.get("berth://preview")?.({ payload: content({ opening: 2, windows: opened }) }));
  await waitFor(() => expect(phases).toEqual(["before", "in"]));
  expect(frameEl()?.dataset.popupPhase).toBe("in");
  expect(calls("preview_ready").map((ready) => ready.opening)).toEqual([1, 2]);
  // Its cards are already there: none of them rises again.
  expect(group.dataset.refreshed).toBe("true");
  // Another hover enters anew.
  act(() => handlers.get("berth://preview")?.({ payload: content({ opening: 3, session: 2 }) }));
  await waitFor(() => expect(phases).toEqual(["before", "in", "before"]));
  expect(group.dataset.refreshed).toBeUndefined();
});

test.each([{ kind: "cards", width: 220 } as const, { kind: "list" } as const])(
  "the pointer on a window of the $kind asks for it at full size",
  async (layout) => {
    pending = content({ layout });
    render(<PreviewWindow />);
    const [first, second] = [await screen.findByRole("button", { name: "Gmail" }), screen.getByRole("button", { name: "GitHub" })];
    const cards = [first, second].map((button) => button.closest<HTMLElement>(".berth-preview-card") as HTMLElement);
    fireEvent.pointerEnter(cards[0] as HTMLElement);
    fireEvent.pointerLeave(cards[0] as HTMLElement);
    fireEvent.pointerEnter(cards[1] as HTMLElement);
    expect(calls("preview_peek")).toEqual([{ id: 7 }, { id: null }, { id: 8 }]);
    expect(calls("preview_activate")).toEqual([]);
  },
);
