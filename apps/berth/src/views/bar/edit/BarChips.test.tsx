// @vitest-environment jsdom
import { act, cleanup, fireEvent, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { PanelTarget, WidgetKind } from "../../../lib/snapshot";
import { fake, renderBar, resetFake, sentBy, snapshotOf, withPanel } from "../testing";

import { VACATION, withBar } from "../testingLine";

type Handler = (event: { payload: unknown }) => void;
let pushSnapshot: Handler | undefined;
const invoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (_name: string, handler: Handler) => {
    pushSnapshot = handler;
    return Promise.resolve(() => undefined);
  },
}));
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({ listen: () => Promise.resolve(() => undefined) }),
}));

/** The editor's target. */
const EDIT: PanelTarget = { kind: "barEdit" };

/** Where the browser lays the chips and the zone out, in viewport px: 12 px padding, 8 px gap. */
const RECTS: Record<string, [number, number]> = { music: [12, 222], system: [230, 380], network: [388, 488], zone: [0, 440] };

/** A box from `left` to `right`, 24 px high. */
const box = (left: number, right: number) =>
  ({ x: left, y: 4, left, top: 4, right, bottom: 28, width: right - left, height: 24, toJSON: () => ({}) }) as DOMRect;

beforeEach(() => {
  resetFake(invoke);
  fake.bar = withPanel(EDIT);
  fake.barWidgets = ["music", "system"];
  document.documentElement.dataset.motion = "full";
  Element.prototype.setPointerCapture = () => undefined;
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (this: HTMLElement) {
    const key = this.classList.contains("berth-bar-widgets") ? "zone" : (this.dataset.kind ?? "");
    const rect = RECTS[key];
    return rect ? box(rect[0], rect[1]) : box(0, 0);
  });
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.restoreAllMocks();
});

/** The bar's widget zone. */
const zone = () => screen.getByRole("group", { name: "Widgets de la barre" });
/** The chips, in the order they are laid out (flex `order`, the DOM order between equals). */
const chips = () =>
  [...document.querySelectorAll<HTMLElement>(".berth-chip")]
    .map((el, dom) => ({ el, dom }))
    .sort((a, b) => Number(a.el.style.order || 0) - Number(b.el.style.order || 0) || a.dom - b.dom)
    .map(({ el }) => el);
/** The chip of `kind`. */
const chip = (kind: string) => document.querySelector<HTMLElement>(`.berth-chip[data-kind="${kind}"]`) as HTMLElement;
/** The `set_bar_widgets` calls so far. */
const setCalls = () => sentBy(invoke).filter((call) => call[0] === "set_bar_widgets");
/** Rust publishes the bar of {@link fake} with these widgets. */
const publish = (barWidgets: WidgetKind[], bar = fake.bar) =>
  act(() => {
    fake.barWidgets = barWidgets;
    pushSnapshot?.({ payload: snapshotOf(bar) });
  });

/** Presses the music chip at `x`, then moves the pointer through `to`. */
function drag(x: number, to: number[]) {
  fireEvent.pointerDown(chip("music"), { button: 0, pointerId: 1, clientX: x, clientY: 16 });
  for (const at of to) fireEvent.pointerMove(chip("music"), { pointerId: 1, buttons: 1, clientX: at, clientY: 16 });
}

test("while the editor is open the widgets become chips in a dashed zone", async () => {
  await renderBar();
  const group = zone();
  expect(group.getAttribute("data-editing")).toBe("on");
  expect(group.hasAttribute("data-keeps-popup")).toBe(true);
  expect(chips().map((item) => item.dataset.kind)).toEqual(["music", "system"]);
  expect(within(group).getByRole("button", { name: "Retirer Musique" })).toBeTruthy();
  expect(within(group).getByRole("button", { name: "Retirer Système" })).toBeTruthy();
  expect(group.querySelector("[aria-haspopup]")).toBeNull();
  expect(group.querySelector(".berth-bar-rule")).toBeNull();
});

test("music with nothing playing is a chip with its name", async () => {
  await renderBar();
  expect(within(chip("music")).getByText("Musique")).toBeTruthy();
});

