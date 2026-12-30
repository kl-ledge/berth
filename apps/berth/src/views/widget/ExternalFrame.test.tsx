// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";
import type { ExternalWidget } from "../../lib/snapshot";

/** How `external_stop` answers; a test replaces it to hold the answer back. */
let stopped: () => Promise<void> = () => Promise.resolve();
const invoke = vi.fn((name: string) => (name === "external_stop" ? stopped() : Promise.resolve()));
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: [string]) => invoke(...args) }));

import { ExternalFrame } from "./ExternalFrame";

const ORIGIN = "http://berth-widget.countdown-widget.localhost";
const FAILED = "Ce widget a rencontré une erreur.";
const now = new Date(2026, 11, 30, 10, 0);
const widget = fixture.external[0] as ExternalWidget;
const root = document.documentElement;

beforeEach(() => {
  vi.useFakeTimers();
  invoke.mockClear();
  stopped = () => Promise.resolve();
  document.head.replaceChildren();
});
afterEach(() => {
  cleanup();
  root.removeAttribute("style");
  root.removeAttribute("data-bare");
  vi.useRealTimers();
});

function show(first: ExternalWidget = widget) {
  const element = (shown: ExternalWidget) => <ExternalFrame id={3} widget={shown} size="small" now={now} />;
  const view = render(element(first));
  return { ...view, frame: () => view.container.querySelector("iframe"), change: (next: ExternalWidget) => view.rerender(element(next)) };
}

type Shown = ReturnType<typeof show>;
const windowOf = (view: Shown) => view.frame()?.contentWindow as Window;

/** Delivers `data` as posted by `source`. */
function post(source: Window | null, data: unknown) {
  act(() => {
    window.dispatchEvent(new MessageEvent("message", { data, source }));
  });
}
const say = (view: Shown, data: unknown) => post(windowOf(view), data);
/** Lets `ms` pass, promises included. */
const wait = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));
/** The commands sent, with their arguments. */
const sent = () => invoke.mock.calls as unknown[][];
/** The processes asked to end. */
const stops = () => sent().filter(([name]) => name === "external_stop");
/** Records what the tile posts to its frame. */
const listen = (view: Shown) => vi.spyOn(windowOf(view), "postMessage");
/** The `render` messages among what `spy` recorded. */
const renders = (spy: ReturnType<typeof listen>) => spy.mock.calls.map(([data]) => data as { type: string }).filter((data) => data.type === "render");
const reload = () => fireEvent.click(screen.getByRole("button", { name: "Recharger" }));

test("the view runs in a frame of its own address that is only allowed scripts", () => {
  const frame = show().frame();
  expect(frame?.getAttribute("sandbox")).toBe("allow-scripts");
  expect(frame?.getAttribute("src")).toBe(`${ORIGIN}/__berth/frame.html`);
});

test("the page may frame this widget's address only, before any frame exists", () => {
  const policies = () =>
    [...document.head.querySelectorAll('meta[http-equiv="Content-Security-Policy"]')].map((meta) => meta.getAttribute("content"));
  const create = document.createElement.bind(document);
  const atCreation: unknown[] = [];
  const spy = vi.spyOn(document, "createElement").mockImplementation((name: string, options?: ElementCreationOptions) => {
    if (name === "iframe") atCreation.push(policies());
    return create(name, options);
  });
  const view = show();
  say(view, { type: "failed" });
  say(view, { type: "pong" });
  reload();
  spy.mockRestore();
  // A second frame does not repeat the policy.
  expect(atCreation).toEqual([[`frame-src ${ORIGIN}`], [`frame-src ${ORIGIN}`]]);
});

test("presses, right clicks and the pointer go to Rust", () => {
  const view = show();
  for (const button of [0, 1, 2]) say(view, { type: "press", button });
  say(view, { type: "menu" });
  say(view, { type: "hover", over: true });
  say(view, { type: "hover", over: false });
  expect(sent()).toEqual([
    ["external_press", { id: 3, button: 0 }],
    ["external_press", { id: 3, button: 1 }],
    ["external_press", { id: 3, button: 2 }],
    ["external_menu", { id: 3 }],
    ["external_hover", { id: 3, over: true }],
    ["external_hover", { id: 3, over: false }],
  ]);
});

test("a message from any other window is ignored", () => {
  show();
  post(window, { type: "press", button: 0 });
  post(null, { type: "menu" });
  post(window, { type: "failed" });
  expect(sent()).toEqual([]);
  expect(screen.queryByText(FAILED)).toBeNull();
});

test("a message of another shape is ignored", () => {
  const view = show();
  const odd = [null, "press", 4, [], { type: "press", button: "0" }, { type: "press", button: 1.5 }, { type: "press", button: 3 }];
  for (const data of [...odd, { type: "hover", over: 1 }, { type: "external_stop" }]) say(view, data);
  expect(sent()).toEqual([]);
});

test("beyond 20 gestures in a second, the rest is dropped", async () => {
  const view = show();
  for (let n = 0; n < 50; n++) say(view, { type: "hover", over: n % 2 === 0 });
  say(view, { type: "press", button: 0 });
  expect(sent()).toHaveLength(20);
  await wait(1000);
  say(view, { type: "press", button: 0 });
  expect(sent()).toHaveLength(21);
});

test("the view is drawn once it is ready, with its settings and the computed theme", () => {
  root.style.setProperty("--at-ink", "#123456");
  root.toggleAttribute("data-bare", true);
  const view = show();
  const posted = listen(view);
  expect(renders(posted)).toEqual([]);
  say(view, { type: "ready" });
  expect(posted).toHaveBeenCalledTimes(1);
  const [message, target] = posted.mock.calls[0] as unknown as [Record<string, unknown>, string];
  expect(target).toBe("*");
  expect(message).toMatchObject({ type: "render", size: "small", now, settings: widget.values, data: {}, bare: true });
  expect(message["tokens"]).toMatchObject({ "--at-ink": "#123456" });
});

