// @vitest-environment jsdom
import { cleanup, createEvent, fireEvent, render, waitFor } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";

let snapshot: unknown = fixture;
const invoke = vi.fn((name: string) => Promise.resolve(name === "get_snapshot" ? snapshot : undefined));

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: [string]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => undefined) }));

import { WidgetWindow } from "./WidgetWindow";

afterEach(() => {
  cleanup();
  snapshot = fixture;
});

test("a right click opens the tile menu instead of the webview's", async () => {
  const { container } = render(<WidgetWindow id={1} />);
  await waitFor(() => expect(container.firstElementChild).not.toBeNull());
  const tile = container.firstElementChild as Element;
  const event = createEvent.contextMenu(tile);
  fireEvent(tile, event);
  expect(event.defaultPrevented).toBe(true);
  expect(invoke).toHaveBeenCalledWith("open_menu", { target: { kind: "tile", id: 1 } });
});

test("a left press on a tile closes an open menu, which keeps the focus otherwise", async () => {
  const { container } = render(<WidgetWindow id={1} />);
  await waitFor(() => expect(container.firstElementChild).not.toBeNull());
  invoke.mockClear();
  fireEvent.mouseDown(container.firstElementChild as Element, { button: 0 });
  expect(invoke.mock.calls.map((call) => call[0])).toEqual(["close_menu", "widget_grab"]);
  invoke.mockClear();
  fireEvent.mouseDown(container.firstElementChild as Element, { button: 2 });
  expect(invoke).not.toHaveBeenCalled();
});

test("an opaque card sits inside its shadow margin and marks the root opaque", async () => {
  const { container } = render(<WidgetWindow id={1} />);
  await waitFor(() => expect(container.firstElementChild).not.toBeNull());
  const card = container.firstElementChild?.firstElementChild as HTMLElement;
  expect([card.style.left, card.style.top]).toEqual(["10px", "6px"]);
  expect(document.documentElement.dataset.surface).toBe("opaque");
});

test("a glass card fills its window and marks the root with its surface", async () => {
  snapshot = { ...fixture, settings: { ...fixture.settings, surface: "liquid" } };
  const { container } = render(<WidgetWindow id={1} />);
  await waitFor(() => expect(container.firstElementChild).not.toBeNull());
  const card = container.firstElementChild?.firstElementChild as HTMLElement;
  expect([card.style.left, card.style.top]).toEqual(["0px", "0px"]);
  expect(document.documentElement.dataset.surface).toBe("liquid");
});

test("the frame carries the glass radius for the widget scale", async () => {
  snapshot = { ...fixture, settings: { ...fixture.settings, surface: "translucent", widgetPct: 150 } };
  const { container } = render(<WidgetWindow id={1} />);
  await waitFor(() => expect(container.firstElementChild).not.toBeNull());
  const frame = container.firstElementChild as HTMLElement;
  expect(frame.style.getPropertyValue("--glass-radius")).toBe(`${800 / 150}px`);
});