test("another bar's editor leaves this bar as it is", async () => {
  fake.bar = { ...fake.bar, panel: { monitor: "other", target: EDIT } };
  fake.barWidgets = ["network", "system"];
  await renderBar();
  const group = zone();
  expect(group.hasAttribute("data-editing")).toBe(false);
  expect(chips()).toHaveLength(0);
  expect(within(group).getByRole("group", { name: "Réseau" })).toBeTruthy();
  expect(within(group).getByRole("group", { name: "Système" })).toBeTruthy();
  const buttons = within(group).getAllByRole("button");
  expect(buttons.map((button) => button.getAttribute("aria-label"))).toEqual(["Réseau", "Système"]);
  expect(buttons.every((button) => button.getAttribute("aria-haspopup") === "menu")).toBe(true);
});

test("the empty bar shows the zone alone", async () => {
  fake.barWidgets = [];
  await renderBar();
  expect(zone().getAttribute("data-editing")).toBe("on");
  expect(chips()).toHaveLength(0);
  expect(document.querySelector(".berth-bar")?.getAttribute("data-widgets")).toBe("on");
});

test("a press on a chip or its × does not close the editor, a press elsewhere on the strip does", async () => {
  await renderBar();
  fireEvent.pointerDown(chip("music"), { button: 0, pointerId: 1, clientX: 10 });
  fireEvent.pointerUp(chip("music"), { button: 0, pointerId: 1, clientX: 10 });
  fireEvent.pointerDown(screen.getByRole("button", { name: "Retirer Système" }), { button: 0 });
  fireEvent.pointerDown(zone(), { button: 0 });
  expect(sentBy(invoke).filter((call) => call[0] === "close_panel")).toEqual([]);
  fireEvent.pointerDown(document.querySelector(".berth-bar") as HTMLElement, { button: 0 });
  expect(sentBy(invoke).filter((call) => call[0] === "close_panel")).toEqual([["close_panel", { choice: "dismiss" }]]);
});

test("× removes the widget at once", async () => {
  await renderBar();
  vi.useFakeTimers();
  fireEvent.click(screen.getByRole("button", { name: "Retirer Musique" }));
  expect(setCalls()).toEqual([["set_bar_widgets", { kinds: ["system"] }]]);
});

test("dragging a chip past its neighbour's centre sends one new order on release", async () => {
  await renderBar();
  drag(100, [150, 300, 310]);
  expect(setCalls()).toEqual([]);
  fireEvent.pointerUp(chip("music"), { pointerId: 1, clientX: 310 });
  expect(setCalls()).toEqual([["set_bar_widgets", { kinds: ["system", "music"] }]]);
});

test("a drop in place sends nothing", async () => {
  await renderBar();
  drag(100, [120]);
  fireEvent.pointerUp(chip("music"), { pointerId: 1, clientX: 120 });
  expect(setCalls()).toEqual([]);
});

test("a cancelled drag sends nothing and puts the chips back", async () => {
  await renderBar();
  drag(100, [300]);
  expect(chips().map((item) => item.dataset.kind)).toEqual(["system", "music"]);
  fireEvent.pointerCancel(chip("music"), { pointerId: 1 });
  expect(setCalls()).toEqual([]);
  expect(chips().map((item) => item.dataset.kind)).toEqual(["music", "system"]);
});

test("the dragged chip is lifted over the ghost of its slot", async () => {
  await renderBar();
  drag(100, [150]);
  expect(chip("music").hasAttribute("data-dragging")).toBe(true);
  const ghosts = document.querySelectorAll<HTMLElement>(".berth-chip-ghost");
  expect(ghosts).toHaveLength(1);
  expect(ghosts[0]?.style.width).toBe("210px");
  fireEvent.pointerUp(chip("music"), { pointerId: 1, clientX: 150 });
  expect(chip("music").hasAttribute("data-dragging")).toBe(false);
  expect(document.querySelector(".berth-chip-ghost")).toBeNull();
});

test("an unknown kind in the settings survives a drag", async () => {
  fake.barWidgets = ["music", "system", "future-kind" as WidgetKind];
  await renderBar();
  drag(100, [150, 300, 310]);
  fireEvent.pointerUp(chip("music"), { pointerId: 1, clientX: 310 });
  expect(setCalls()).toEqual([["set_bar_widgets", { kinds: ["system", "music", "future-kind"] }]]);
});

