// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";
import gripCss from "./grip.css?inline";

type Handler = (event: { payload: unknown }) => void;
const handlers = new Map<string, Handler>();
const invoke = vi.fn();
/** Lets a test hold back the listener of an event, as before Tauri has it in place. */
let listened: (name: string) => Promise<void> = () => Promise.resolve();

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, h: Handler) => {
    handlers.set(name, h);
    return listened(name).then(() => () => undefined);
  },
}));

import { GRIP_EVENT, GripWindow, TARGET_EVENT } from "./GripWindow";

beforeEach(() => {
  handlers.clear();
  listened = () => Promise.resolve();
  invoke.mockReset();
  invoke.mockImplementation((name: string) => Promise.resolve(name === "get_snapshot" ? fixture : undefined));
});
afterEach(cleanup);

const sent = () => invoke.mock.calls.filter((call) => call[0] !== "get_snapshot");
const handle = () => document.querySelector(".berth-grip") as HTMLElement;
const label = () => document.querySelector(".berth-grip-label");
const emit = (name: string, payload: unknown) => act(() => handlers.get(name)?.({ payload }));

/** Draws the handle of tile 3, shown. */
async function open() {
  render(<GripWindow id={3} count={0} />);
  await waitFor(() => expect(sent()).toEqual([["show_size_grip", { id: 3, count: 0 }]]));
  invoke.mockClear();
}

test("a primary press takes the tile's corner, another button does not", async () => {
  await open();
  fireEvent.mouseDown(handle(), { button: 2 });
  fireEvent.mouseDown(handle(), { button: 1 });
  expect(sent()).toEqual([]);
  // Prevented: the press neither selects nor takes the focus.
  expect(fireEvent.mouseDown(handle(), { button: 0 })).toBe(false);
  expect(sent()).toEqual([["widget_resize_grab", { id: 3 }]]);
});

test("the pointer entering and leaving the handle is reported", async () => {
  await open();
  fireEvent.pointerEnter(handle());
  fireEvent.pointerLeave(handle());
  expect(sent()).toEqual([
    ["size_grip_pointer", { over: true }],
    ["size_grip_pointer", { over: false }],
  ]);
});

test.each([GRIP_EVENT, TARGET_EVENT])("the view asks to be shown only once it listens to %s", async (event) => {
  let ready = () => {};
  const held = new Promise<void>((resolve) => (ready = resolve));
  listened = (name) => (name === event ? held : Promise.resolve());
  render(<GripWindow id={3} count={0} />);
  await waitFor(() => expect(handle()).not.toBeNull());
  expect(sent()).toEqual([]);
  await act(async () => ready());
  expect(sent()).toEqual([["show_size_grip", { id: 3, count: 0 }]]);
});

test("a new opening asks again for its tile, with a fresh handle; a malformed one is ignored", async () => {
  await open();
  const before = handle();
  emit(GRIP_EVENT, { id: "4", count: 1 });
  expect(sent()).toEqual([]);
  emit(GRIP_EVENT, { id: 4, count: 1 });
  expect(sent()).toEqual([["show_size_grip", { id: 4, count: 1 }]]);
  expect(handle()).not.toBe(before);
  fireEvent.mouseDown(handle(), { button: 0 });
  expect(sent().at(-1)).toEqual(["widget_resize_grab", { id: 4 }]);
});

test("during the gesture the window is the size's label, then the handle again", async () => {
  await open();
  for (const [fit, text] of [
    ["ok", "2×4"],
    ["noRoom", "2×4 · pas la place"],
    ["notAllowed", "2×4 · non prévue"],
  ]) {
    emit(TARGET_EVENT, { size: "2x4", fit });
    expect(label()?.textContent).toBe(text);
    expect(handle()).toBeNull();
  }
  emit(TARGET_EVENT, null);
  expect(label()).toBeNull();
  expect(handle()).not.toBeNull();
});

test("the pointer leaving once the label has replaced the handle is reported", async () => {
  await open();
  fireEvent.pointerEnter(handle());
  emit(TARGET_EVENT, { size: "2x4", fit: "ok" });
  invoke.mockClear();
  fireEvent.pointerLeave(document.querySelector(".berth-grip-window") as Element);
  expect(sent()).toEqual([["size_grip_pointer", { over: false }]]);
});

test("a malformed target changes nothing", async () => {
  await open();
  for (const payload of [{ size: "wide", fit: "ok" }, { size: "2x4", fit: "maybe" }, "2x4", undefined]) {
    emit(TARGET_EVENT, payload);
    expect(handle()).not.toBeNull();
  }
});

test("both faces are hidden from assistive technology: the keyboard has the right-click menu", async () => {
  await open();
  expect(handle().closest("[aria-hidden='true']")).not.toBeNull();
  emit(TARGET_EVENT, { size: "2x4", fit: "ok" });
  expect(label()?.closest("[aria-hidden='true']")).not.toBeNull();
});

test("the handle enters only where motion is on", () => {
  const css = gripCss.replace(/\/\*[^]*?\*\//g, "");
  const animated = [...css.matchAll(/([^{}]+)\{[^{}]*animation:[^{}]*\}/g)].map((rule) => rule[1] ?? "");
  expect(animated).toHaveLength(1);
  for (const selector of animated.join(",").split(",")) expect(selector).toMatch(/\[data-motion="(full|reduced)"\]/);
});
