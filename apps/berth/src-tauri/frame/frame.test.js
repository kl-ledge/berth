// @vitest-environment jsdom
/* global document, window, console, AbortController, MessageEvent, MouseEvent, Event */
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import source from "./frame.js?raw";

const render = vi.fn();
/** What the view's import gives; a test may make it fail. */
let load;

/** Runs the page's script. The view it imports exists only in a widget's folder: `load` stands for it. */
function start() {
  const viewImport = 'import("../view.js")';
  expect(source).toContain(viewImport);
  new Function("load", source.replace(viewImport, "load()"))(() => load());
}

const posted = vi.spyOn(window, "postMessage").mockImplementation(() => undefined);
const now = new Date(2026, 11, 30, 10, 0);
const place = { size: "wide", cols: 3, rows: 1, width: 424, height: 120 };
const state = { type: "render", ...place, now, settings: { titre: "Ski" }, data: null, tokens: { "--at-ink": "#fff" }, bare: true };

// Each start listens again: the last test's listeners go with its signal.
let listening;
for (const target of [window, document.documentElement]) {
  const add = target.addEventListener.bind(target);
  target.addEventListener = (type, listener, options) => add(type, listener, { ...options, signal: listening.signal });
}

/** Delivers `data` as posted by `source`; the page is its own parent in jsdom. */
const receive = (data, source = window) => window.dispatchEvent(new MessageEvent("message", { data, source }));
const sent = (type) => posted.mock.calls.map(([message]) => message).filter((message) => message.type === type);

beforeEach(() => {
  posted.mockClear();
  render.mockReset();
  load = async () => ({ render });
  document.body.innerHTML = '<div id="tile"></div>';
  listening = new AbortController();
  vi.spyOn(console, "error").mockImplementation(() => undefined);
});
afterEach(() => {
  listening.abort();
  for (const name of ["data-bare", "data-fade", "data-theme", "style"]) document.documentElement.removeAttribute(name);
});

test("a render reaches the view with the state, the tokens and the bare mark", async () => {
  start();
  expect(sent("ready")).toHaveLength(1);
  receive(state);
  await vi.waitFor(() => expect(render).toHaveBeenCalledTimes(1));
  const [tile, props] = render.mock.calls[0];
  expect(tile).toBe(document.getElementById("tile"));
  expect(props).toEqual({ ...place, now, settings: { titre: "Ski" }, data: null, send: expect.any(Function) });
  expect(document.documentElement.style.getPropertyValue("--at-ink")).toBe("#fff");
  expect(document.documentElement.hasAttribute("data-bare")).toBe(true);
  receive({ ...state, bare: false });
  expect(document.documentElement.hasAttribute("data-bare")).toBe(false);
  expect(sent("failed")).toEqual([]);
});

test("a render fades the page as its tile, in the tile's theme", async () => {
  start();
  const root = document.documentElement;
  for (const [transparency, t, fade] of [
    [0, "0", undefined],
    [50, "0.5", "near"],
    [60, "0.6", "far"],
    [100, "1", undefined],
  ]) {
    receive({ ...state, transparency, bare: transparency === 100, theme: "light" });
    expect([root.style.getPropertyValue("--t"), root.dataset.fade]).toEqual([t, fade]);
    expect(root.hasAttribute("data-bare")).toBe(transparency === 100);
    expect(root.dataset.theme).toBe("light");
  }
  // The view is given nothing new.
  await vi.waitFor(() => expect(render).toHaveBeenCalledTimes(4));
  expect(Object.keys(render.mock.calls[3][1]).sort()).toEqual([...Object.keys(place), "data", "now", "send", "settings"].sort());
});

test("a render that says no transparency leaves none", () => {
  start();
  receive({ ...state, transparency: 60, bare: false, theme: "light" });
  receive(state);
  const root = document.documentElement;
  expect([root.style.getPropertyValue("--t"), root.dataset.fade, root.hasAttribute("data-bare")]).toEqual(["", undefined, true]);
  // « Sans fond » was always dark.
  expect(root.dataset.theme).toBe("dark");
});

test("a message from another window is ignored", () => {
  start();
  receive({ type: "ping", n: 7 }, null);
  expect(sent("pong")).toEqual([]);
  receive({ type: "ping", n: 7 });
  expect(sent("pong")).toEqual([{ type: "pong", n: 7 }]);
});

test.each([
  [
    "throws",
    () =>
      render.mockImplementation(() => {
        throw new Error("x");
      }),
  ],
  ["rejects", () => render.mockRejectedValue(new Error("x"))],
  ["is not there", () => (load = async () => ({ render: undefined }))],
])("a view whose render %s has failed", async (_, arrange) => {
  arrange();
  start();
  receive(state);
  await vi.waitFor(() => expect(sent("failed")).toHaveLength(1));
});

