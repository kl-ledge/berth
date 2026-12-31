// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import fixture from "../../../../../../crates/berth-core/tests/fixtures/snapshot.json";
import type { ExternalWidget } from "../../../lib/snapshot";

/** How `external_stop_preview` answers; a test replaces it to hold the answer back. */
let stopped: () => Promise<void> = () => Promise.resolve();
const invoke = vi.fn((name: string) => (name === "external_stop_preview" ? stopped() : Promise.resolve()));
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: [string]) => invoke(...args) }));

const handlers = new Map<string, (event: { payload: unknown }) => void>();
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, handler: (event: { payload: unknown }) => void) => {
    handlers.set(name, handler);
    return Promise.resolve(() => handlers.delete(name));
  },
}));

import { InstalledPreview, Previews } from "./InstalledPreview";

const FAILED = "Ce widget a rencontré une erreur.";
const TOOK = "Cet aperçu a voulu prendre le clavier.";
const widget = fixture.external[0] as ExternalWidget;
const other = { ...widget, id: "meteo", name: "Météo" };
const broken = { ...widget, error: "widget.json : « name » manque." };
const now = new Date(2026, 11, 31);
const root = document.documentElement;

beforeEach(() => {
  vi.useFakeTimers();
  invoke.mockClear();
  stopped = () => Promise.resolve();
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  Reflect.deleteProperty(document, "activeElement");
  root.removeAttribute("data-theme");
  vi.useRealTimers();
});

/** The settings window on the page of `shown`, or on the list. */
const at = (shown: ExternalWidget | null) => <Previews>{shown && <InstalledPreview key={shown.id} widget={shown} size="2x1" now={now} />}</Previews>;
const frames = () => [...document.querySelectorAll("iframe")];
const windowOf = (frame: HTMLIFrameElement | undefined) => frame?.contentWindow as Window;
function say(frame: HTMLIFrameElement | undefined, data: unknown, { source = windowOf(frame), origin = window.location.origin } = {}) {
  act(() => void window.dispatchEvent(new MessageEvent("message", { data, source, origin })));
}
const life = (frame: HTMLIFrameElement | undefined, event: string) => say(frame, { type: "life", event });
const stops = () => (invoke.mock.calls as unknown[][]).filter(([name]) => name === "external_stop_preview");
/** Rust shows the window, or hides or minimizes it. */
const turn = (shown: boolean) => act(() => handlers.get("berth://settings-shown")?.({ payload: shown }));
const settle = () => act(() => vi.advanceTimersByTimeAsync(0));
/** Opens the page of `shown`, its host document loaded. */
function open(shown = widget) {
  const page = render(at(shown));
  const [frame] = frames();
  const posted = frame ? vi.spyOn(windowOf(frame), "postMessage") : undefined;
  if (frame) say(frame, { type: "hello" });
  return { ...page, frame, posted, go: (next: ExternalWidget | null) => page.rerender(at(next)) };
}

test("the preview is a page of its own, out of reach of the keyboard, named after the widget", () => {
  const { frame, posted, container } = open();
  expect(frame?.getAttribute("src")).toBe("/index.html?view=preview-host");
  expect([frame?.hasAttribute("inert"), frame?.tabIndex, frame?.hasAttribute("title")]).toEqual([true, -1, false]);
  expect(screen.getByRole("group", { name: `Aperçu de ${widget.name}` })).toBeTruthy();
  expect(container.querySelectorAll("button, a, input, [tabindex='0']")).toHaveLength(0);
  expect(posted).toHaveBeenCalledWith(expect.objectContaining({ type: "show", widget, size: "2x1", now, phase: "live" }), window.location.origin);
});

test("it follows the page's theme", async () => {
  root.dataset.theme = "light";
  const { posted } = open();
  expect(posted).toHaveBeenLastCalledWith(expect.objectContaining({ root: expect.objectContaining({ theme: "light" }) }), expect.anything());
  root.dataset.theme = "dark";
  await settle();
  expect(posted).toHaveBeenLastCalledWith(expect.objectContaining({ root: expect.objectContaining({ theme: "dark" }) }), expect.anything());
});

test("only its own host document is heard", () => {
  const { frame } = open();
  say(frame, { type: "life", event: "failed" }, { source: window });
  say(frame, { type: "life", event: "failed" }, { origin: "http://berth-widget.countdown-widget.localhost" });
  say(frame, { type: "life", event: "drop" });
  expect(screen.queryByText(FAILED)).toBeNull();
  life(frame, "failed");
  expect(screen.getByText(FAILED)).toBeTruthy();
});

test("a stuck view has its process ended before « Recharger » makes a new frame", async () => {
  let release = () => {};
  stopped = () => new Promise((resolve) => (release = resolve));
  const { frame } = open();
  life(frame, "stuck");
  expect(stops()).toEqual([["external_stop_preview", { widget: widget.id }]]);
  expect(screen.getByText(FAILED)).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Recharger" }));
  expect(frames()).toEqual([frame]);
  release();
  await settle();
  expect(frames()).toHaveLength(1);
  expect(frames()[0]).not.toBe(frame);
  expect(screen.queryByText(FAILED)).toBeNull();
});