test("a new value only draws again; an unchanged state draws nothing", () => {
  const view = show();
  const posted = listen(view);
  const frame = view.frame();
  say(view, { type: "ready" });
  view.change({ ...widget, values: { ...widget.values } });
  expect(renders(posted)).toHaveLength(1);
  view.change({ ...widget, values: { ...widget.values, title: "Ski" } });
  expect(renders(posted)).toHaveLength(2);
  expect(renders(posted)[1]).toMatchObject({ settings: { title: "Ski" } });
  expect(view.frame()).toBe(frame);
});

test("a theme that changes without a render of the tile reaches the view", async () => {
  const view = show();
  const posted = listen(view);
  say(view, { type: "ready" });
  root.style.setProperty("--at-ink", "#abcdef");
  await wait(0);
  expect(renders(posted)).toHaveLength(2);
  expect(renders(posted)[1]).toMatchObject({ tokens: { "--at-ink": "#abcdef" } });
});

test("a view that loads itself again is drawn again", () => {
  const view = show();
  const posted = listen(view);
  say(view, { type: "ready" });
  say(view, { type: "ready" });
  expect(renders(posted)).toHaveLength(2);
});

test("a new revision loads the view again", () => {
  const view = show();
  const frame = view.frame();
  view.change({ ...widget, revision: widget.revision + 1 });
  expect(view.frame()).not.toBeNull();
  expect(view.frame()).not.toBe(frame);
});

test("a view that failed gives way to the error card, and « Recharger » to a new frame", () => {
  const view = show();
  const frame = view.frame();
  say(view, { type: "failed" });
  say(view, { type: "failed" });
  expect(screen.getByText(FAILED)).toBeTruthy();
  expect(screen.getByText("Compte à rebours")).toBeTruthy();
  // It still answers: its frame goes, its process stays for the widget's other tiles.
  say(view, { type: "pong" });
  expect(view.frame()).toBeNull();
  expect(sent()).toEqual([]);
  reload();
  expect(view.frame()).not.toBeNull();
  expect(view.frame()).not.toBe(frame);
  expect(screen.queryByText(FAILED)).toBeNull();
});

test("the gestures of a view that failed are no longer passed on", () => {
  const view = show();
  say(view, { type: "failed" });
  say(view, { type: "press", button: 0 });
  expect(sent()).toEqual([]);
});

test("a view that failed and no longer answers is ended too", async () => {
  const view = show();
  say(view, { type: "failed" });
  await wait(6000);
  expect(stops()).toEqual([["external_stop", { id: 3 }]]);
  expect(view.frame()).toBeNull();
});

test("a view that misses five pings is ended while its frame is there, then replaced", async () => {
  let answer: () => void = () => undefined;
  stopped = () => new Promise((resolve) => (answer = resolve));
  const view = show();
  const frame = view.frame();
  await wait(5000);
  expect(screen.queryByText(FAILED)).toBeNull();
  await wait(1000);
  expect(screen.getByText(FAILED)).toBeTruthy();
  expect(stops()).toEqual([["external_stop", { id: 3 }]]);
  // WebView2 finds the process by its frame, which is hidden meanwhile.
  expect(view.frame()).toBe(frame);
  expect(frame?.style.visibility).toBe("hidden");
  reload();
  await wait(3000);
  expect(view.frame()).toBe(frame);
  await act(async () => answer());
  expect(view.frame()).not.toBeNull();
  expect(view.frame()).not.toBe(frame);
  expect(stops()).toHaveLength(1);
});

test("a stuck view whose process could not be ended can still be loaded again", async () => {
  stopped = () => Promise.reject(new Error("refused"));
  const error = vi.spyOn(console, "error").mockImplementation(() => undefined);
  const view = show();
  await wait(6000);
  expect(view.frame()).toBeNull();
  reload();
  expect(view.frame()).not.toBeNull();
  expect(error).toHaveBeenCalled();
  error.mockRestore();
});

test("a view stuck again after « Recharger » ends in the same card, without a loop", async () => {
  const view = show();
  await wait(6000);
  reload();
  await wait(6000);
  expect(screen.getByText(FAILED)).toBeTruthy();
  await wait(60_000);
  expect(view.frame()).toBeNull();
  expect(stops()).toEqual([
    ["external_stop", { id: 3 }],
    ["external_stop", { id: 3 }],
  ]);
});

test("a new revision takes a view out of its error, once its process is gone", async () => {
  let answer: () => void = () => undefined;
  stopped = () => new Promise((resolve) => (answer = resolve));
  const view = show();
  const frame = view.frame();
  await wait(6000);
  view.change({ ...widget, revision: widget.revision + 1 });
  expect(view.frame()).toBe(frame);
  await act(async () => answer());
  expect(view.frame()).not.toBeNull();
  expect(view.frame()).not.toBe(frame);
  expect(screen.queryByText(FAILED)).toBeNull();
});

test("a view that answers stays", async () => {
  const view = show();
  const frame = view.frame();
  for (let n = 0; n < 10; n++) {
    await wait(1000);
    say(view, { type: "pong" });
  }
  expect(view.frame()).toBe(frame);
});

test("a stuck view, which cannot say that the pointer left, no longer holds the size pill", async () => {
  const view = show();
  say(view, { type: "hover", over: true });
  await wait(6000);
  expect(sent()).toContainEqual(["external_hover", { id: 3, over: false }]);
});
