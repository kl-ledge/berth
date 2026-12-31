// @vitest-environment jsdom
import { render, renderHook } from "@testing-library/react";
import { useLayoutEffect } from "react";
import berthCss from "../styles/berth.css?inline";
import dockCss from "../views/dock/dock.css?inline";
import searchCss from "../views/search/search.css?inline";
import barCss from "../views/bar/bar.css?inline";
import menuCss from "../views/menu/menu.css?inline";
import previewCss from "../views/preview/preview.css?inline";
import controlCss from "../views/bar/control/control.css?inline";
import clockCss from "../views/bar/clock/clock.css?inline";
import trayCss from "../views/bar/tray/tray.css?inline";
import settingsCss from "../views/settings/settings.css?inline";
import settingsPageCss from "../views/settings/page.css?inline";
import { expect, test } from "vitest";
import fixture from "../../../../crates/berth-core/tests/fixtures/snapshot.json";
import {
  applyBenchTheme,
  fadeAttributes,
  glassRadius,
  partSurface,
  shellShape,
  useRootBare,
  useRootFade,
  useRootGlass,
  useRootSurface,
  windowMargin,
} from "./surface";
import type { SettingsView, SurfacePart } from "./snapshot";

test("useRootSurface marks the root before the paint, so the first frame is never solid", () => {
  delete document.documentElement.dataset.surface;
  let seen: string | undefined;
  function Root() {
    useRootSurface("translucent");
    return null;
  }
  function Probe() {
    // A later sibling's layout effect runs after the root's, and before any passive effect.
    useLayoutEffect(() => {
      seen = document.documentElement.dataset.surface;
    }, []);
    return null;
  }
  render(
    <>
      <Root />
      <Probe />
    </>,
  );
  expect(seen).toBe("translucent");
});

/** The fixture's settings at Transparence 100, with `bare` alone drawn without a background. */
const settingsWith = (bare?: SurfacePart): SettingsView => ({
  ...(fixture.settings as SettingsView),
  surface: "translucent",
  glassPct: 100,
  bare: { topbar: bare === "topbar", widgets: bare === "widgets", dock: bare === "dock" },
});

test("a bare part is opaque whatever the slider; the others keep the snapshot's surface", () => {
  const parts = ["topbar", "widgets", "dock"] as const;
  for (const bare of parts) {
    for (const part of parts) expect(partSurface(settingsWith(bare), part)).toBe(part === bare ? "opaque" : "translucent");
  }
  expect(partSurface({ ...settingsWith(), surface: "opaque" }, "dock")).toBe("opaque");
  expect(partSurface(undefined, "widgets")).toBeUndefined();
});

test("useRootBare marks the root before the paint, and unmarks it", () => {
  const root = document.documentElement;
  const { rerender } = renderHook(({ bare }) => useRootBare(bare), { initialProps: { bare: undefined as boolean | undefined } });
  expect(root.hasAttribute("data-bare")).toBe(false);
  rerender({ bare: true });
  expect(root.hasAttribute("data-bare")).toBe(true);
  rerender({ bare: false });
  expect(root.hasAttribute("data-bare")).toBe(false);
});

test("fadeAttributes gives a preview's element what a faded window's root wears", () => {
  const { container } = render(<div className="berth-fade" {...fadeAttributes(60)} />);
  const element = container.querySelector<HTMLElement>(".berth-fade");
  expect([element?.style.getPropertyValue("--t"), element?.dataset["fade"], element?.hasAttribute("data-bare")]).toEqual(["0.6", "far", false]);
  expect(fadeAttributes(100)).toEqual({ style: { "--t": "1" }, "data-fade": undefined, "data-bare": "" });
  expect(fadeAttributes(0)).toEqual({ style: { "--t": "0" }, "data-fade": undefined, "data-bare": undefined });
});

test("useRootFade marks how far the part has faded, and « Sans fond » apart", () => {
  const root = document.documentElement;
  const seen = () => [root.style.getPropertyValue("--t"), root.dataset["fade"], root.hasAttribute("data-bare")];
  const { rerender } = renderHook(({ pct }) => useRootFade(pct), { initialProps: { pct: undefined as number | undefined } });
  expect(seen()).toEqual(["", undefined, false]);
  for (const [pct, t, fade, bare] of [
    [0, "0", undefined, false],
    [5, "0.05", "near", false],
    [50, "0.5", "near", false],
    [55, "0.55", "far", false],
    [95, "0.95", "far", false],
    [100, "1", undefined, true],
    [0, "0", undefined, false],
  ] as const) {
    rerender({ pct });
    expect(seen(), `${pct} %`).toEqual([t, fade, bare]);
  }
});

test("useRootFade marks the root before the paint", () => {
  let seen: string | undefined;
  function Window() {
    useRootFade(60);
    // Runs after the hook's own layout effect, and before any passive one.
    useLayoutEffect(() => {
      seen = document.documentElement.dataset["fade"];
    }, []);
    return null;
  }
  render(<Window />);
  expect(seen).toBe("far");
});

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
  ["dock.css", dockCss, "--dock-tint"],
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
});

test("the tiles' reduced-transparency rule comes after their fill rule, or it would lose", () => {
  const lastFill = berthCss.lastIndexOf("background: var(--translucent-fill)");
  const reduced = berthCss.lastIndexOf("prefers-reduced-transparency");
  expect(lastFill).toBeGreaterThan(-1);
  expect(backgroundsOf(berthCss, ':root[data-surface="translucent"] .berth-tile')).toEqual(["var(--translucent-fill)", "var(--at-card)"]);
  expect(berthCss.slice(reduced)).toContain(".berth-tile");
  expect(reduced).toBeGreaterThan(lastFill);
});

