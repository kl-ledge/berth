// @vitest-environment jsdom
import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { ExternalBar, ExternalWidget, Snapshot } from "../../lib/snapshot";

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => Promise.resolve() }));

import { BarWidgets } from "./BarWidgets";
import { barSnapshot, line, text, VACATION, withBar } from "./testingLine";
import type { BarPanelState } from "./useBarPanel";

const panel = { open: null, toggle: vi.fn(), show: vi.fn() } as unknown as BarPanelState;
const bar = (snapshot: Snapshot, editing = false) => <BarWidgets snapshot={snapshot} editing={editing} zoom={1} panel={panel} />;
const show = (state: ExternalBar["state"], changes: Partial<ExternalBar> = {}) => render(bar(barSnapshot([withBar(state, changes)])));
const button = () => screen.getByRole("button", { name: "Compte à rebours" });
const names = () => screen.queryAllByRole("button").map((one) => one.getAttribute("aria-label"));
const parts = () => [...button().querySelectorAll<HTMLElement>("[data-tone]")];

beforeEach(() => {
  vi.useFakeTimers();
  document.documentElement.dataset.motion = "full";
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  delete document.documentElement.dataset.motion;
});

test("the parts are drawn in order, each with its kind, tone, weight and way of giving room", () => {
  show(
    line([
      { icon: "M4 4h16v16H4z", tone: "accent" },
      text("44 j", { strong: true }),
      text("Vacances", { tone: "soft", shrink: true }),
      { badge: "+2", tone: "error" },
    ]),
  );
  expect(parts().map((part) => [part.dataset["part"], part.dataset["tone"], part.textContent])).toEqual([
    ["icon", "accent", ""],
    ["text", "normal", "44 j"],
    ["text", "soft", "Vacances"],
    ["badge", "error", "+2"],
  ]);
  expect(parts()[0]?.querySelector("path")?.getAttribute("d")).toBe("M4 4h16v16H4z");
  expect(parts().map((part) => [part.hasAttribute("data-strong"), part.hasAttribute("data-shrink")])).toEqual([
    [false, false],
    [true, false],
    [false, true],
    [false, false],
  ]);
});

test("what a view writes is text, never HTML", () => {
  show(line([text("<b>gras</b>"), { badge: "<img src=x>", tone: "normal" }]));
  expect(parts().map((part) => part.textContent)).toEqual(["<b>gras</b>", "<img src=x>"]);
  expect(button().querySelector("b, img")).toBeNull();
});

test("the button is named after the widget and described by the line; the tooltip has it whole, then its title", () => {
  show(line([{ icon: "M0 0z", tone: "normal" }, text("44 j"), { badge: "2", tone: "normal" }], { title: "Avant les vacances" }));
  expect(button().getAttribute("aria-description")).toBe("44 j 2, Avant les vacances");
  expect(button().querySelector("[title]")?.getAttribute("title")).toBe("44 j 2, Avant les vacances");
  cleanup();
  show(line([{ icon: "M0 0z", tone: "normal" }], { title: "Tout va bien" }));
  expect(button().getAttribute("aria-description")).toBe("Tout va bien");
  cleanup();
  show({ kind: "waiting" });
  expect(button().hasAttribute("aria-description")).toBe(false);
});

test.each(["waiting", "stopped"] as const)("%s: the widget's icon and name, in the second ink", (kind) => {
  show({ kind });
  expect(parts().map((part) => [part.dataset["part"], part.dataset["tone"], part.textContent])).toEqual([
    ["icon", "soft", ""],
    ["text", "soft", "Compte à rebours"],
  ]);
});

test("only an installed widget is marked as the one that gives way", () => {
  show(VACATION);
  expect(screen.getAllByRole("button").map((one) => one.hasAttribute("data-external"))).toEqual([false, true, false]);
});

test("nothing to show: the widget leaves the bar with its separator", () => {
  const { container } = show({ kind: "hidden" });
  expect(names()).toEqual(["Réseau", "Système"]);
  expect(container.querySelectorAll(".berth-bar-rule")).toHaveLength(1);
});

