// @vitest-environment jsdom
import { act, cleanup, fireEvent, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { fake, renderBar, resetFake, sentBy, snapshotOf, TRAY, withPanel } from "../testing";

const invoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
/** The snapshot listener the bar subscribed with. */
let pushSnapshot: ((event: { payload: unknown }) => void) | undefined;
vi.mock("@tauri-apps/api/event", () => ({
  listen: (_name: string, handler: (event: { payload: unknown }) => void) => {
    pushSnapshot = handler;
    return Promise.resolve(() => undefined);
  },
}));
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({ listen: () => Promise.resolve(() => undefined) }),
}));

beforeEach(() => {
  resetFake(invoke);
  fake.bar = { ...fake.bar, tray: TRAY };
});
afterEach(cleanup);

const sent = () => sentBy(invoke).filter((call) => call[0] === "tray_pin" || call[0] === "tray_click");
const chevron = () => screen.getByRole("button", { name: /^Icônes masquées/ });
const pinnedZone = (container: HTMLElement) => container.querySelector<HTMLElement>('[data-tray-zone="bar"]');

/** Presses on `from`, moves 10 px on it, then onto `to`, and returns a function that releases on `to`. */
function dragFrom(from: Element, to: Element): () => void {
  fireEvent.pointerDown(from, { button: 0, clientX: 100, clientY: 10 });
  fireEvent.pointerMove(from, { clientX: 110, clientY: 10 });
  fireEvent.pointerMove(to, { clientX: 300, clientY: 10 });
  return () => {
    fireEvent.pointerUp(to, { clientX: 300, clientY: 10 });
    // The click the browser sends after the release; a drag swallows it.
    fireEvent.click(to, { detail: 1 });
  };
}

test("dragging a bar icon onto the chevron hides it and outlines the chevron", async () => {
  const { container } = await renderBar();
  const discord = screen.getByRole("button", { name: "Discord" });
  const release = dragFrom(discord, chevron());
  expect(chevron().dataset.drop).toBe("true");
  expect(pinnedZone(container)?.dataset.drop).toBe("false");
  release();
  expect(chevron().dataset.drop).toBe("false");
  expect(sent()).toEqual([["tray_pin", { key: "guid:{d15c0}", pinned: false }]]);
});

/** Rust publishes the bar with its tray list open. */
const listOpen = () => act(() => pushSnapshot?.({ payload: snapshotOf(withPanel({ kind: "tray" })) }));

test("while the list is open, a bar icon dropped below the strip, onto the list, is hidden", async () => {
  await renderBar();
  listOpen();
  const discord = screen.getByRole("button", { name: "Discord" });
  fireEvent.pointerDown(discord, { button: 0, clientX: 100, clientY: 10 });
  fireEvent.pointerMove(discord, { clientX: 110, clientY: 10 });
  fireEvent.pointerMove(document, { clientX: 110, clientY: window.innerHeight + 40 });
  fireEvent.pointerUp(document, { clientX: 110, clientY: window.innerHeight + 40 });
  expect(sent()).toEqual([["tray_pin", { key: "guid:{d15c0}", pinned: false }]]);
});

test("while the list is open, a bar icon dropped below the strip beside the list changes nothing", async () => {
  await renderBar();
  // The list opens under the chevron, 220 px wide from its left edge.
  vi.spyOn(chevron(), "getBoundingClientRect").mockReturnValue(new DOMRect(300, 0, 40, 24));
  fireEvent.click(chevron(), { detail: 1 });
  listOpen();
  const discord = screen.getByRole("button", { name: "Discord" });
  const below = window.innerHeight + 40;
  for (const x of [299, 521]) {
    fireEvent.pointerDown(discord, { button: 0, clientX: 100, clientY: 10 });
    fireEvent.pointerMove(discord, { clientX: 110, clientY: 10 });
    fireEvent.pointerMove(document, { clientX: x, clientY: below });
    fireEvent.pointerUp(document, { clientX: x, clientY: below });
  }
  expect(sent()).toEqual([]);
  // Under the list itself, it is hidden.
  fireEvent.pointerDown(discord, { button: 0, clientX: 100, clientY: 10 });
  fireEvent.pointerMove(discord, { clientX: 110, clientY: 10 });
  fireEvent.pointerUp(document, { clientX: 400, clientY: below });
  expect(sent()).toEqual([["tray_pin", { key: "guid:{d15c0}", pinned: false }]]);
});

test("without the list, a bar icon dropped below the strip changes nothing", async () => {
  await renderBar();
  const discord = screen.getByRole("button", { name: "Discord" });
  fireEvent.pointerDown(discord, { button: 0, clientX: 100, clientY: 10 });
  fireEvent.pointerMove(discord, { clientX: 110, clientY: 10 });
  fireEvent.pointerUp(document, { clientX: 110, clientY: window.innerHeight + 40 });
  expect(sent()).toEqual([]);
});

test("pressing a pinned icon while the list is open keeps the list, which may take the drop", async () => {
  const { container } = await renderBar();
  listOpen();
  fireEvent.pointerDown(screen.getByRole("button", { name: "Discord" }), { button: 0, clientX: 100, clientY: 10 });
  expect(pinnedZone(container)?.hasAttribute("data-keeps-popup")).toBe(true);
  expect(sentBy(invoke).filter((call) => call[0] === "close_panel")).toEqual([]);
});

test("dropping outside any zone changes nothing", async () => {
  const { container } = await renderBar();
  const discord = screen.getByRole("button", { name: "Discord" });
  const clock = container.querySelector(".berth-bar-clock");
  if (!clock) throw new Error("no clock");
  dragFrom(discord, clock)();
  // Back on its own zone: nothing either, and no click.
  dragFrom(discord, discord)();
  expect(sent()).toEqual([]);
  expect(pinnedZone(container)?.dataset.drop).toBe("false");
});

test("Escape, blur or a cancelled pointer end the drag without a drop", async () => {
  const { container } = await renderBar();
  const discord = screen.getByRole("button", { name: "Discord" });
  const cancels: (() => void)[] = [
    () => fireEvent.keyDown(window, { key: "Escape" }),
    () => fireEvent.blur(window),
    () => fireEvent.pointerCancel(document),
  ];
  for (const cancel of cancels) {
    dragFrom(discord, chevron());
    expect(chevron().dataset.drop).toBe("true");
    cancel();
    expect(chevron().dataset.drop).toBe("false");
    // The old gesture's release handler is gone: this release drops nothing.
    fireEvent.pointerUp(chevron(), { clientX: 300, clientY: 10 });
  }
  // A new plain press and release on the chevron is no drop of the old drag either.
  fireEvent.pointerDown(chevron(), { button: 0, clientX: 300, clientY: 10 });
  fireEvent.pointerUp(chevron(), { clientX: 300, clientY: 10 });
  expect(sent()).toEqual([]);
  expect(pinnedZone(container)?.dataset.drop).toBe("false");
});

test("a right-button press moved 10 px starts no drag", async () => {
  await renderBar();
  const discord = screen.getByRole("button", { name: "Discord" });
  fireEvent.pointerDown(discord, { button: 2, clientX: 100, clientY: 10 });
  fireEvent.pointerMove(discord, { clientX: 110, clientY: 10 });
  fireEvent.pointerMove(chevron(), { clientX: 300, clientY: 10 });
  expect(chevron().dataset.drop).toBe("false");
  fireEvent.pointerUp(chevron(), { clientX: 300, clientY: 10 });
  expect(sent()).toEqual([]);
});
