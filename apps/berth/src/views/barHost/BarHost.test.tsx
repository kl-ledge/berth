// @vitest-environment jsdom
import { act, cleanup, render } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { ExternalBar, ExternalWidget, Snapshot } from "../../lib/snapshot";
import { callsTo, invoke, settingsWith, snapshot } from "../settings/testing";

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) as unknown }));
let publish: (snapshot: Snapshot) => void = () => undefined;
type Listener = (event: { payload: unknown }) => void;
const programs = new Set<Listener>();
const listen = (name: string, handler: Listener) => {
  if (name === "berth://external-data") {
    programs.add(handler);
    return Promise.resolve(() => void programs.delete(handler));
  }
  publish = (payload) => act(() => handler({ payload }));
  return Promise.resolve(() => undefined);
};
vi.mock("@tauri-apps/api/event", () => ({ listen: (name: string, handler: Listener) => listen(name, handler) }));
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({ listen: (name: string, handler: Listener) => listen(name, handler) }),
}));

import { BarHost } from "./BarHost";

const bar: ExternalBar = { hint: "Le temps restant.", state: { kind: "waiting" }, flashes: 0, attempt: 0 };
const one: ExternalWidget = { ...(snapshot.external[0] as ExternalWidget), error: null, allowed: true, bar, revision: 1 };
const two: ExternalWidget = { ...one, id: "meteo" };
const state = (external: ExternalWidget[], barWidgets = external.map(({ id }) => id)): Snapshot => ({
  ...snapshot,
  external,
  settings: settingsWith({ barWidgets: barWidgets as Snapshot["settings"]["barWidgets"] }),
});
const frames = () => [...document.querySelectorAll("iframe")];
const say = (frame: HTMLIFrameElement | undefined, data: unknown) =>
  act(() => void window.dispatchEvent(new MessageEvent("message", { data, source: frame?.contentWindow ?? null, origin: window.location.origin })));
const settle = () => act(() => vi.advanceTimersByTimeAsync(0));
/** Opens the page on `first`, each host document loaded. */
async function open(first: Snapshot) {
  invoke.mockImplementation((name: string) => Promise.resolve(name === "get_snapshot" ? first : null));
  render(<BarHost />);
  await settle();
  for (const frame of frames()) say(frame, { type: "hello" });
}

