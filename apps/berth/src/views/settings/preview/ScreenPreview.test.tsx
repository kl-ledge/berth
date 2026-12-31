// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { ScreenPreview } from "./ScreenPreview";
import { settingsWith, snapshot } from "../testing";

afterEach(cleanup);

function draw(changes = {}, page: Parameters<typeof ScreenPreview>[0]["page"] = "general", onSelect = vi.fn()) {
  return render(<ScreenPreview snapshot={{ ...snapshot, settings: settingsWith(changes) }} page={page} onSelect={onSelect} />).container;
}

test("the drawing follows the settings", () => {
  const c = draw({ barPct: 150, widgetPct: 150 });
  expect((c.querySelector(".berth-pv-bar") as HTMLElement).style.height).toBe("20px");
  const tiles = c.querySelectorAll<HTMLElement>(".berth-pv-tile");
  expect(tiles).toHaveLength(4);
  expect(tiles[0]?.style.width).toBe("51px");
  cleanup();
  expect(draw({ dockHide: "always" }).querySelector(".berth-pv-dock")?.getAttribute("data-hidden")).toBe("true");
  cleanup();
  const f = draw();
  expect(f.querySelectorAll(".berth-pv-chip")).toHaveLength(3);
});

test("a zone opens its part", () => {
  const onSelect = vi.fn();
  const c = draw({}, "general", onSelect);
  for (const part of ["appearance", "windows", "widgets", "topbar", "dock"]) {
    fireEvent.click(c.querySelector(`[data-part="${part}"]`)!);
    expect(onSelect).toHaveBeenLastCalledWith(part);
  }
});

test("the chosen part's zone is framed", () => {
  const c = draw({}, "weather");
  const current = [...c.querySelectorAll("[data-part]")].filter((z) => z.hasAttribute("data-current"));
  expect(current.map((z) => z.getAttribute("data-part"))).toEqual(["widgets"]);
  cleanup();
  expect(draw({}, "general").querySelectorAll("[data-current]")).toHaveLength(0);
});

test("the preview is out of the tab order and hidden from assistive tech", () => {
  const c = draw();
  expect(c.querySelector(".berth-pv")?.getAttribute("aria-hidden")).toBe("true");
  for (const z of c.querySelectorAll<HTMLElement>(".berth-pv-zone")) expect(z.tabIndex).toBe(-1);
  expect(screen.queryAllByRole("button")).toEqual([]);
});

test.each([
  [{ topbar: false, widgets: false, dock: false }, 0, 0, 0],
  [{ topbar: true, widgets: false, dock: false }, 1, 0, 0],
  [{ topbar: false, widgets: true, dock: false }, 0, 4, 0],
  [{ topbar: true, widgets: true, dock: true }, 1, 4, 1],
])("the drawing marks the bare parts: %o", (bare, bars, tiles, docks) => {
  const pct = (on: boolean) => (on ? 100 : 95);
  const c = draw({ worn: { topbar: pct(bare.topbar), widgets: pct(bare.widgets), dock: pct(bare.dock), windows: 100 } });
  expect(c.querySelectorAll(".berth-pv-bar[data-bare]")).toHaveLength(bars);
  expect(c.querySelectorAll(".berth-pv-tile[data-bare]")).toHaveLength(tiles);
  expect(c.querySelectorAll(".berth-pv-dock[data-bare]")).toHaveLength(docks);
});

test("each part is drawn at the transparency it wears", () => {
  const c = draw({ worn: { topbar: 20, widgets: 100, dock: 0, windows: 60 } });
  const worn = (part: string) => [...new Set([...c.querySelectorAll<HTMLElement>(part)].map((e) => e.style.getPropertyValue("--t")))];
  expect([".berth-pv-bar", ".berth-pv-tile", ".berth-pv-dock", ".berth-pv-win"].map(worn)).toEqual([["0.2"], ["1"], ["0"], ["0.6"]]);
});