test("a view that does not load has failed, before any render", async () => {
  load = async () => {
    throw new Error("x");
  };
  start();
  await vi.waitFor(() => expect(sent("failed")).toHaveLength(1));
});

test("presses outside a button, right clicks and the pointer are handed over", () => {
  start();
  const tile = document.getElementById("tile");
  tile.innerHTML = "<button><i></i></button><p></p>";
  tile.querySelector("i").dispatchEvent(new MouseEvent("mousedown", { bubbles: true }));
  expect(sent("press")).toEqual([]);
  tile.querySelector("p").dispatchEvent(new MouseEvent("mousedown", { bubbles: true, button: 1 }));
  expect(sent("press")).toEqual([{ type: "press", button: 1 }]);
  // A view that keeps its events to itself still has the tile's menu.
  tile.addEventListener("contextmenu", (event) => event.stopPropagation());
  tile.addEventListener("mousedown", (event) => event.stopPropagation());
  tile.querySelector("i").dispatchEvent(new MouseEvent("mousedown", { bubbles: true, button: 2 }));
  expect(sent("press").at(-1)).toEqual({ type: "press", button: 2 });
  const click = new MouseEvent("contextmenu", { bubbles: true, cancelable: true });
  tile.dispatchEvent(click);
  expect(click.defaultPrevented).toBe(true);
  expect(sent("menu")).toHaveLength(1);
  document.documentElement.dispatchEvent(new Event("pointerenter"));
  document.documentElement.dispatchEvent(new Event("pointerleave"));
  expect(sent("hover").map((message) => message.over)).toEqual([true, false]);
});

test("send asks the tile under a number, and settles with the answer that carries it", async () => {
  start();
  receive(state);
  await vi.waitFor(() => expect(render).toHaveBeenCalled());
  const { send } = render.mock.calls[0][1];
  const [first, second] = [send("image", { id: 4 }), send("vider")];
  expect(sent("send")).toEqual([
    { type: "send", n: 1, name: "image", payload: { id: 4 } },
    { type: "send", n: 2, name: "vider", payload: undefined },
  ]);
  receive({ type: "reply", n: 2, error: "Refusé." });
  receive({ type: "reply", n: 1, result: "ok" }, null);
  receive({ type: "reply", n: 1, result: "png" });
  receive({ type: "reply", n: 1, result: "late" });
  await expect(first).resolves.toBe("png");
  await expect(second).rejects.toThrow("Refusé.");
});

test("a payload that cannot be sent rejects", async () => {
  start();
  receive(state);
  await vi.waitFor(() => expect(render).toHaveBeenCalled());
  posted.mockImplementationOnce(() => {
    throw new Error("could not be cloned");
  });
  await expect(render.mock.calls[0][1].send("x", () => undefined)).rejects.toThrow("could not be cloned");
});

test("a bar call gives the line back as text, under its number, and never draws the tile", async () => {
  const bar = vi.fn(async () => ({ parts: [{ text: "44 j" }], title: null }));
  load = async () => ({ render, bar });
  start();
  receive({ type: "bar", n: 3, now, settings: { titre: "Ski" }, data: {} });
  await vi.waitFor(() => expect(sent("line")).toHaveLength(1));
  expect(sent("line")).toEqual([{ type: "line", n: 3, json: '{"parts":[{"text":"44 j"}],"title":null}' }]);
  expect(bar).toHaveBeenCalledWith({ now, settings: { titre: "Ski" }, data: {} });
  expect(render).not.toHaveBeenCalled();
});

test("what cannot be a line is said, and the frame stays alive", async () => {
  const loop = {};
  loop.self = loop;
  const cases = [
    [undefined, { type: "bad", n: 1, why: "noBar" }],
    [() => Promise.reject(new Error("non")), { type: "bad", n: 1, why: "threw" }],
    [
      () => {
        throw new Error("non");
      },
      { type: "bad", n: 1, why: "threw" },
    ],
    [() => loop, { type: "bad", n: 1, why: "threw" }],
    // Refused by Rust, as anything that is not an object.
    [() => undefined, { type: "line", n: 1, json: "false" }],
    [() => () => 1, { type: "line", n: 1, json: "false" }],
    [() => null, { type: "line", n: 1, json: "null" }],
  ];
  for (const [bar, answer] of cases) {
    posted.mockClear();
    listening.abort();
    listening = new AbortController();
    load = async () => ({ render, bar });
    start();
    receive({ type: "bar", n: 1, now, settings: {}, data: {} });
    await vi.waitFor(() => expect(posted.mock.calls.map(([message]) => message)).toContainEqual(answer));
    receive({ type: "ping", n: 9 });
    expect(sent("pong")).toHaveLength(1);
    expect(sent("failed")).toEqual([]);
  }
});
