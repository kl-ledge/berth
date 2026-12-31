// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";
import type { ExternalWidget, TileSize } from "../../lib/snapshot";

/** How `external_stop` answers; a test replaces it to hold the answer back. */
let stopped: () => Promise<void> = () => Promise.resolve();
/** How the widget's program answers `external_data` and `external_action`. */
let lastData: () => Promise<unknown> = () => Promise.resolve(null);
let action: () => Promise<unknown> = () => Promise.resolve(null);
const invoke = vi.fn((name: string): Promise<unknown> => {
  if (name === "external_stop") return stopped();
  if (name === "external_data") return lastData();
  return name === "external_action" ? action() : Promise.resolve();
});
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: [string]) => invoke(...args) }));

/** The listeners of Rust's events, by name. */
const handlers = new Map<string, Set<(event: { payload: unknown }) => void>>();
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, handler: (event: { payload: unknown }) => void) => {
    const all = handlers.get(name) ?? new Set();
    handlers.set(name, all.add(handler));
    return Promise.resolve(() => all.delete(handler));
  },
}));
vi.mock("@tauri-apps/api/webview", () => ({ getCurrentWebview: () => ({ label: "here" }) }));

import { ExternalFrame } from "./ExternalFrame";
import { FrameHost } from "./FrameHost";

const ORIGIN = "http://berth-widget.countdown-widget.localhost";
const FAILED = "Ce widget a rencontré une erreur.";
const now = new Date(2026, 11, 30, 10, 0);
const widget = fixture.external[0] as ExternalWidget;
const root = document.documentElement;

beforeEach(() => {
  vi.useFakeTimers();
  invoke.mockClear();
  stopped = () => Promise.resolve();
  lastData = () => Promise.resolve(null);
  action = () => Promise.resolve(null);
  document.head.replaceChildren();
});
afterEach(() => {
  cleanup();
  root.removeAttribute("style");
  for (const name of ["data-bare", "data-fade", "data-theme"]) root.removeAttribute(name);
  vi.useRealTimers();
});

/** Shows a tile whose view is still loading, as at Windows logon: its frame has said nothing yet. */
function open(first: ExternalWidget = widget, size: TileSize = "1x1") {
  const element = (shown: ExternalWidget) => <ExternalFrame id={3} widget={shown} size={size} now={now} />;
  const view = render(element(first));
  return { ...view, frame: () => view.container.querySelector("iframe"), change: (next: ExternalWidget) => view.rerender(element(next)) };
}

type Shown = ReturnType<typeof open>;
const windowOf = (view: Shown) => view.frame()?.contentWindow as Window;

/** Delivers `data` as posted by `source`. */
function post(source: Window | null, data: unknown) {
  act(() => {
    window.dispatchEvent(new MessageEvent("message", { data, source }));
  });
}
const say = (view: Shown, data: unknown) => post(windowOf(view), data);
/** Shows a tile whose view has loaded. */
function show(first: ExternalWidget = widget) {
  const view = open(first);
  if (view.frame()) say(view, { type: "ready" });
  return view;
}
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
/** The view answers the `n`th ping of its frame. */
const pong = (view: Shown, n: number) => say(view, { type: "pong", n });
const reload = () => fireEvent.click(screen.getByRole("button", { name: "Recharger" }));