test("the editor closing, for whatever reason, returns the bar to normal", async () => {
  fake.barWidgets = ["network", "system"];
  RECTS.network = [12, 222];
  try {
    await renderBar();
    fireEvent.pointerDown(chip("network"), { button: 0, pointerId: 1, clientX: 100 });
    fireEvent.pointerMove(chip("network"), { pointerId: 1, buttons: 1, clientX: 300 });
    expect(document.querySelector(".berth-chip-ghost")).not.toBeNull();
    for (const bar of [withPanel(null), withPanel({ kind: "clock" }), { ...fake.bar, panel: { monitor: "other", target: EDIT } }]) {
      publish(["network", "system"], withPanel(EDIT));
      publish(["network", "system"], bar);
      expect(zone().hasAttribute("data-editing")).toBe(false);
      expect(document.querySelector(".berth-chip, .berth-chip-ghost, [data-dragging]")).toBeNull();
      expect(within(zone()).getByRole("group", { name: "Réseau" })).toBeTruthy();
    }
    publish(["network", "system"], withPanel(EDIT));
    expect(document.querySelector(".berth-chip-ghost, [data-dragging]")).toBeNull();
    expect(chips().map((item) => item.dataset.kind)).toEqual(["network", "system"]);
    expect(setCalls()).toEqual([]);
  } finally {
    RECTS.network = [388, 488];
  }
});

test("a widget added from the drawer arrives, under full only", async () => {
  await renderBar();
  vi.useFakeTimers();
  publish(["music", "system", "network"]);
  expect(chip("network").hasAttribute("data-born")).toBe(true);
  expect(chip("music").hasAttribute("data-born")).toBe(false);
  act(() => vi.advanceTimersByTime(380));
  expect(chip("network").hasAttribute("data-born")).toBe(false);

  publish(["music", "system"]);
  document.documentElement.dataset.motion = "none";
  publish(["music", "system", "network"]);
  expect(chip("network").hasAttribute("data-born")).toBe(false);
});

test("a removed chip shrinks in place, under full only", async () => {
  await renderBar();
  vi.useFakeTimers();
  fireEvent.click(screen.getByRole("button", { name: "Retirer Musique" }));
  publish(["system"]);
  expect(chips().map((item) => item.dataset.kind)).toEqual(["music", "system"]);
  expect(chip("music").hasAttribute("data-leaving")).toBe(true);
  act(() => vi.advanceTimersByTime(160));
  expect(chips().map((item) => item.dataset.kind)).toEqual(["system"]);

  publish(["music", "system"]);
  document.documentElement.dataset.motion = "none";
  fireEvent.click(screen.getByRole("button", { name: "Retirer Musique" }));
  publish(["system"]);
  expect(chips().map((item) => item.dataset.kind)).toEqual(["system"]);
});

test("a dropped order Rust did not take gives way to the next snapshot's", async () => {
  await renderBar();
  drag(100, [300]);
  fireEvent.pointerUp(chip("music"), { pointerId: 1, clientX: 300 });
  expect(chips().map((item) => item.dataset.kind)).toEqual(["system", "music"]);
  publish(["music", "system"]);
  expect(chips().map((item) => item.dataset.kind)).toEqual(["music", "system"]);
});

test("a saved drop is not drawn again when the order later comes back to the old one", async () => {
  await renderBar();
  document.documentElement.dataset.motion = "none";
  drag(100, [300]);
  fireEvent.pointerUp(chip("music"), { pointerId: 1, clientX: 300 });
  publish(["system", "music"]);
  fireEvent.click(screen.getByRole("button", { name: "Retirer Système" }));
  publish(["music"]);
  publish(["music", "system"]);
  expect(chips().map((item) => item.dataset.kind)).toEqual(["music", "system"]);
});

