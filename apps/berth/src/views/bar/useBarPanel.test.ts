import { expect, test } from "vitest";
import { sameTarget } from "./useBarPanel";

test("two bar widget menus are the same panel only for the same widget", () => {
  expect(sameTarget({ kind: "barWidget", widget: "music" }, { kind: "barWidget", widget: "music" })).toBe(true);
  expect(sameTarget({ kind: "barWidget", widget: "music" }, { kind: "barWidget", widget: "system" })).toBe(false);
});

test("the bar editor is the same panel as itself, and no panel is never it", () => {
  expect(sameTarget({ kind: "barEdit" }, { kind: "barEdit" })).toBe(true);
  expect(sameTarget(null, { kind: "barEdit" })).toBe(false);
});