/** Every way out of a preview, from the page of `widget`. */
const WAYS: readonly (readonly [string, (page: ReturnType<typeof open>) => void])[] = [
  ["back to the list", (page) => page.go(null)],
  ["another widget", (page) => page.go(other)],
  ["the window hidden", () => turn(false)],
  ["the widget in error", (page) => page.go(broken)],
];

test.each(WAYS)("%s: the frame stays, hidden, until its view answers, and nothing is ended", (_way, leave) => {
  const page = open();
  leave(page);
  expect(frames()).toContain(page.frame);
  expect(page.frame?.style.visibility).toBe("hidden");
  expect(page.posted).toHaveBeenLastCalledWith(expect.objectContaining({ phase: "failed" }), expect.anything());
  life(page.frame, "answered");
  expect(frames()).not.toContain(page.frame);
  expect(stops()).toEqual([]);
});

test.each(WAYS)("%s, with a view that does not answer: its process is ended, then the frame goes", async (_way, leave) => {
  const page = open();
  leave(page);
  life(page.frame, "stuck");
  expect(stops()).toEqual([["external_stop_preview", { widget: widget.id }]]);
  await settle();
  expect(frames()).not.toContain(page.frame);
});

test("no frame while the window is hidden, and a new one when it shows again", () => {
  const page = render(at(null));
  turn(false);
  page.rerender(at(widget));
  expect(frames()).toEqual([]);
  turn(true);
  expect(frames()).toHaveLength(1);
});

test("a window only covered by another keeps its preview, whatever the browser says of the page", () => {
  const { frame } = open();
  Object.defineProperty(document, "visibilityState", { configurable: true, get: () => "hidden" });
  act(() => void document.dispatchEvent(new Event("visibilitychange")));
  Reflect.deleteProperty(document, "visibilityState");
  expect(frames()).toEqual([frame]);
  expect(frame?.style.visibility).toBe("visible");
});

test("a widget in error has no frame, and says so", () => {
  open(broken);
  expect(frames()).toEqual([]);
  expect(screen.getByText(FAILED)).toBeTruthy();
});

test("a page left before its host document loaded leaves nothing behind: no view was started", () => {
  const page = render(at(widget));
  page.rerender(at(null));
  expect(frames()).toEqual([]);
  expect(stops()).toEqual([]);
});

test("coming back before the old view answered waits for it, then starts anew", () => {
  const page = open();
  page.go(null);
  page.go(widget);
  expect(frames()).toEqual([page.frame]);
  expect(screen.queryByText(FAILED)).toBeNull();
  life(page.frame, "answered");
  expect(frames()).toHaveLength(1);
  expect(frames()[0]).not.toBe(page.frame);
});

test("the view may not take the focus, by the policy of its frame", () => {
  expect(open().frame?.getAttribute("allow")).toBe("focus-without-user-activation 'none'");
});

/** The view takes the focus: the page sees its frame become the active element, and its window lose the focus. */
function steal(frame: HTMLIFrameElement | undefined) {
  Object.defineProperty(document, "activeElement", { configurable: true, get: () => frame });
  const given = vi.spyOn(HTMLElement.prototype, "focus").mockImplementation(() => void Reflect.deleteProperty(document, "activeElement"));
  const taken = vi.spyOn(HTMLElement.prototype, "blur").mockImplementation(() => void Reflect.deleteProperty(document, "activeElement"));
  const tell = () => {
    act(() => void window.dispatchEvent(new Event("blur")));
    // Given back during the event, the page would have the field and the frame the keys.
    expect([given.mock.calls, taken.mock.calls]).toEqual([[], []]);
    act(() => vi.advanceTimersByTime(0));
  };
  return { given, taken, tell };
}

test.each([
  ["when the window tells", (tell: () => void) => tell()],
  ["within 100 ms when nothing tells", () => act(() => vi.advanceTimersByTime(100))],
])("a view that takes the focus loses it to the field that had it, and is let go: %s", (_when, notice) => {
  const field = document.body.appendChild(document.createElement("input"));
  const { frame } = open();
  field.focus();
  const { given, taken, tell } = steal(frame);
  notice(tell);
  expect(given.mock.contexts).toEqual([field]);
  expect(taken).not.toHaveBeenCalled();
  expect(document.activeElement).toBe(field);
  expect(screen.getByText(TOOK)).toBeTruthy();
  expect(screen.queryByText(FAILED)).toBeNull();
  life(frame, "answered");
  expect(frames()).toEqual([]);
  expect(stops()).toEqual([]);
  vi.restoreAllMocks();
  field.remove();
});