test("a second drag back to the old order during a held drop sends it", async () => {
  await renderBar();
  const system = () => chip("system");
  fireEvent.pointerDown(system(), { button: 0, pointerId: 1, clientX: 300, clientY: 16 });
  fireEvent.pointerMove(system(), { pointerId: 1, buttons: 1, clientX: 20, clientY: 16 });
  fireEvent.pointerUp(system(), { pointerId: 1, clientX: 20 });
  expect(setCalls()).toEqual([["set_bar_widgets", { kinds: ["system", "music"] }]]);
  fireEvent.pointerDown(system(), { button: 0, pointerId: 1, clientX: 100, clientY: 16 });
  fireEvent.pointerMove(system(), { pointerId: 1, buttons: 1, clientX: 400, clientY: 16 });
  fireEvent.pointerUp(system(), { pointerId: 1, clientX: 400 });
  expect(setCalls()).toEqual([
    ["set_bar_widgets", { kinds: ["system", "music"] }],
    ["set_bar_widgets", { kinds: ["music", "system"] }],
  ]);
});

test("the dragged chip's node stays where it is while the drag reorders the chips", async () => {
  await renderBar();
  const music = chip("music");
  drag(100, [300]);
  expect(chips().map((item) => item.dataset.kind)).toEqual(["system", "music"]);
  expect(document.querySelector(".berth-chip")).toBe(music);
  expect(music.isConnected).toBe(true);
});

test("a capture lost while the button is still down is taken back and the drag goes on", async () => {
  await renderBar();
  const capture = vi.fn();
  Element.prototype.setPointerCapture = capture;
  drag(100, [300]);
  fireEvent.lostPointerCapture(chip("music"), { pointerId: 1, buttons: 1 });
  expect(capture).toHaveBeenCalledTimes(2);
  expect(chip("music").hasAttribute("data-dragging")).toBe(true);
  fireEvent.pointerMove(chip("music"), { pointerId: 1, buttons: 1, clientX: 310 });
  fireEvent.pointerUp(chip("music"), { pointerId: 1, clientX: 310 });
  expect(setCalls()).toEqual([["set_bar_widgets", { kinds: ["system", "music"] }]]);
});

test("a drag whose pointer capture is lost ends without sending", async () => {
  await renderBar();
  drag(100, [300]);
  fireEvent.lostPointerCapture(chip("music"), { pointerId: 1, buttons: 0 });
  expect(document.querySelector(".berth-chip-ghost, [data-dragging]")).toBeNull();
  expect(chips().map((item) => item.dataset.kind)).toEqual(["music", "system"]);
  fireEvent.pointerUp(chip("music"), { pointerId: 1, clientX: 300 });
  expect(setCalls()).toEqual([]);
});

test("at 125 % the ghost and the lift are in the strip's unzoomed px", async () => {
  fake.pct = 125;
  await renderBar();
  drag(100, [300]);
  // left 212; the slot after system is at 12 + 150 + 8 × 1.25 = 172.
  const ghost = document.querySelector<HTMLElement>(".berth-chip-ghost");
  expect(ghost?.style.left).toBe("137.6px");
  expect(ghost?.style.width).toBe("168px");
  expect(chip("music").style.getPropertyValue("--dx")).toBe("32px");
});

test("a chip dragged to the edge stops inside the zone's padding", async () => {
  await renderBar();
  // Held at 440 − 12 − 210 = 218 instead of 230; its slot after system is at 170.
  drag(100, [1000]);
  expect(chip("music").style.getPropertyValue("--dx")).toBe("48px");
});

test("× on the only chip empties the bar and leaves the zone", async () => {
  fake.barWidgets = ["system"];
  await renderBar();
  fireEvent.click(screen.getByRole("button", { name: "Retirer Système" }));
  expect(setCalls()).toEqual([["set_bar_widgets", { kinds: [] }]]);
  publish([]);
  expect(zone().getAttribute("data-editing")).toBe("on");
  expect(document.querySelector(".berth-bar")?.getAttribute("data-widgets")).toBe("on");
});

test("the chip of an installed widget is marked as the one that gives way", async () => {
  fake.external = [withBar(VACATION)];
  fake.barWidgets = ["music", "countdown"];
  await renderBar();
  expect(chips().map((one) => one.hasAttribute("data-external"))).toEqual([false, true]);
});
