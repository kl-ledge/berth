import { expect, test } from "vitest";
import { rowsOf, toggled } from "./barWidgets";

const OFFERED = ["music", "system", "network", "aircraft"];

test("rows show the chosen widgets first, in bar order, then the others", () => {
  expect(rowsOf(["network", "music"], OFFERED)).toEqual(["network", "music", "system", "aircraft"]);
  expect(rowsOf([], OFFERED)).toEqual(OFFERED);
});

test("a chosen kind the page does not offer has no row", () => {
  expect(rowsOf(["clock", "music"], OFFERED)).toEqual(["music", "system", "network", "aircraft"]);
});

test("switching a widget on puts it at the end of the bar, off takes it out", () => {
  expect(toggled(["music"], "network", true)).toEqual(["music", "network"]);
  expect(toggled(["music", "network"], "music", false)).toEqual(["network"]);
  expect(toggled(["music"], "music", true)).toEqual(["music"]);
});
