// @vitest-environment jsdom
import { act, cleanup, fireEvent, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { fake, renderBar, resetFake, sentBy, snapshotOf, TRAY } from "../testing";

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
const listZone = () => document.querySelector<HTMLElement>('.berth-tray-list[data-tray-zone="hidden"]');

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

test("dragging a list row onto the bar pins it and outlines the bar zone", async () => {
  const { container } = await renderBar();
  fireEvent.click(chevron());
  const steam = await screen.findByRole("menuitem", { name: "Steam" });
  const zone = pinnedZone(container);
  if (!zone) throw new Error("no pinned zone");
  expect(zone.dataset.drop).toBe("false");
  const release = dragFrom(steam, zone);
  expect(zone.dataset.drop).toBe("true");
  expect(listZone()?.dataset.drop).toBe("false");
  release();
  expect(zone.dataset.drop).toBe("false");
  expect(sent()).toEqual([["tray_pin", { key: "guid:{57ea}", pinned: true }]]);
});

test("dragging a bar icon onto the chevron hides it and outlines chevron and list", async () => {
  const { container } = await renderBar();
  fireEvent.click(chevron());
  await screen.findByRole("menu");
  const discord = screen.getByRole("button", { name: "Discord" });
  const release = dragFrom(discord, chevron());
  // Pressing a pinned icon keeps the list open, so that it can take the drop.
  expect(screen.getByRole("menu")).toBeTruthy();
  expect(chevron().dataset.drop).toBe("true");
  expect(listZone()?.dataset.drop).toBe("true");
  expect(pinnedZone(container)?.dataset.drop).toBe("false");
  release();
  expect(chevron().dataset.drop).toBe("false");
  expect(sent()).toEqual([["tray_pin", { key: "guid:{d15c0}", pinned: false }]]);
});

test("after a pinned icon is dragged into the list, Escape still closes the list", async () => {
  await renderBar();
  fireEvent.click(chevron());
  await screen.findByRole("menu");
  const discord = screen.getByRole("button", { name: "Discord" });
  discord.focus();
  dragFrom(discord, chevron())();
  // Rust hides it: the pinned button leaves the page with the focus, the row arrives.
  const tray = { pinned: [], hidden: [...TRAY.hidden, ...TRAY.pinned] };
  act(() => pushSnapshot?.({ payload: snapshotOf({ ...fake.bar, tray }) }));
  await screen.findByRole("menuitem", { name: "Discord" });
  expect(document.activeElement).toBe(screen.getByRole("menu"));
  fireEvent.keyDown(document.activeElement as Element, { key: "Escape" });
  expect(screen.queryByRole("menu")).toBeNull();
});

test("dropping a bar icon on the open list hides it too", async () => {
  await renderBar();
  fireEvent.click(chevron());
  const steam = await screen.findByRole("menuitem", { name: "Steam" });
  dragFrom(screen.getByRole("button", { name: "Discord" }), steam)();
  expect(sent()).toEqual([["tray_pin", { key: "guid:{d15c0}", pinned: false }]]);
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
