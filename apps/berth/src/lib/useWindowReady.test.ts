// @vitest-environment jsdom
import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn(() => Promise.resolve()) }));
vi.mock("@tauri-apps/api/core", () => ({ invoke }));

import { useWindowReady } from "./useWindowReady";

/** Lets every settled promise run its followers. */
const settle = () => act(async () => void (await new Promise((done) => setTimeout(done, 0))));
const mount = (drawn: boolean, listening: boolean) =>
  renderHook((p: { drawn: boolean; listening: boolean }) => useWindowReady(p.drawn, p.listening), { initialProps: { drawn, listening } });

const load = vi.fn<(font: string) => Promise<FontFace[]>>();

beforeEach(() => {
  invoke.mockClear();
  load.mockReset();
  load.mockResolvedValue([]);
  vi.spyOn(document.fonts, "load").mockImplementation(load);
});

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

test.each([
  ["drawn", false, true],
  ["listening", true, false],
])("nothing is said while the window is not %s", async (_, drawn, listening) => {
  const view = mount(drawn, listening);
  await settle();
  expect(invoke).not.toHaveBeenCalled();
  view.rerender({ drawn: true, listening: true });
  await settle();
  expect(invoke.mock.calls).toEqual([["window_ready"]]);
});

test("the three weights of the font are waited for", async () => {
  const waiting: (() => void)[] = [];
  load.mockImplementation(() => new Promise((done) => waiting.push(() => done([]))));
  mount(true, true);
  await settle();
  expect(load.mock.calls.map(([font]) => font)).toEqual(["400 1em Geist", "500 1em Geist", "600 1em Geist"]);
  waiting.slice(0, 2).forEach((done) => done());
  await settle();
  expect(invoke).not.toHaveBeenCalled();
  waiting[2]?.();
  await settle();
  expect(invoke).toHaveBeenCalledTimes(1);
});

test("it is said once, whatever is drawn again", async () => {
  const view = mount(true, true);
  await settle();
  view.rerender({ drawn: false, listening: true });
  view.rerender({ drawn: true, listening: true });
  await settle();
  expect(invoke).toHaveBeenCalledTimes(1);
});

test("a font that fails to load does not hold the window back", async () => {
  vi.spyOn(console, "error").mockImplementation(() => undefined);
  load.mockRejectedValue(new Error("no font"));
  mount(true, true);
  await settle();
  expect(invoke).toHaveBeenCalledTimes(1);
});

test("a hidden window, which gets no animation frame, still says it", async () => {
  vi.stubGlobal("requestAnimationFrame", () => 0);
  mount(true, true);
  await settle();
  expect(invoke).toHaveBeenCalledTimes(1);
});
