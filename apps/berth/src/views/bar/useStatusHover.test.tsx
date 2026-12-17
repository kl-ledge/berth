// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));

import { useStatusHover } from "./useStatusHover";

/** A status group as `Status` draws it: one button, a span per pictogram. */
function Group() {
  return (
    <div data-testid="group" {...useStatusHover()}>
      <button type="button" data-testid="button">
        <span data-status-item="volume" data-testid="volume">
          <svg data-testid="volume-icon" />
        </span>
        <span data-status-item="network" data-testid="network" />
        <span data-status-item="battery" data-testid="battery" />
      </button>
    </div>
  );
}

/** Puts the element `id` at `left`, `width` px wide. */
function place(id: string, left: number, width: number) {
  vi.spyOn(screen.getByTestId(id), "getBoundingClientRect").mockReturnValue({
    left,
    width,
    top: 0,
    height: 22,
    right: left + width,
    bottom: 22,
    x: left,
    y: 0,
    toJSON: () => ({}),
  });
}

beforeEach(() => {
  invoke.mockReset();
  invoke.mockResolvedValue(undefined);
  render(<Group />);
  place("volume", 100, 22);
  place("network", 134, 22);
  place("battery", 168, 22);
});

afterEach(cleanup);

/** The pointer messages sent, in order, as `[command, args]`. */
const sent = () => invoke.mock.calls.filter((call) => String(call[0]).startsWith("bar_status_")) as [string, Record<string, unknown>][];
/** The hovers sent, without their stamps. */
const hovers = () => sent().map(([name, args]) => (name === "bar_status_hover" ? args.hover : name));

test("entering the network pictogram reports it with its centre", () => {
  fireEvent.pointerOver(screen.getByTestId("network"));
  expect(hovers()).toEqual([{ item: "network", center: 145 }]);
});

test("moving to the next pictogram reports it; the gap between them reports nothing under the pointer", () => {
  fireEvent.pointerOver(screen.getByTestId("volume-icon"));
  fireEvent.pointerOut(screen.getByTestId("volume-icon"), { relatedTarget: screen.getByTestId("network") });
  fireEvent.pointerOver(screen.getByTestId("network"));
  fireEvent.pointerOut(screen.getByTestId("network"), { relatedTarget: screen.getByTestId("button") });
  fireEvent.pointerOver(screen.getByTestId("button"));
  expect(hovers()).toEqual([{ item: "volume", center: 111 }, { item: "network", center: 145 }, null]);
});

test("leaving the group reports nothing under the pointer", () => {
  fireEvent.pointerOver(screen.getByTestId("battery"));
  fireEvent.pointerOut(screen.getByTestId("battery"), { relatedTarget: document.body });
  expect(hovers()).toEqual([{ item: "battery", center: 179 }, null]);
});

test("a press dismisses the bubble, even with nothing reported", () => {
  fireEvent.pointerDown(screen.getByTestId("button"));
  fireEvent.pointerOver(screen.getByTestId("network"));
  fireEvent.pointerDown(screen.getByTestId("network"));
  expect(hovers()).toEqual(["bar_status_dismiss", { item: "network", center: 145 }, "bar_status_dismiss"]);
});

test("the pointer leaving the window, or the window losing the focus, reports nothing under the pointer", () => {
  fireEvent.pointerOver(screen.getByTestId("network"));
  fireEvent.mouseLeave(document.documentElement);
  fireEvent.pointerOver(screen.getByTestId("battery"));
  fireEvent.blur(window);
  expect(hovers()).toEqual([{ item: "network", center: 145 }, null, { item: "battery", center: 179 }, null]);
});

test("every message is stamped in one growing count", () => {
  fireEvent.pointerOver(screen.getByTestId("volume"));
  fireEvent.pointerDown(screen.getByTestId("volume"));
  fireEvent.pointerOver(screen.getByTestId("network"));
  fireEvent.pointerOut(screen.getByTestId("network"), { relatedTarget: document.body });
  const stamps = sent().map(([, args]) => args.stamp as { session: string; seq: number });
  expect(stamps).toHaveLength(4);
  expect(new Set(stamps.map((stamp) => stamp.session)).size).toBe(1);
  const seqs = stamps.map((stamp) => stamp.seq);
  expect(seqs).toEqual([...seqs].sort((a, b) => a - b));
  expect(new Set(seqs).size).toBe(4);
});

test("the same pictogram, or nothing, reported twice in a row is sent once", () => {
  fireEvent.pointerOver(screen.getByTestId("volume"));
  fireEvent.pointerOver(screen.getByTestId("volume-icon"));
  fireEvent.pointerOut(screen.getByTestId("volume"), { relatedTarget: document.body });
  fireEvent.mouseLeave(document.documentElement);
  fireEvent.blur(window);
  expect(hovers()).toEqual([{ item: "volume", center: 111 }, null]);
});