beforeEach(() => {
  vi.useFakeTimers();
  invoke.mockReset();
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

test("one frame per installed widget of the bar that may run, and none for the others", async () => {
  await open(
    state(
      [one, two, { ...one, id: "a" }, { ...one, id: "b", allowed: false }, { ...one, id: "c", error: "non" }, { ...one, id: "d", bar: null }],
      ["clock", one.id, two.id, "b", "c", "d"],
    ),
  );
  expect(frames()).toHaveLength(2);
  expect(callsTo("external_bar_idle")).toEqual([]);
});

test("what a view gives goes to Rust with the revision and the attempt of its frame", async () => {
  await open(state([one, { ...two, revision: 7, bar: { ...bar, attempt: 2 } }]));
  say(frames()[1], { type: "line", line: { parts: [{ text: "12°" }] } });
  say(frames()[0], { type: "line", line: null });
  say(frames()[0], { type: "bad", why: "threw" });
  expect(callsTo("external_bar_line")).toEqual([
    { widget: "meteo", revision: 7, attempt: 2, line: { parts: [{ text: "12°" }] } },
    { widget: one.id, revision: 1, attempt: 0, line: null },
  ]);
  expect(callsTo("external_bar_bad")).toEqual([{ widget: one.id, revision: 1, attempt: 0, why: "threw" }]);
});

test("the host document is asked for a line, and again at the minute", async () => {
  vi.setSystemTime(new Date(2026, 11, 31, 10, 0, 30));
  await open(state([one]));
  const posted = vi.spyOn(frames()[0]?.contentWindow as Window, "postMessage").mockImplementation(() => undefined);
  await act(() => vi.advanceTimersByTimeAsync(30_000));
  expect(posted).toHaveBeenCalledTimes(1);
  expect(posted.mock.calls[0]?.[0]).toMatchObject({ type: "show", size: "bar", now: new Date(2026, 11, 31, 10, 1) });
});

test("another order in the bar makes no frame again", async () => {
  await open(state([one, two]));
  const before = frames();
  const removed: Node[] = [];
  const observer = new MutationObserver((records) => removed.push(...records.flatMap(({ removedNodes }) => [...removedNodes])));
  observer.observe(document.body, { childList: true, subtree: true });
  publish(state([two, one]));
  await settle();
  observer.disconnect();
  expect(frames()).toEqual(before);
  expect(removed).toEqual([]);
});

test.each<[string, Snapshot]>([
  ["taken out of the bar", state([one], [])],
  ["uninstalled", state([], [one.id])],
  ["in error", state([{ ...one, bar: null, allowed: false, error: "widget.json : « name » manque." }])],
])("a view %s that does not answer is ended before its frame goes, and only then is the page idle", async (_, next) => {
  await open(state([one]));
  publish(next);
  expect(frames()).toHaveLength(1);
  let ended: (value: null) => void = () => undefined;
  invoke.mockImplementation(() => new Promise((resolve) => (ended = resolve)));
  say(frames()[0], { type: "life", event: "stuck" });
  expect(callsTo("external_stop_bar")).toEqual([{ widget: one.id, revision: 1, attempt: 0 }]);
  expect(frames()).toHaveLength(1);
  expect(callsTo("external_bar_idle")).toEqual([]);
  await act(async () => ended(null));
  expect(frames()).toEqual([]);
  expect(callsTo("external_bar_idle")).toHaveLength(1);
});

test("new files: the old view answers, then a new frame takes its place", async () => {
  await open(state([one]));
  const [old] = frames();
  publish(state([{ ...one, revision: 2 }]));
  expect(frames()).toEqual([old]);
  // The old view's line is not the new one's.
  say(old, { type: "line", line: null });
  expect(callsTo("external_bar_line")).toEqual([]);
  say(old, { type: "life", event: "answered" });
  expect(frames()).toHaveLength(1);
  expect(frames()[0]).not.toBe(old);
  say(frames()[0], { type: "line", line: null });
  expect(callsTo("external_bar_line")).toEqual([{ widget: one.id, revision: 2, attempt: 0, line: null }]);
});

test("a stuck view is ended, and nothing is tried again until it is asked for", async () => {
  await open(state([one, two]));
  say(frames()[0], { type: "life", event: "stuck" });
  await settle();
  expect(callsTo("external_stop_bar")).toEqual([{ widget: one.id, revision: 1, attempt: 0 }]);
  // The other one goes on.
  expect(frames()).toHaveLength(1);
  const stopped = { ...one, bar: { ...bar, state: { kind: "stopped" as const } } };
  publish(state([stopped, two]));
  await act(() => vi.advanceTimersByTimeAsync(120_000));
  expect(frames()).toHaveLength(1);
  publish(state([{ ...one, bar: { ...bar, attempt: 1 } }, two]));
  expect(frames()).toHaveLength(2);
  expect(callsTo("external_stop_bar")).toHaveLength(1);
  expect(callsTo("external_bar_idle")).toEqual([]);
});

test("a view whose process a tile ended goes at once, and a reload that follows is not taken back", async () => {
  await open(state([one]));
  publish(state([{ ...one, bar: { ...bar, state: { kind: "stopped" } } }]));
  await settle();
  expect(frames()).toEqual([]);
  publish(state([{ ...one, bar: { ...bar, attempt: 1 } }]));
  expect(frames()).toHaveLength(1);
  await act(() => vi.advanceTimersByTimeAsync(20_000));
  expect(frames()).toHaveLength(1);
  expect(callsTo("external_stop_bar")).toEqual([]);
});

test("a view is ended under the revision and the attempt it was loaded with, though both changed since", async () => {
  await open(state([{ ...one, bar: { ...bar, attempt: 2 } }]));
  publish(state([{ ...one, revision: 2, bar: { ...bar, attempt: 3 } }]));
  say(frames()[0], { type: "life", event: "stuck" });
  expect(callsTo("external_stop_bar")).toEqual([{ widget: one.id, revision: 1, attempt: 2 }]);
  await settle();
  // The one asked for takes its place.
  expect(frames()).toHaveLength(1);
  say(frames()[0], { type: "life", event: "stuck" });
  expect(callsTo("external_stop_bar").at(-1)).toEqual({ widget: one.id, revision: 2, attempt: 3 });
});

test("stuck, ended, then taken out of the bar: the page says again that it is idle", async () => {
  await open(state([one]));
  say(frames()[0], { type: "life", event: "stuck" });
  await settle();
  // Rust does not hear this one: the widget is still in the bar.
  publish(state([{ ...one, bar: { ...bar, state: { kind: "stopped" } } }]));
  await settle();
  const before = callsTo("external_bar_idle").length;
  publish(state([one], []));
  expect(callsTo("external_bar_idle")).toHaveLength(before + 1);
});

test("the page may frame its own origin alone", async () => {
  document.head.replaceChildren();
  await open(state([one]));
  expect(document.head.querySelector("meta")?.content).toBe("frame-src 'self'");
});

test("a view that failed goes once it answers, and is not loaded again by itself", async () => {
  await open(state([one]));
  say(frames()[0], { type: "life", event: "failed" });
  say(frames()[0], { type: "life", event: "answered" });
  publish(state([{ ...one, name: "Autre" }]));
  await settle();
  expect(frames()).toEqual([]);
});

test("opened with nothing to run, it says so", async () => {
  await open(state([], ["clock"]));
  expect(callsTo("external_bar_idle")).toHaveLength(1);
});

test("while nothing runs, each state that comes says it again: Rust may have heard it too soon", async () => {
  await open(state([one], []));
  publish(state([one], ["clock"]));
  expect(callsTo("external_bar_idle")).toHaveLength(2);
  publish(state([one]));
  publish(state([one]));
  expect(callsTo("external_bar_idle")).toHaveLength(2);
});

test("a reload asked while the stuck view is being ended waits for its end", async () => {
  await open(state([one]));
  const [old] = frames();
  let ended: (value: null) => void = () => undefined;
  invoke.mockImplementation(() => new Promise((resolve) => (ended = resolve)));
  say(old, { type: "life", event: "stuck" });
  publish(state([{ ...one, bar: { ...bar, state: { kind: "stopped" } } }]));
  publish(state([{ ...one, bar: { ...bar, attempt: 1 } }]));
  expect(frames()).toEqual([old]);
  await act(async () => ended(null));
  expect(frames()).toHaveLength(1);
  expect(frames()[0]).not.toBe(old);
});

test("no view may take the focus, by the policy of its frame", async () => {
  await open(state([one]));
  expect(frames()[0]?.getAttribute("allow")).toBe("focus-without-user-activation 'none'");
});

const program: ExternalWidget["program"] = { state: "running" };
const gives = (widget: string, data: unknown, revision = 1) =>
  act(() => programs.forEach((handler) => handler({ payload: { widget, revision, data } })));
/** The data last shown to the host document of `frame`, whose messages are kept from now on. */
function shownTo(frame: HTMLIFrameElement | undefined) {
  const posted = vi.spyOn(frame?.contentWindow as Window, "postMessage").mockImplementation(() => undefined);
  return () => (posted.mock.calls.at(-1)?.[0] as { data: unknown } | undefined)?.data;
}

test("a view gets the last data of its own program, then each new one, and never another's", async () => {
  const first = state([
    { ...one, program },
    { ...two, program },
  ]);
  invoke.mockImplementation((name: string, args?: { widget?: string }) =>
    Promise.resolve(name === "get_snapshot" ? first : name === "external_bar_data" ? { of: args?.widget } : null),
  );
  render(<BarHost />);
  await settle();
  const [a, b] = frames().map(shownTo);
  for (const frame of frames()) say(frame, { type: "hello" });
  expect([a?.(), b?.()]).toEqual([{ of: one.id }, { of: "meteo" }]);
  gives("meteo", { temp: 12 });
  expect([a?.(), b?.()]).toEqual([{ of: one.id }, { temp: 12 }]);
});

test("a widget without a program has nothing read nor followed", async () => {
  await open(state([{ ...one, program: null }]));
  expect(callsTo("external_bar_data")).toEqual([]);
  expect(programs.size).toBe(0);
});

test("new files and an agreement withdrawn forget the data, which is read again", async () => {
  await open(state([{ ...one, program }]));
  const data = shownTo(frames()[0]);
  gives(one.id, { old: true });
  expect(data()).toEqual({ old: true });
  publish(state([{ ...one, program, revision: 2 }]));
  await settle();
  expect(data()).toBeNull();
  expect(callsTo("external_bar_data")).toHaveLength(2);
  gives(one.id, { old: true });
  expect(data()).toBeNull();
  gives(one.id, { fresh: true }, 2);
  expect(data()).toEqual({ fresh: true });
  publish(state([{ ...one, program, revision: 2, allowed: false }]));
  await settle();
  expect(data()).toBeNull();
  expect(programs.size).toBe(0);
});
