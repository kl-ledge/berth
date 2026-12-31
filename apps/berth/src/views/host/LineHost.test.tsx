// @vitest-environment jsdom
import { act, cleanup, render } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";
import type { ExternalWidget } from "../../lib/snapshot";
import { LineHost, type LineHostProps } from "./LineHost";

const widget = fixture.external[0] as unknown as ExternalWidget;
const onEvent = vi.fn();
const onSaid = vi.fn();
const minute = (n: number) => new Date(2026, 11, 31, 10, n);
const host = (changes: Partial<LineHostProps> = {}) => (
  <LineHost widget={widget} now={minute(0)} data={null} phase="live" onEvent={onEvent} onSaid={onSaid} {...changes} />
);
const frame = () => document.querySelector("iframe") as HTMLIFrameElement;
let posted: ReturnType<typeof vi.spyOn>;
const calls = (type = "bar") =>
  (posted.mock.calls as unknown as [{ type: string; n: number }][]).map(([message]) => message).filter((m) => m.type === type);
const say = (data: unknown) => act(() => void window.dispatchEvent(new MessageEvent("message", { data, source: frame().contentWindow })));
const answer = (json = "null") => say({ type: "line", n: calls().at(-1)?.n, json });
const wait = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));
const open = (changes: Partial<LineHostProps> = {}) => {
  const view = render(host(changes));
  posted = vi.spyOn(frame().contentWindow as Window, "postMessage").mockImplementation(() => undefined);
  return view;
};

beforeEach(() => vi.useFakeTimers());
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  onEvent.mockClear();
  onSaid.mockClear();
});

test("bar is called once the frame is ready, then at each minute and setting, and nothing goes in between", async () => {
  const view = open();
  expect(calls()).toEqual([]);
  say({ type: "ready" });
  expect(calls()).toEqual([{ type: "bar", n: 1, now: minute(0), settings: widget.given, data: {} }]);
  answer('{"parts":[{"text":"44 j"}]}');
  expect(onSaid.mock.calls).toEqual([[{ type: "line", line: { parts: [{ text: "44 j" }] } }]]);
  await wait(50_000);
  expect(posted).toHaveBeenCalledTimes(1);
  // Its own line came back in the snapshot: nothing it is given changed.
  view.rerender(host({ widget: { ...widget, name: "Autre" } }));
  document.documentElement.dataset.theme = "light";
  await wait(1000);
  expect(calls()).toHaveLength(1);
  view.rerender(host({ now: minute(1) }));
  expect(calls()).toHaveLength(2);
  answer();
  await wait(1000);
  view.rerender(host({ now: minute(1), widget: { ...widget, given: { titre: "Ski" } } }));
  expect(calls()).toHaveLength(3);
  expect(onEvent).not.toHaveBeenCalled();
});

test("one call at a time and one a second: the last state is the one that goes", async () => {
  const view = open();
  say({ type: "ready" });
  for (let n = 1; n <= 5; n += 1) view.rerender(host({ data: { n } }));
  expect(calls()).toHaveLength(1);
  answer();
  expect(calls()).toHaveLength(1);
  await wait(1000);
  expect(calls()).toHaveLength(2);
  expect(calls()[1]).toMatchObject({ data: { n: 5 } });
});

test("without an answer in five seconds the view is stuck, an async one too", async () => {
  open();
  say({ type: "ready" });
  await wait(4000);
  expect(onEvent).not.toHaveBeenCalled();
  // Alive, but its promise never settles.
  say({ type: "pong", n: 1 });
  await wait(1000);
  expect(onEvent.mock.calls).toEqual([["stuck"]]);
});

test("a frame that never gets ready is stuck after thirty seconds", async () => {
  open();
  await wait(29_000);
  expect(onEvent).not.toHaveBeenCalled();
  await wait(1000);
  expect(onEvent).toHaveBeenCalledWith("stuck");
});

test("a view that loads its page again is called again, and gets no more time", async () => {
  open();
  say({ type: "ready" });
  await wait(3000);
  say({ type: "ready" });
  expect(calls()).toHaveLength(2);
  await wait(2000);
  expect(onEvent).toHaveBeenCalledWith("stuck");
});

test("an answer nobody asked for counts for nothing; a line too large stops here", () => {
  open();
  say({ type: "ready" });
  for (const forged of [{ type: "line", n: 7, json: "null" }, { type: "line", n: 1 }, { type: "bad", n: 1, why: "odd" }, "x", null]) say(forged);
  expect(onSaid).not.toHaveBeenCalled();
  answer(JSON.stringify("x".repeat(16 * 1024)));
  expect(onSaid.mock.calls).toEqual([[{ type: "bad", why: "tooLarge" }]]);
  answer();
  expect(onSaid).toHaveBeenCalledTimes(1);
});

test("text that is not JSON is a wrong line", () => {
  open();
  say({ type: "ready" });
  answer("{");
  expect(onSaid.mock.calls).toEqual([[{ type: "bad", why: "threw" }]]);
});

test("a module that does not load is a failed view, and its reason is told", () => {
  open();
  say({ type: "failed" });
  expect(onSaid.mock.calls).toEqual([[{ type: "bad", why: "threw" }]]);
  expect(onEvent.mock.calls).toEqual([["failed"]]);
});

test("before it goes, the view is asked once whether it answers", async () => {
  const view = open();
  say({ type: "ready" });
  view.rerender(host({ phase: "checking" }));
  expect(calls("ping")).toHaveLength(1);
  say({ type: "pong", n: calls("ping")[0]?.n });
  expect(onEvent.mock.calls).toEqual([["answered"]]);
  cleanup();
  onEvent.mockClear();
  const stuck = open();
  say({ type: "ready" });
  stuck.rerender(host({ phase: "failed" }));
  await wait(5000);
  expect(onEvent.mock.calls).toEqual([["stuck"]]);
});

test("a bar that returned nothing is not one that has nothing to show", () => {
  open();
  say({ type: "ready" });
  answer("false");
  // Rust refuses it: the bar's log says so, and the preview.
  expect(onSaid.mock.calls).toEqual([[{ type: "line", line: false }]]);
});