test("the view runs in a frame of its own address that is only allowed scripts", () => {
  const frame = show().frame();
  expect(frame?.getAttribute("sandbox")).toBe("allow-scripts");
  expect(frame?.getAttribute("src")).toBe(`${ORIGIN}/`);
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
  pong(view, 1);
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

test("without a tile, as in a preview, no gesture is passed on, and a ping is still answered", () => {
  const onEvent = vi.fn();
  const host = (phase: "live" | "failed") => <FrameHost id={null} widget={widget} size="1x1" now={now} phase={phase} onEvent={onEvent} />;
  const { container, rerender } = render(host("live"));
  const view = container.querySelector("iframe")?.contentWindow as Window;
  for (const data of [{ type: "ready" }, { type: "press", button: 0 }, { type: "menu" }, { type: "hover", over: true }]) post(view, data);
  expect(sent()).toEqual([]);
  rerender(host("failed"));
  post(view, { type: "pong", n: 1 });
  expect(onEvent.mock.calls).toEqual([["answered"]]);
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
  const view = open();
  const posted = listen(view);
  expect(renders(posted)).toEqual([]);
  say(view, { type: "ready" });
  expect(posted).toHaveBeenCalledTimes(1);
  const [message, target] = posted.mock.calls[0] as unknown as [Record<string, unknown>, string];
  expect(target).toBe("*");
  expect(message).toMatchObject({ type: "render", size: "small", now, settings: widget.given, data: {}, bare: true });
  expect(message["tokens"]).toMatchObject({ "--at-ink": "#123456" });
});

test("the view fades as its tile, with the colours of the root, which the frame mixes itself", async () => {
  root.dataset.theme = "light";
  root.dataset["fade"] = "far";
  root.style.setProperty("--t", "0.6");
  root.style.setProperty("--at-ink2", "#70685c");
  const view = open();
  const posted = listen(view);
  say(view, { type: "ready" });
  const last = () => posted.mock.calls.at(-1)?.[0] as unknown as Record<string, unknown>;
  expect(last()).toMatchObject({ transparency: 60, theme: "light", bare: false });
  expect(last()["tokens"]).toMatchObject({ "--at-ink2": "#70685c" });
  // The slider moves, then the theme: each reaches the view without a render of the tile.
  root.style.setProperty("--t", "0.55");
  await wait(0);
  expect(last()).toMatchObject({ transparency: 55, theme: "light" });
  root.dataset.theme = "dark";
  await wait(0);
  expect(last()).toMatchObject({ transparency: 55, theme: "dark" });
});

test("the view is told its size in cells and the pixels of its content, and the three state colours", () => {
  for (const name of ["--info", "--success", "--warning"]) root.style.setProperty(name, "#010203");
  const view = open(widget, "1x4");
  const posted = listen(view);
  say(view, { type: "ready" });
  expect(renders(posted)[0]).toMatchObject({ size: "small", cols: 1, rows: 4, width: 112, height: 612 });
  expect(renders(posted)[0]).toMatchObject({ tokens: { "--info": "#010203", "--success": "#010203", "--warning": "#010203" } });
});

test("a new size alone draws again, even one with the same old name", () => {
  const tile = (size: TileSize) => <ExternalFrame id={3} widget={widget} size={size} now={now} />;
  const view = render(tile("1x4"));
  const target = view.container.querySelector("iframe")?.contentWindow as Window;
  const posted = vi.spyOn(target, "postMessage");
  post(target, { type: "ready" });
  view.rerender(tile("1x3"));
  expect(renders(posted)).toHaveLength(2);
  expect(renders(posted)[1]).toMatchObject({ size: "small", cols: 1, rows: 3, width: 112, height: 448 });
});

test("a new value only draws again; an unchanged state draws nothing", () => {
  const view = open();
  const posted = listen(view);
  const frame = view.frame();
  say(view, { type: "ready" });
  view.change({ ...widget, given: { ...widget.given } });
  expect(renders(posted)).toHaveLength(1);
  view.change({ ...widget, given: { ...widget.given, title: "Ski" } });
  expect(renders(posted)).toHaveLength(2);
  expect(renders(posted)[1]).toMatchObject({ settings: { title: "Ski" } });
  expect(view.frame()).toBe(frame);
});

test("a theme that changes without a render of the tile reaches the view", async () => {
  const view = open();
  const posted = listen(view);
  say(view, { type: "ready" });
  root.style.setProperty("--at-ink", "#abcdef");
  await wait(0);
  expect(renders(posted)).toHaveLength(2);
  expect(renders(posted)[1]).toMatchObject({ tokens: { "--at-ink": "#abcdef" } });
});

test("a view that loads itself again is drawn again", () => {
  const view = open();
  const posted = listen(view);
  say(view, { type: "ready" });
  say(view, { type: "ready" });
  expect(renders(posted)).toHaveLength(2);
});

const newer: ExternalWidget = { ...widget, revision: widget.revision + 1 };
/** The widget as listed while its folder cannot be read. */
const broken: ExternalWidget = { ...(fixture.external[1] as ExternalWidget), id: widget.id, name: widget.id, revision: 7 };

test("a new revision loads the view again as soon as it answers, without a card nor a stop", async () => {
  const view = show();
  const frame = view.frame();
  await wait(1000);
  pong(view, 1);
  const posted = listen(view);
  view.change(newer);
  // Asked at once, not at the next second.
  expect(posted).toHaveBeenCalledWith({ type: "ping", n: 2 }, "*");
  expect(view.frame()).toBe(frame);
  expect(frame?.style.visibility).toBe("visible");
  expect(screen.queryByText(FAILED)).toBeNull();
  pong(view, 2);
  expect(view.frame()).not.toBeNull();
  expect(view.frame()).not.toBe(frame);
  expect(stops()).toEqual([]);
});

test("an answer to a ping sent before the new revision proves nothing", async () => {
  const view = show();
  const frame = view.frame();
  await wait(1000);
  view.change(newer);
  pong(view, 1);
  expect(view.frame()).toBe(frame);
  // Nor does a forged one.
  for (const n of [3, 99, 1.5, "2", undefined]) say(view, { type: "pong", n });
  expect(view.frame()).toBe(frame);
  pong(view, 2);
  expect(view.frame()).not.toBe(frame);
});

test.each([2, 3])("a new revision after %i missed pings waits for the hung process to be ended", async (missed) => {
  let answer: () => void = () => undefined;
  stopped = () => new Promise((resolve) => (answer = resolve));
  const view = show();
  const frame = view.frame();
  await wait(missed * 1000);
  view.change(newer);
  await wait(6000 - missed * 1000);
  expect(stops()).toHaveLength(1);
  expect(view.frame()).toBe(frame);
  await act(async () => answer());
  expect(view.frame()).not.toBeNull();
  expect(view.frame()).not.toBe(frame);
  expect(screen.queryByText(FAILED)).toBeNull();
});

test("a folder in error during a hang, then repaired: the process is ended before the view comes back", async () => {
  let answer: () => void = () => undefined;
  stopped = () => new Promise((resolve) => (answer = resolve));
  const view = show();
  const frame = view.frame();
  await wait(3000);
  view.change(broken);
  expect(screen.getByText(FAILED)).toBeTruthy();
  expect(view.frame()).toBe(frame);
  expect(frame?.style.visibility).toBe("hidden");
  view.change({ ...newer, revision: 8 });
  expect(view.frame()).toBe(frame);
  await wait(3000);
  expect(stops()).toHaveLength(1);
  await act(async () => answer());
  expect(view.frame()).not.toBeNull();
  expect(view.frame()).not.toBe(frame);
  expect(screen.queryByText(FAILED)).toBeNull();
});

test("a folder in error drops a view that answers, and « Recharger » mounts nothing", () => {
  const view = show();
  view.change(broken);
  pong(view, 1);
  expect(view.frame()).toBeNull();
  reload();
  expect(view.frame()).toBeNull();
  expect(screen.getByText(FAILED)).toBeTruthy();
  view.change({ ...newer, revision: 8 });
  expect(view.frame()).not.toBeNull();
  expect(stops()).toEqual([]);
});

test("a folder in error again while the old view is being ended leaves the card", async () => {
  let answer: () => void = () => undefined;
  stopped = () => new Promise((resolve) => (answer = resolve));
  const view = show();
  await wait(3000);
  view.change(newer);
  await wait(3000);
  view.change(broken);
  await act(async () => answer());
  expect(view.frame()).toBeNull();
  expect(screen.getByText(FAILED)).toBeTruthy();
});

test("a tile that opens on a folder in error has no frame", () => {
  const view = show(broken);
  expect(view.frame()).toBeNull();
  expect(screen.getByText(widget.id)).toBeTruthy();
});

test("a view that failed gives way to the error card, and « Recharger » to a new frame", () => {
  const view = show();
  const frame = view.frame();
  say(view, { type: "failed" });
  say(view, { type: "failed" });
  expect(screen.getByText(FAILED)).toBeTruthy();
  expect(screen.getByText("Compte à rebours")).toBeTruthy();
  // It still answers: its frame goes, its process stays for the widget's other tiles.
  pong(view, 1);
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
  say(view, { type: "ready" });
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
  view.change(newer);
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
    pong(view, n + 1);
  }
  expect(view.frame()).toBe(frame);
});

test("a stuck view, which cannot say that the pointer left, no longer holds the size pill", async () => {
  const view = show();
  say(view, { type: "hover", over: true });
  await wait(6000);
  expect(sent()).toContainEqual(["external_hover", { id: 3, over: false }]);
});

test("a view whose folder is in error is not drawn without its settings", () => {
  const view = open();
  const posted = listen(view);
  say(view, { type: "ready" });
  view.change(broken);
  expect(renders(posted)).toHaveLength(1);
});

test("a second revision during the check asks again", () => {
  const view = show();
  const frame = view.frame();
  view.change(newer);
  view.change({ ...newer, revision: 9 });
  pong(view, 1);
  expect(view.frame()).toBe(frame);
  pong(view, 2);
  expect(view.frame()).not.toBe(frame);
});

test("a view silent for 10 s, then ready, stays", async () => {
  const view = open();
  const frame = view.frame();
  const posted = listen(view);
  await wait(10_000);
  expect(posted).not.toHaveBeenCalled();
  say(view, { type: "ready" });
  expect(renders(posted)).toHaveLength(1);
  for (let n = 1; n <= 10; n++) {
    await wait(1000);
    pong(view, n);
  }
  expect(view.frame()).toBe(frame);
  expect(screen.queryByText(FAILED)).toBeNull();
  expect(stops()).toEqual([]);
});

test("a view that is never ready gives way to the card after 30 s, and « Recharger » gives it 30 more", async () => {
  open();
  await wait(29_000);
  expect(screen.queryByText(FAILED)).toBeNull();
  expect(stops()).toEqual([]);
  await wait(1000);
  expect(screen.getByText(FAILED)).toBeTruthy();
  expect(stops()).toHaveLength(1);
  reload();
  await wait(29_000);
  expect(screen.queryByText(FAILED)).toBeNull();
  await wait(1000);
  expect(screen.getByText(FAILED)).toBeTruthy();
  expect(stops()).toHaveLength(2);
});

test("once ready, a view that loaded slowly has five pings to answer like any other", async () => {
  const view = open();
  await wait(10_000);
  say(view, { type: "ready" });
  await wait(5000);
  expect(stops()).toEqual([]);
  await wait(1000);
  expect(stops()).toHaveLength(1);
});

test("a view that says it is ready again, forged or from a page it loaded again, buys no time", async () => {
  const view = open();
  say(view, { type: "ready" });
  for (let n = 0; n < 5; n++) {
    await wait(1000);
    say(view, { type: "ready" });
  }
  expect(stops()).toEqual([]);
  await wait(1000);
  expect(stops()).toHaveLength(1);
  expect(screen.getByText(FAILED)).toBeTruthy();
});

test("a new revision while the view loads waits for it to be ready and to answer", async () => {
  const view = open();
  const frame = view.frame();
  await wait(8000);
  view.change(newer);
  await wait(8000);
  expect(view.frame()).toBe(frame);
  expect(stops()).toEqual([]);
  say(view, { type: "ready" });
  await wait(1000);
  pong(view, 1);
  expect(view.frame()).not.toBeNull();
  expect(view.frame()).not.toBe(frame);
  expect(screen.queryByText(FAILED)).toBeNull();
  expect(stops()).toEqual([]);
});

test("a new revision gives no more time to a view that never loads, whose process is then ended", async () => {
  const view = open();
  const frame = view.frame();
  await wait(20_000);
  view.change(newer);
  await wait(9000);
  expect(view.frame()).toBe(frame);
  await wait(1000);
  expect(stops()).toHaveLength(1);
  expect(view.frame()).not.toBeNull();
  expect(view.frame()).not.toBe(frame);
});

test("a folder in error while the view loads drops it once it is ready and answers", async () => {
  const view = open();
  view.change(broken);
  await wait(8000);
  expect(view.frame()).not.toBeNull();
  expect(stops()).toEqual([]);
  say(view, { type: "ready" });
  await wait(1000);
  pong(view, 1);
  expect(view.frame()).toBeNull();
  expect(stops()).toEqual([]);
});

test("a view that takes more than 3 s to be ready is logged once, with its widget", async () => {
  const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
  const slow = open();
  await wait(4000);
  say(slow, { type: "ready" });
  say(slow, { type: "ready" });
  expect(warn).toHaveBeenCalledTimes(1);
  expect(warn.mock.calls[0]?.[0]).toBe("external widget countdown was ready after 4.0 s");
  cleanup();
  const quick = open();
  await wait(3000);
  say(quick, { type: "ready" });
  expect(warn).toHaveBeenCalledTimes(1);
  warn.mockRestore();
});

test("the card takes the exact tile size, failed or not, and the view the old name that fits in it", () => {
  const view = open(widget, "1x4");
  const drawn = () => {
    const { width, height } = (view.container.querySelector(".berth-tile") as HTMLElement).style;
    return [width, height];
  };
  expect(drawn()).toEqual(["142px", "642px"]);
  const posted = listen(view);
  say(view, { type: "ready" });
  expect(renders(posted)[0]).toMatchObject({ size: "small" });
  say(view, { type: "failed" });
  expect(screen.getByRole("button", { name: "Recharger" })).toBeTruthy();
  expect(drawn()).toEqual(["142px", "642px"]);
});

const running: ExternalWidget = {
  ...widget,
  access: { program: "mon-jeu.exe", settings: [], version: null },
  allowed: true,
  program: { state: "running" },
};
const waiting: ExternalWidget = { ...running, allowed: false, program: { state: "idle" } };
const dead: ExternalWidget = { ...running, program: { state: "stopped", message: "Le programme de ce widget s’est arrêté." } };
/** Rust tells this window the program's data. */
const told = (payload: unknown) => act(() => handlers.get("berth://external-data")?.forEach((handler) => handler({ payload })));
const replies = (spy: ReturnType<typeof listen>) => spy.mock.calls.map(([data]) => data as { type: string }).filter(({ type }) => type === "reply");
const lastDrawn = (spy: ReturnType<typeof listen>) => (renders(spy).at(-1) as unknown as { data: unknown }).data;
const calls = (name: string) => sent().filter(([command]) => command === name);

test("without the person's agreement no view is loaded, and the tile leads to the question", async () => {
  const view = open(waiting);
  await wait(0);
  expect(view.frame()).toBeNull();
  expect(screen.getByText("Ce widget attend votre accord.")).toBeTruthy();
  expect(calls("external_data")).toEqual([]);
  fireEvent.click(screen.getByRole("button", { name: "Autoriser…" }));
  expect(calls("open_settings")).toEqual([["open_settings", { page: "widgets", target: { allow: widget.id } }]]);
  view.change(running);
  expect(view.frame()).not.toBeNull();
});

test("a new version of a widget once allowed says which, and asks again", () => {
  const view = open({ ...waiting, allowedBefore: true, version: "1.1.0" });
  const text = () => document.querySelector(".berth-tile-message p")?.textContent;
  expect(text()).toBe("Nouvelle version : 1.1.0. Autoriser à nouveau ?");
  expect(screen.getByRole("button", { name: "Autoriser…" })).toBeTruthy();
  view.change({ ...waiting, allowedBefore: true, version: null });
  expect(text()).toBe("Nouvelle version. Autoriser à nouveau ?");
  view.change({ ...waiting, allowedBefore: true, replaced: true, version: "1.1.0" });
  expect(text()).toBe("Ce widget a été remplacé. Autoriser à nouveau ?");
  view.change({ ...waiting, allowedBefore: true, replaced: true, program: null });
  expect(text()).toBe("Ce widget a été remplacé. Autoriser à nouveau ?");
  expect(view.frame()).toBeNull();
});

test("an agreement withdrawn hides the view at once, and drops it once it answers", () => {
  const view = show(running);
  view.change(waiting);
  expect(view.frame()?.style.visibility).toBe("hidden");
  expect(screen.getByText("Ce widget attend votre accord.")).toBeTruthy();
  pong(view, 1);
  expect(view.frame()).toBeNull();
});

test("a program that gave up says why, and « Relancer » starts it again", async () => {
  const view = show(dead);
  expect(view.frame()).toBeNull();
  expect(screen.getByText("Le programme de ce widget s’est arrêté.")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Relancer" }));
  expect(calls("external_restart_tile")).toEqual([["external_restart_tile"]]);
  view.change({ ...running, program: { state: "starting" } });
  expect(view.frame()).not.toBeNull();
});

test("the view gets the last data, then each new one, of its own widget alone", async () => {
  lastData = () => Promise.resolve({ score: 1 });
  const view = show(running);
  const spy = listen(view);
  await wait(0);
  expect(lastDrawn(spy)).toEqual({ score: 1 });
  told({ widget: "autre", revision: running.revision, data: { score: 9 } });
  told("odd");
  expect(lastDrawn(spy)).toEqual({ score: 1 });
  told({ widget: widget.id, revision: running.revision, data: { score: 2 } });
  expect(lastDrawn(spy)).toEqual({ score: 2 });
  // It fails and starts again: the view stays, with what it had.
  view.change({ ...running, program: { state: "waiting" } });
  expect(view.frame()?.style.visibility).toBe("visible");
  expect(lastDrawn(spy)).toEqual({ score: 2 });
});

test("data that comes while the last one is read is not replaced by it", async () => {
  let give: (data: unknown) => void = () => undefined;
  lastData = () => new Promise((resolve) => (give = resolve));
  const view = show(running);
  const spy = listen(view);
  await wait(0);
  told({ widget: widget.id, revision: running.revision, data: { score: 2 } });
  await act(async () => give({ score: 1 }));
  expect(lastDrawn(spy)).toEqual({ score: 2 });
});

test("data given before an agreement was withdrawn does not come back with the next one", async () => {
  const view = show(running);
  await wait(0);
  told({ widget: widget.id, revision: running.revision, data: { score: 2 } });
  view.change(waiting);
  pong(view, 1);
  view.change(running);
  const spy = listen(view);
  say(view, { type: "ready" });
  await wait(0);
  expect(lastDrawn(spy)).toEqual({});
});

test("what the view asks goes to its program, and the answer or the error comes back under its number", async () => {
  const view = show(running);
  const spy = listen(view);
  action = () => Promise.resolve({ ok: 1 });
  say(view, { type: "send", n: 1, name: "image", payload: { id: 4 } });
  await wait(0);
  expect(calls("external_action")).toEqual([["external_action", { name: "image", payload: { id: 4 } }]]);
  action = () => Promise.reject("Le programme n’a pas répondu.");
  say(view, { type: "send", n: 2, name: "image" });
  await wait(0);
  expect(calls("external_action")[1]).toEqual(["external_action", { name: "image", payload: null }]);
  expect(replies(spy)).toEqual([
    { type: "reply", n: 1, result: { ok: 1 } },
    { type: "reply", n: 2, error: "Le programme n’a pas répondu." },
  ]);
  for (const odd of [{ n: "3", name: "x" }, { n: 3 }, { name: "x" }]) say(view, { type: "send", ...odd });
  expect(calls("external_action")).toHaveLength(2);
});

test("a widget without a program asks nothing of Rust, and is told so", async () => {
  const view = show();
  const spy = listen(view);
  say(view, { type: "send", n: 1, name: "image" });
  await wait(0);
  expect(calls("external_action")).toEqual([]);
  expect(replies(spy)).toEqual([{ type: "reply", n: 1, error: "Ce widget n’a pas de programme." }]);
});

test("what the view asks counts among its 20 messages a second", async () => {
  const view = show(running);
  const spy = listen(view);
  for (let n = 1; n <= 21; n++) say(view, { type: "send", n, name: "x" });
  await wait(0);
  expect(calls("external_action")).toHaveLength(20);
  expect(replies(spy)).toContainEqual({ type: "reply", n: 21, error: "Ce widget envoie trop de demandes." });
});

test("an answer to a view that was replaced, or that loaded itself again, is dropped", async () => {
  let answer: (value: unknown) => void = () => undefined;
  action = () => new Promise((resolve) => (answer = resolve));
  const view = show(running);
  const spy = listen(view);
  say(view, { type: "send", n: 1, name: "x" });
  say(view, { type: "ready" });
  await act(async () => answer("old page"));
  expect(replies(spy)).toEqual([]);
  say(view, { type: "send", n: 1, name: "x" });
  view.change({ ...running, revision: running.revision + 1 });
  pong(view, 1);
  const next = listen(view);
  await act(async () => answer("old frame"));
  expect([...replies(spy), ...replies(next)]).toEqual([]);
});

test("a view whose files changed asks nothing of the new program", async () => {
  const view = show(running);
  view.change({ ...running, revision: running.revision + 1 });
  say(view, { type: "send", n: 1, name: "x" });
  await wait(0);
  expect(calls("external_action")).toEqual([]);
});

test("the tile of a widget that waits says its name without what would change it", () => {
  open({ ...waiting, name: "Mon jeu\u202E\n»" });
  expect(screen.getByText("Mon jeu")).toBeTruthy();
});

test("the frame is named after the widget, without what would change the name", () => {
  expect(show({ ...widget, name: "Mon jeu\u202E" }).frame()?.title).toBe("Mon jeu");
});

test("new files get none of the data of the program they replace, which may still speak", async () => {
  let last: unknown = { score: 1 };
  invoke.mockImplementation((name: string) => Promise.resolve(name === "external_data" ? last : undefined));
  const view = open(running);
  await wait(0);
  last = null;
  view.change({ ...running, revision: running.revision + 1 });
  pong(view, 1);
  const posted = listen(view);
  say(view, { type: "ready" });
  await wait(0);
  expect(lastDrawn(posted)).toEqual({});
  told({ widget: widget.id, revision: running.revision, data: { score: 2 } });
  expect(lastDrawn(posted)).toEqual({});
  told({ widget: widget.id, revision: running.revision + 1, data: { score: 3 } });
  expect(lastDrawn(posted)).toEqual({ score: 3 });
});

test("the data of new files that comes before Berth's state says so is read once it does", async () => {
  let last: unknown = null;
  invoke.mockImplementation((name: string) => Promise.resolve(name === "external_data" ? last : undefined));
  const view = open(running);
  await wait(0);
  last = { score: 3 };
  told({ widget: widget.id, revision: running.revision + 1, data: last });
  view.change({ ...running, revision: running.revision + 1 });
  pong(view, 1);
  const posted = listen(view);
  say(view, { type: "ready" });
  await wait(0);
  expect(lastDrawn(posted)).toEqual({ score: 3 });
});
