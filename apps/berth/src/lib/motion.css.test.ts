import { expect, test } from "vitest";
import dock from "../views/dock/dock.css?inline";
import control from "../views/bar/control/control.css?inline";
import controls from "../views/settings/controls/controls.css?inline";
import motion from "../styles/motion.css?inline";
import slider from "../views/bar/control/slider.css?inline";

test.each([
  ["dock.css", dock],
  ["control.css", control],
  ["controls.css", controls],
  ["motion.css", motion],
  ["slider.css", slider],
])("%s keys its motion off data-motion, not prefers-reduced-motion", (_name, css) => {
  expect(css).not.toContain("prefers-reduced-motion");
  expect(css).toContain('[data-motion="full"]');
});

test("the switch knob and the dock's movement transitions only run under full", () => {
  expect(controls).toMatch(/\[data-motion="full"\] \.berth-switch span\s*\{[^}]*transition: transform/);
  for (const m of dock.matchAll(/([^{}]+)\{[^}]*transition:[^;]*(?:transform|width|height)[^;]*;/g)) {
    expect(m[1]).toContain('[data-motion="full"]');
  }
});

/** Every rule of a stylesheet as [selector, body] (keyframe bodies are skipped by their nesting). */
const rules = (css: string) =>
  [...css.replace(/\/\*[^]*?\*\//g, "").matchAll(/([^{}@]+)\{([^{}]*)\}/g)].map((m) => [(m[1] ?? "").trim(), m[2] ?? ""] as const);
const keyframes = (name: string) =>
  motion
    .match(new RegExp(`@keyframes ${name}\\s*\\{\\s*(?:from|to)\\s*\\{([^}]*)\\}`))?.[1]
    ?.replace(/\s+/g, " ")
    .trim();

test("the entrance and exit keyframes are the spec's", () => {
  expect(keyframes("berth-pop-in")).toBe("opacity: 0; transform: translateY(-8px) scale(0.95);");
  expect(keyframes("berth-pop-out")).toBe("opacity: 0; transform: translateY(-4px) scale(0.97);");
  expect(keyframes("berth-rise-in")).toBe("opacity: 0; transform: translateY(12px) scale(0.96);");
  expect(keyframes("berth-sink-out")).toBe("opacity: 0; transform: translateY(4px) scale(0.97);");
  expect(keyframes("berth-fade-in")).toBe("opacity: 0;");
  expect(keyframes("berth-fade-out")).toBe("opacity: 0;");
  expect(keyframes("berth-day-in")).toBe("opacity: 0; transform: translateY(4px);");
  expect(keyframes("berth-card-rise")).toBe("opacity: 0; transform: translateY(12px) scale(0.96);");
});

test("phase in under full pops in 200 ms on ease-pop", () => {
  expect(motion).toMatch(/\[data-motion="full"\][^{]*\[data-popup-phase="in"\][^{]*\{[^}]*berth-pop-in var\(--dur-pop\) var\(--ease-pop\)/);
  expect(motion).toMatch(/\[data-motion="full"\][^{]*\[data-popup-phase="in"\][^{]*\{[^}]*berth-rise-in var\(--dur-pop\) var\(--ease-pop\)/);
});

test("exits run 120 ms ease-in", () => {
  expect(motion).toMatch(/\[data-motion="full"\][^{]*\[data-popup-phase="out"\][^{]*\{[^}]*berth-pop-out var\(--dur-out\) ease-in/);
  expect(motion).toMatch(/\[data-motion="full"\][^{]*\[data-popup-phase="out"\][^{]*\{[^}]*berth-sink-out var\(--dur-out\) ease-in/);
});

test("the dock preview card fades in and neither rises nor pops", () => {
  expect(motion).toMatch(/\[data-popup-phase="in"\] > \.berth-preview\s*\{[^}]*berth-fade-in var\(--dur-fade\) ease-out/);
  for (const [sel, body] of rules(motion)) {
    if (/berth-(pop|rise)-in/.test(body)) expect(sel).toContain(":not(.berth-preview)");
  }
  expect(motion).toMatch(
    /\.berth-preview-card\s*\{[^}]*berth-card-rise var\(--dur-rise\) var\(--ease-pop\)[^}]*calc\(var\(--i, 0\) \* var\(--cascade-card\)\)/,
  );
  expect(motion).toMatch(/\.berth-clock-day\s*\{[^}]*berth-day-in var\(--dur-day\) ease-out[^}]*calc\(var\(--row, 0\) \* var\(--cascade-day\)\)/);
});

test("the cards of a refreshed preview content do not rise again", () => {
  const rise = rules(motion).find(([, body]) => body.includes("berth-card-rise"));
  expect(rise?.[0]).toContain(".berth-preview:not([data-refreshed]) .berth-preview-card");
});

test("reduced only fades in 150 ms", () => {
  const reduced = rules(motion).filter(([sel, body]) => sel.includes('[data-motion="reduced"]') && /animation:/.test(body));
  expect(reduced.length).toBeGreaterThan(0);
  for (const [, body] of reduced) {
    expect(body).toMatch(/animation: (?:none|berth-fade-(?:in|out) var\(--dur-fade\) ease-(?:out|in) both);/);
  }
  expect(reduced.some(([, b]) => b.includes("berth-fade-in"))).toBe(true);
  expect(reduced.some(([, b]) => b.includes("berth-fade-out"))).toBe(true);
});

test("the cascades run only under full", () => {
  for (const [sel, body] of rules(motion)) {
    if (/--cascade-(card|day)/.test(body)) expect(sel).toContain('[data-motion="full"]');
  }
});

test("a card in phase before is invisible and not animated, and a leaving card takes no pointer", () => {
  expect(motion).toMatch(/\[data-popup-phase="before"\] > [^{]*\{[^}]*opacity: 0;[^}]*transform: none;[^}]*animation: none/);
  expect(motion).toMatch(/\[data-popup-phase="out"\] > [^{]*\{[^}]*pointer-events: none/);
});

test("none hides a leaving card at once and animates nothing", () => {
  const none = rules(motion).filter(([sel]) => sel.includes('[data-motion="none"]'));
  expect(none.some(([, b]) => /visibility: hidden/.test(b))).toBe(true);
  for (const [, body] of none) expect(body).not.toMatch(/(?:animation|transition):\s*(?!none)/);
});

test("the glass switch fades a translucent menu or panel and leaves the preview cards alone", () => {
  expect(motion).toMatch(
    /:root\[data-surface="translucent"\]\[data-motion="full"\][^{]*\[data-popup-phase="in"\][^{]*\{[^}]*berth-fade-in var\(--dur-pop\) ease-out both/,
  );
  expect(motion).toMatch(
    /:root\[data-surface="translucent"\]\[data-motion="full"\][^{]*\[data-popup-phase="out"\][^{]*\{[^}]*berth-fade-out var\(--dur-out\) ease-in both/,
  );
  for (const [sel] of rules(motion)) {
    if (sel.includes("translucent")) expect(sel).not.toContain("berth-preview-card");
  }
});

test("under glass the dock preview fades out and in, it never moves (GLASS_MOVES=no)", () => {
  const glass = rules(motion).filter(([sel]) => sel.includes(':root[data-surface="translucent"][data-motion="full"]'));
  const exit = glass.find(([sel]) => /\[data-popup-phase="out"\] > \.berth-preview(?![-\w])/.test(sel));
  expect(exit?.[1]).toContain("animation: berth-fade-out var(--dur-out) ease-in both;");
  expect(exit?.[0]).not.toContain("berth-preview-card");
  // The entrance needs no glass rule: the preview fades in at every surface.
  const entrance = rules(motion).find(([sel]) => /\[data-popup-phase="in"\] > \.berth-preview$/.test(sel));
  expect(entrance?.[1]).toContain("berth-fade-in");
  for (const [sel, body] of glass) {
    if (sel.includes(".berth-preview")) expect(body).not.toMatch(/berth-(?:pop|rise|sink)-/);
  }
});

test("the accent frame is 2 px of accent over 12 %", () => {
  const body = rules(motion).find(([sel]) => sel === ".berth-accent-frame")?.[1] ?? "";
  expect(body).toContain("border: var(--frame-stroke) solid var(--at-coral)");
  expect(body).toContain("color-mix(in oklab, var(--at-coral) var(--frame-fill), transparent)");
  expect(body).toContain("border-radius: var(--frame-radius)");
});

test("the volume gauge eases only under full and never while held", () => {
  expect(slider).toMatch(/@property --v\s*\{[^}]*syntax: "<number>"/);
  expect(slider).toMatch(/\[data-motion="full"\] \.berth-cc-slider:not\(\[data-held="true"\]\)\s*\{[^}]*transition: --v var\(--dur-pop\) ease-out/);
});

test("every popup phase rule also reaches the tray list's panel through its wrapper", () => {
  const phased = rules(motion).filter(([sel]) => /\[data-popup-phase[^\]]*\] > :is\(/.test(sel));
  expect(phased.length).toBeGreaterThan(0);
  for (const [sel] of phased) {
    const prefixes = sel.split(/,(?![^(]*\))/).map((part) => part.trim().split(" > :is(")[0] ?? "");
    for (const prefix of prefixes.filter((p) => !p.endsWith("> .berth-tray-list > .berth-panel"))) {
      expect(sel).toContain(`${prefix} > .berth-tray-list > .berth-panel`);
    }
  }
});

test("a card grows from its anchor", () => {
  const origin = rules(motion).find(([, body]) => body.includes("transform-origin"));
  expect(origin?.[1]).toContain("transform-origin: var(--popup-ox, 50%) var(--popup-oy, 0);");
  expect(origin?.[0]).toContain("[data-popup-phase] > :is(.berth-menu, .berth-panel, .berth-preview)");
  expect(origin?.[0]).toContain("[data-popup-phase] > .berth-tray-list > .berth-panel");
});
