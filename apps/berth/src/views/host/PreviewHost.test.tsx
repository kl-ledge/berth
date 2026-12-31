// @vitest-environment jsdom
import { act, cleanup, render } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";
import type { ExternalWidget } from "../../lib/snapshot";

const invoke = vi.fn(() => Promise.resolve());
vi.mock("@tauri-apps/api/core", () => ({ invoke: () => invoke() }));

import { PreviewHost } from "./PreviewHost";

const widget = fixture.external[0] as ExternalWidget;
const other = { ...widget, id: "meteo" };
const root = document.documentElement;
/** The settings page around the host. */
const page = { postMessage: vi.fn() };
const show = {
  type: "show",
  widget,
  size: "2x1",
  now: new Date(2026, 11, 31),
  phase: "live",
  root: { theme: "dark", accent: { "--at-coral": "#123456" } },
};

beforeEach(() => {
  vi.useFakeTimers();
  vi.stubGlobal("parent", page);
  page.postMessage.mockClear();
  invoke.mockClear();
  document.head.replaceChildren();
});
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  vi.useRealTimers();
  for (const name of ["style", "data-theme"]) root.removeAttribute(name);
});

function send(data: unknown, source: unknown = page, origin = window.location.origin) {
  const event = new MessageEvent("message", { data, origin });
  Object.defineProperty(event, "source", { value: source });
  act(() => void window.dispatchEvent(event));
}
const frames = () => [...document.querySelectorAll("iframe")];
const view = () => frames()[0]?.contentWindow;

test("it says hello to its own origin, and draws the widget it is shown, in the page's theme and accent", () => {
  render(<PreviewHost />);
  expect(page.postMessage).toHaveBeenCalledWith({ type: "hello" }, window.location.origin);
  expect(frames()).toEqual([]);
  send(show);
  expect(frames().map((frame) => frame.getAttribute("src"))).toEqual([`http://berth-widget.${widget.id}-widget.localhost/`]);
  expect([root.dataset.theme, root.style.getPropertyValue("--at-coral")]).toEqual(["dark", "#123456"]);
});

test("it listens to its parent alone, at its own origin", () => {
  render(<PreviewHost />);
  send(show, window);
  send(show, null);
  send(show, page, "http://berth-widget.countdown-widget.localhost");
  send({ ...show, phase: "odd" });
  expect(frames()).toEqual([]);
});

test("it may frame its widget alone, and never shows a second one", () => {
  render(<PreviewHost />);
  send(show);
  send({ ...show, widget: other });
  const policies = [...document.head.querySelectorAll<HTMLMetaElement>('meta[http-equiv="Content-Security-Policy"]')].map((meta) => meta.content);
  expect(policies).toEqual([`frame-src http://berth-widget.${widget.id}-widget.localhost`]);
  expect(frames().map((frame) => frame.getAttribute("src"))).toEqual([`http://berth-widget.${widget.id}-widget.localhost/`]);
});

test("it passes on the view's life, none of its gestures, and calls no command", () => {
  render(<PreviewHost />);
  send(show);
  send({ type: "ready" }, view());
  for (const gesture of [{ type: "press", button: 0 }, { type: "menu" }, { type: "hover", over: true }]) send(gesture, view());
  page.postMessage.mockClear();
  send({ type: "failed" }, view());
  expect(page.postMessage.mock.calls).toEqual([[{ type: "life", event: "failed" }, window.location.origin]]);
  expect(invoke).not.toHaveBeenCalled();
});

test("a view that leaves is asked whether it answers", () => {
  render(<PreviewHost />);
  send(show);
  send({ type: "ready" }, view());
  const asked = vi.spyOn(view() as Window, "postMessage");
  send({ ...show, phase: "failed" });
  expect(asked).toHaveBeenCalledWith({ type: "ping", n: 1 }, "*");
  send({ type: "pong", n: 1 }, view());
  expect(page.postMessage).toHaveBeenLastCalledWith({ type: "life", event: "answered" }, window.location.origin);
});

test("the view gets the program's data, and may ask it for nothing", async () => {
  render(<PreviewHost />);
  send({ ...show, widget: { ...widget, allowed: true, program: { state: "running" } }, data: { score: 1 } });
  const posted = vi.spyOn(view() as Window, "postMessage");
  send({ type: "ready" }, view());
  expect(posted).toHaveBeenLastCalledWith(expect.objectContaining({ type: "render", data: { score: 1 } }), "*");
  send({ type: "send", n: 1, name: "x" }, view());
  await act(async () => undefined);
  expect(posted).toHaveBeenLastCalledWith({ type: "reply", n: 1, error: "Un aperçu ne demande rien au programme." }, "*");
  expect(invoke).not.toHaveBeenCalled();
});

test("for the bar it asks the view for its line, never for a tile, and passes the line on", () => {
  render(<PreviewHost />);
  send({ ...show, size: "bar" });
  const posted = vi.spyOn(view() as Window, "postMessage").mockImplementation(() => undefined);
  send({ type: "ready" }, view());
  expect(posted.mock.calls.map(([message]) => (message as unknown as { type: string }).type)).toEqual(["bar"]);
  send({ type: "line", n: 1, json: "null" }, view());
  expect(page.postMessage).toHaveBeenLastCalledWith({ type: "line", line: null }, window.location.origin);
});

test("a tile's view is not swapped for the bar's while it is still asked whether it answers", () => {
  render(<PreviewHost />);
  send(show);
  const [frame] = frames();
  const posted = vi.spyOn(view() as Window, "postMessage").mockImplementation(() => undefined);
  send({ type: "ready" }, view());
  send({ ...show, size: "bar", phase: "checking" });
  expect(frames()).toEqual([frame]);
  const types = posted.mock.calls.map(([message]) => (message as unknown as { type: string }).type);
  expect(types).toContain("ping");
  expect(types).not.toContain("bar");
});