test("a view that takes the focus when nothing had it gives it back to the page", () => {
  const field = document.body.appendChild(document.createElement("input"));
  const { frame } = open();
  field.focus();
  field.blur();
  act(() => vi.advanceTimersByTime(100));
  const { given, taken, tell } = steal(frame);
  tell();
  expect(taken.mock.contexts).toEqual([frame]);
  expect(given).not.toHaveBeenCalled();
  vi.restoreAllMocks();
  field.remove();
});

test("a view that takes the focus while new files wait for its answer is let go too, then replaced", () => {
  const page = open();
  page.go({ ...widget, revision: widget.revision + 1 });
  steal(page.frame).tell();
  expect(page.frame?.style.visibility).toBe("hidden");
  expect(page.posted).toHaveBeenLastCalledWith(expect.objectContaining({ phase: "failed" }), expect.anything());
  life(page.frame, "answered");
  expect(frames()).toHaveLength(1);
  expect(frames()[0]).not.toBe(page.frame);
  expect(stops()).toEqual([]);
});

test.each<readonly [string, (page: ReturnType<typeof open>) => void]>([
  ["after a first theft", (page) => steal(page.frame).tell()],
  ["once its page was left", (page) => page.go(null)],
])("a view already let go that takes the focus has its process ended, without waiting for its answer: %s", async (_when, letGo) => {
  const page = open();
  letGo(page);
  expect(stops()).toEqual([]);
  vi.restoreAllMocks();
  steal(page.frame).tell();
  expect(stops()).toEqual([["external_stop_preview", { widget: widget.id }]]);
  await settle();
  expect(frames()).toEqual([]);
});

test("the focus is never given to another preview's frame", () => {
  const field = document.body.appendChild(document.createElement("input"));
  const page = open();
  field.focus();
  page.go(other);
  const [old, next] = frames();
  // The new preview's guard sees the old frame with the focus, then its own.
  Object.defineProperty(document, "activeElement", { configurable: true, get: () => old });
  act(() => vi.advanceTimersByTime(100));
  say(next, { type: "hello" });
  const { given, tell } = steal(next);
  tell();
  expect(given.mock.contexts).toEqual([field]);
  field.remove();
});

test("a frame that goes with the focus leaves it to the field that had it", () => {
  const field = document.body.appendChild(document.createElement("input"));
  const { frame } = open();
  field.focus();
  life(frame, "failed");
  // Taken since the last look: the browser gives it to the body once the frame is gone.
  field.blur();
  life(frame, "answered");
  expect(frames()).toEqual([]);
  expect(document.activeElement).toBe(field);
  field.remove();
});

test("another window that takes the focus changes nothing", () => {
  const { frame } = open();
  act(() => void window.dispatchEvent(new Event("blur")));
  act(() => vi.advanceTimersByTime(200));
  expect(frames()).toEqual([frame]);
  expect(screen.queryByText(FAILED)).toBeNull();
});

test("new files of the widget load it again once the old view answered", () => {
  const page = open();
  page.go({ ...widget, revision: widget.revision + 1 });
  expect(frames()).toEqual([page.frame]);
  life(page.frame, "answered");
  expect(frames()[0]).not.toBe(page.frame);
});

const running: ExternalWidget = {
  ...widget,
  access: { program: "mon-jeu.exe", settings: [], version: null },
  allowed: true,
  program: { state: "running" },
};
const onAllow = vi.fn();
const withData = (shown: ExternalWidget, live: { widget: string; data: unknown } | null) => (
  <Previews live={live}>
    <InstalledPreview widget={shown} size="2x1" now={now} onAllow={onAllow} />
  </Previews>
);

test("without the person's agreement the preview loads no page, and asks for it", () => {
  render(withData({ ...running, allowed: false, program: { state: "idle" } }, null));
  expect(frames()).toEqual([]);
  expect(screen.getByText("Ce widget attend votre accord.")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Autoriser…" }));
  expect(onAllow).toHaveBeenCalledOnce();
});

test("a program that gave up is started again from the preview", () => {
  render(withData({ ...running, program: { state: "stopped", message: "Node.js n’est pas installé sur ce PC." } }, null));
  expect(frames()).toEqual([]);
  expect(screen.getByText("Node.js n’est pas installé sur ce PC.")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Relancer" }));
  expect((invoke.mock.calls as unknown[][]).filter(([name]) => name === "external_restart")).toEqual([["external_restart", { widget: widget.id }]]);
});

test("the preview shows the data of its own widget alone", () => {
  const page = render(withData(running, { widget: "meteo", data: { score: 9 } }));
  const [frame] = frames();
  const posted = vi.spyOn(windowOf(frame), "postMessage");
  say(frame, { type: "hello" });
  expect(posted).toHaveBeenLastCalledWith(expect.objectContaining({ type: "show", data: null }), expect.anything());
  page.rerender(withData(running, { widget: widget.id, data: { score: 1 } }));
  expect(posted).toHaveBeenLastCalledWith(expect.objectContaining({ data: { score: 1 } }), expect.anything());
});
