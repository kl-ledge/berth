// @vitest-environment jsdom
import { renderHook } from "@testing-library/react";
import berthCss from "../styles/berth.css?inline";
import dockCss from "../views/dock/dock.css?inline";
import searchCss from "../views/search/search.css?inline";
import { expect, test } from "vitest";
import { applyBenchTheme, glassRadius, shellShape, useRootGlass, windowMargin } from "./surface";

test("useRootGlass puts the density on the root as --glass-k", () => {
  const root = document.documentElement;
  const { rerender } = renderHook(({ pct }) => useRootGlass(pct), { initialProps: { pct: 40 as number | undefined } });
  expect(root.style.getPropertyValue("--glass-k")).toBe("0.6");
  rerender({ pct: 100 });
  expect(root.style.getPropertyValue("--glass-k")).toBe("0");
  rerender({ pct: 0 });
  expect(root.style.getPropertyValue("--glass-k")).toBe("1");
  rerender({ pct: undefined });
  expect(root.style.getPropertyValue("--glass-k")).toBe("0");
});

/** Every glass tint, with the stylesheet that computes it. */
const TINTS: readonly (readonly [string, string, string])[] = [
  ["berth.css", berthCss, "--translucent-tint"],
  ["berth.css", berthCss, "--liquid-tint"],
  ["berth.css", berthCss, "--bar-liquid-tint"],
  ["berth.css", berthCss, "--popup-translucent-tint"],
  ["berth.css", berthCss, "--popup-liquid-tint"],
  ["dock.css", dockCss, "--dock-tint"],
  ["search.css", searchCss, "--search-translucent-tint"],
  ["search.css", searchCss, "--search-liquid-tint"],
];

test.each(TINTS)("%s computes %s from its base and --glass-k, and no rule sets it bare", (_file, css, name) => {
  const declarations = [...css.matchAll(new RegExp(`(?<![\\w-])${name}:\\s*([^;]+);`, "g"))].map((m) => m[1]);
  expect(declarations).toHaveLength(1);
  expect(declarations[0]).toContain(`var(${name}-base)`);
  expect(declarations[0]).toContain("var(--glass-k, 0)");
  expect(css).toMatch(new RegExp(`${name}-base:`));
});

test("an opaque card keeps its shadow margin; a glass card's window is the card", () => {
  expect(windowMargin("opaque")).toEqual({ left: 6, top: 2 });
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

test("the tiles' reduced-transparency rules come after their fill rules, or they would lose", () => {
  const lastFill = Math.max(
    berthCss.lastIndexOf('[data-surface="translucent"] .berth-tile {\n  background: var(--translucent-fill)'),
    berthCss.lastIndexOf('[data-surface="liquid"] .berth-tile {\n  background: var(--liquid-fill)'),
  );
  const reduced = berthCss.lastIndexOf("prefers-reduced-transparency");
  expect(lastFill).toBeGreaterThan(-1);
  expect(berthCss.indexOf("var(--liquid-solid)", reduced)).toBeGreaterThan(reduced);
  expect(berthCss.slice(reduced)).toContain(".berth-tile");
  expect(reduced).toBeGreaterThan(lastFill);
});

/** The `background` of every rule whose selector names `selector` in `css`. */
function backgroundsOf(css: string, selector: string): string[] {
  return [...css.matchAll(/([^{}]+)\{([^{}]*)\}/g)]
    .filter(([, selectors = ""]) => selectors.split(",").some((part) => part.trim() === selector))
    .flatMap(([, , body = ""]) => [...body.matchAll(/background:\s*([^;]+);/g)].map((m) => m[1] ?? ""));
}

test("the popups seen through wear the search's measured tints, not the tiles'", () => {
  expect(berthCss).toMatch(/:root \{\s*--popup-translucent-tint-base: 92%;\s*--popup-liquid-tint-base: 92%;/);
  expect(berthCss).toMatch(/:root\[data-theme="dark"\] \{\s*--popup-liquid-tint-base: 94%;/);
  for (const card of ['[data-glass="on"] .berth-menu', '.berth-panel[data-glass="on"]', '[data-glass="on"] .berth-panel']) {
    const translucent = backgroundsOf(berthCss, `:root[data-surface="translucent"] ${card}`);
    const liquid = backgroundsOf(berthCss, `:root[data-surface="liquid"] ${card}`);
    // The fill, then the full base the reduced-transparency rule puts back.
    expect(translucent).toEqual(["var(--popup-translucent-fill)", "var(--at-card)"]);
    expect(liquid).toEqual(["var(--popup-liquid-fill)", "var(--liquid-solid)"]);
  }
});

test("in light, only the panels take the softer shadow: the context menus keep today's", () => {
  expect(berthCss).toMatch(/:root:not\(\[data-theme="dark"\]\) \.berth-panel \{\s*--panel-drop: 0 20px 40px -12px rgba\(37, 30, 20, 0\.25\);/);
  expect(berthCss).not.toMatch(/:root:not\(\[data-theme="dark"\]\) \.berth-menu/);
  expect(berthCss).toMatch(/\.berth-menu,\s*\.berth-panel \{\s*--panel-drop: 0 20px 40px -12px rgba\(0, 0, 0, 0\.7\);/);
});
