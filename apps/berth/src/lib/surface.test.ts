// @vitest-environment jsdom
import { expect, test } from "vitest";
import { applyBenchTheme, glassRadius, shellShape, windowMargin } from "./surface";

test("an opaque card keeps its shadow margin; a glass card's window is the card", () => {
  expect(windowMargin("opaque")).toEqual({ left: 10, top: 6 });
  expect(windowMargin("translucent")).toEqual({ left: 0, top: 0 });
  expect(windowMargin("liquid")).toEqual({ left: 0, top: 0 });
});

test("without a bench theme nothing changes and the system theme is followed", () => {
  const root = document.createElement("html");
  expect(applyBenchTheme("?view=widget&id=1", root)).toBe(false);
  expect(root.dataset.theme).toBeUndefined();
});

test("a bench theme lands on the root", () => {
  const root = document.createElement("html");
  expect(applyBenchTheme("?view=widget&id=2&theme=light", root)).toBe(true);
  expect(root.dataset.theme).toBe("light");
});

test("an unknown bench theme is ignored", () => {
  const root = document.createElement("html");
  expect(applyBenchTheme("?theme=blue", root)).toBe(false);
  expect(root.dataset.theme).toBeUndefined();
});

test("the glass radius undoes the widget zoom, so it stays DWM's 8 px at every scale", () => {
  expect(glassRadius(100)).toBe("8px");
  expect(glassRadius(150)).toBe(`${800 / 150}px`);
  expect(glassRadius(75)).toBe(`${800 / 75}px`);
});

test("the dock's shell is the pill unless a glass surface is known", () => {
  expect(shellShape(undefined)).toBe("pill");
  expect(shellShape("opaque")).toBe("pill");
  expect(shellShape("translucent")).toBe("glass");
  expect(shellShape("liquid")).toBe("glass");
});