test("no stylesheet keeps a liquid-glass rule or token", () => {
  for (const css of [berthCss, dockCss, searchCss, barCss]) {
    expect(css).not.toMatch(/liquid/i);
  }
});

/** The `background` of every rule whose selector names `selector` in `css`. */
function backgroundsOf(css: string, selector: string): string[] {
  return [...css.replace(/\/\*[\s\S]*?\*\//g, "").matchAll(/([^{}]+)\{([^{}]*)\}/g)]
    .filter(([, selectors = ""]) => selectors.split(",").some((part) => part.trim() === selector))
    .flatMap(([, , body = ""]) => [...body.matchAll(/background:\s*([^;]+);/g)].map((m) => m[1] ?? ""));
}

test("the popups seen through wear the tiles' fill, at the same slider value", () => {
  for (const card of ['[data-glass="on"] .berth-menu', '.berth-panel[data-glass="on"]', '[data-glass="on"] .berth-panel']) {
    const translucent = backgroundsOf(berthCss, `:root[data-surface="translucent"] ${card}`);
    // The fill, then the full base the reduced-transparency rule puts back.
    expect(translucent).toEqual(["var(--translucent-fill)", "var(--at-card)"]);
  }
});

test("no stylesheet keeps a popup or search tint of its own", () => {
  for (const css of [berthCss, searchCss, barCss, menuCss, previewCss, controlCss, clockCss, trayCss, settingsCss]) {
    expect(css).not.toMatch(/--popup-[\w-]*tint|--popup-[\w-]*fill|--search-[\w-]*tint/);
  }
});

test("the search card seen through wears the tiles' fill", () => {
  expect(backgroundsOf(searchCss, ':root[data-surface="translucent"] .berth-search[data-glass="on"]')).toEqual([
    "var(--translucent-fill)",
    "var(--at-card)",
  ]);
});

test("the settings card seen through wears the tiles' fill, its title bar, left column, search and groups washes over it", () => {
  const glass = ':root[data-surface="translucent"] .berth-settings[data-glass="on"]';
  // The fill, then the pane's opaque base the reduced-transparency rule puts back.
  expect(backgroundsOf(settingsCss, glass)).toEqual(["var(--translucent-fill)", "var(--at-pane)"]);
  for (const part of [".berth-set-title", ".berth-set-left"]) {
    expect(backgroundsOf(settingsCss, `${glass} ${part}`)).toEqual(["color-mix(in oklab, var(--at-ink) 4%, transparent)"]);
  }
  expect(backgroundsOf(settingsCss, `${glass} .berth-set-search`)).toEqual(["color-mix(in oklab, var(--at-ink) 6%, transparent)"]);
  // The groups are opaque cards, and an ink wash under the glass, never a solid card there.
  expect(backgroundsOf(settingsPageCss, ".berth-group")).toEqual(["var(--at-card)"]);
  expect(backgroundsOf(settingsPageCss, `${glass} .berth-group`)).toEqual(["var(--set-group)"]);
  for (const group of settingsCss.matchAll(/--set-group:\s*([^;]+);/g)) expect(group[1]).toMatch(/^#[0-9a-f]{6}[0-9a-f]{2}$/i);
  // Under glass the window is the card alone, at DWM's corner.
  expect(settingsCss).toMatch(/\.berth-settings\[data-glass="on"\] \{[^}]*border-radius: var\(--glass-radius, 8px\);/);
});

test("the reduced-transparency rules of the search and the settings come after their fills", () => {
  for (const [css, card] of [
    [searchCss, ".berth-search"],
    [settingsCss, ".berth-settings"],
  ] as const) {
    const reduced = css.lastIndexOf("prefers-reduced-transparency");
    expect(reduced).toBeGreaterThan(css.indexOf("background: var(--translucent-fill)"));
    expect(css.slice(reduced)).toContain(card);
  }
});

test("the control centre and clock modules stay ink washes over the glass card", () => {
  expect(controlCss).toMatch(/--cc-module: color-mix\(in srgb, var\(--at-ink\) 6%, transparent\);/);
  expect(clockCss).toMatch(/--clock-module: color-mix\(in srgb, var\(--at-ink\) 6%, transparent\);/);
});

test("the context menu's size row is a wash over the glass card, not a solid chip", () => {
  const seg = backgroundsOf(menuCss, '[data-glass="on"] .berth-menu .berth-seg');
  expect(seg).toHaveLength(1);
  expect(seg[0]).toMatch(/^color-mix\(in \w+, var\(--at-ink\) \d+%, transparent\)$/);
});

test("in light, only the panels take the softer shadow: the context menus keep today's", () => {
  expect(berthCss).toMatch(/:root:not\(\[data-theme="dark"\]\) \.berth-panel \{\s*--panel-drop: 0 20px 40px -12px rgba\(37, 30, 20, 0\.25\);/);
  expect(berthCss).not.toMatch(/:root:not\(\[data-theme="dark"\]\) \.berth-menu/);
  expect(berthCss).toMatch(/\.berth-menu,\s*\.berth-panel \{\s*--panel-drop: 0 20px 40px -12px rgba\(0, 0, 0, 0\.7\);/);
});
