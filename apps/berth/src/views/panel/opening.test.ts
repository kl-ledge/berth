import { expect, test } from "vitest";
import { isPanelOpening, openingFromParams } from "./opening";

const OPENING = { target: { kind: "appMenu", index: 1 }, monitor: "\\\\.\\DISPLAY1", anchorX: 48, count: 1, focusFirst: false };

test("the first opening comes from the window's address", () => {
  const params = new URLSearchParams({ view: "panel", opening: JSON.stringify(OPENING) });
  expect(openingFromParams(params)).toEqual(OPENING);
});

test("a missing, malformed or unknown opening is none", () => {
  expect(openingFromParams(new URLSearchParams("view=panel"))).toBeNull();
  expect(openingFromParams(new URLSearchParams("view=panel&opening=%7Bnope"))).toBeNull();
  expect(isPanelOpening({ ...OPENING, target: { kind: "dock" } })).toBe(false);
  expect(isPanelOpening({ ...OPENING, target: { kind: "appMenu" } })).toBe(false);
  expect(isPanelOpening({ ...OPENING, focusFirst: "yes" })).toBe(false);
  expect(isPanelOpening({ ...OPENING, target: { kind: "clock" } })).toBe(true);
});

test("a bar widget's menu and the bar editor are openings", () => {
  expect(isPanelOpening({ ...OPENING, target: { kind: "barEdit" } })).toBe(true);
  expect(isPanelOpening({ ...OPENING, target: { kind: "barWidget", widget: "system" } })).toBe(true);
  expect(isPanelOpening({ ...OPENING, target: { kind: "barWidget" } })).toBe(false);
});