test("a widget in error, uninstalled, or that no longer declares a line is not in the bar", () => {
  const gone: ExternalWidget[][] = [
    [],
    [withBar(VACATION, {}, { error: "widget.json est absent.", bar: null })],
    [withBar(VACATION, {}, { bar: null })],
  ];
  for (const external of gone) {
    render(bar(barSnapshot(external)));
    expect(names()).toEqual(["Réseau", "Système"]);
    cleanup();
  }
});

test.each(["waiting", "stopped"] as const)(
  "a widget without a line (%s) has its name as the tooltip: short of room, its icon alone is left",
  (kind) => {
    show({ kind });
    expect(button().querySelector("[title]")?.getAttribute("title")).toBe("Compte à rebours");
  },
);

test("a flash lasts 300 ms, when the count grows", () => {
  const at = (flashes: number, state = VACATION) => bar(barSnapshot([withBar(state, { flashes })]));
  const flashing = () => button().hasAttribute("data-flash");
  const { rerender } = render(at(3));
  expect(flashing()).toBe(false);
  rerender(at(3, line([text("43 j")])));
  expect(flashing()).toBe(false);
  rerender(at(4));
  expect(flashing()).toBe(true);
  act(() => vi.advanceTimersByTime(200));
  rerender(at(4, line([text("42 j")])));
  expect(flashing()).toBe(true);
  act(() => vi.advanceTimersByTime(100));
  expect(flashing()).toBe(false);
});

test("a widget repaired after an error does not flash for what it said before", () => {
  const at = (widget: ExternalWidget) => bar(barSnapshot([widget], ["countdown"]));
  const { rerender } = render(at(withBar(VACATION, { flashes: 3 })));
  rerender(at(withBar(VACATION, {}, { error: "widget.json est absent.", bar: null })));
  expect(names()).toEqual([]);
  rerender(at(withBar({ kind: "waiting" }, { flashes: 3 })));
  expect(button().hasAttribute("data-flash")).toBe(false);
  rerender(at(withBar(VACATION, { flashes: 4 })));
  expect(button().hasAttribute("data-flash")).toBe(true);
});

test("a line that comes back from nothing flashes once", () => {
  const at = (state: ExternalBar["state"], flashes: number) => bar(barSnapshot([withBar(state, { flashes })], ["countdown"]));
  const { rerender } = render(at({ kind: "hidden" }, 0));
  expect(names()).toEqual([]);
  rerender(at(VACATION, 1));
  expect(button().hasAttribute("data-flash")).toBe(true);
  act(() => vi.advanceTimersByTime(300));
  rerender(at(VACATION, 1));
  expect(button().hasAttribute("data-flash")).toBe(false);
});

test.each(["reduced", "none"])("no flash with animations %s", (motion) => {
  document.documentElement.dataset.motion = motion;
  const { rerender } = render(bar(barSnapshot([withBar(VACATION, { flashes: 0 })])));
  rerender(bar(barSnapshot([withBar(VACATION, { flashes: 1 })])));
  expect(button().hasAttribute("data-flash")).toBe(false);
});

test("the editor shows a hidden widget by its icon and name, and its line otherwise", () => {
  const chip = () => document.querySelector('.berth-chip[data-kind="countdown"]');
  const { rerender } = render(bar(barSnapshot([withBar({ kind: "hidden" })]), true));
  expect(chip()?.textContent).toBe("Compte à rebours");
  expect(chip()?.querySelector("path")).not.toBeNull();
  rerender(bar(barSnapshot([withBar()]), true));
  expect(chip()?.textContent).toBe("44 jVacances");
});

test("a line without a title has its words as the tooltip, for the texts that found no room", () => {
  show(line([text("Compte à rebours"), { badge: "2", tone: "normal" }]));
  expect(button().querySelector("[title]")?.getAttribute("title")).toBe("Compte à rebours 2");
});
