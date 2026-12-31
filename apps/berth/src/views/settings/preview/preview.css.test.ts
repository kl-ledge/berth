import { expect, test } from "vitest";
import css from "./preview.css?inline";

const rules = [...css.matchAll(/([^{}]+)\{([^{}]*)\}/g)].map((m) => ({ selector: (m[1] ?? "").trim(), body: m[2] ?? "" }));

test("the hover and current zone wear the placement frame", () => {
  const rule = rules.find((r) => r.selector.includes(".berth-pv-zone[data-current]"));
  expect(rule?.selector).toContain(".berth-pv-zone:hover");
  expect(rule?.body).toContain("border-color: var(--at-coral)");
  expect(css).toMatch(/\.berth-pv-zone \{[^}]*border: var\(--frame-stroke\) solid transparent/);
  expect(rule?.body).toContain("color-mix(in oklab, var(--at-coral) var(--frame-fill), transparent)");
});

test("movement transitions only run under full", () => {
  const moving = rules.filter((r) => /transition:[^;]*\b(left|top|width|height|bottom|gap)\b/.test(r.body));
  expect(moving.length).toBeGreaterThan(0);
  for (const r of moving) expect(r.selector).toContain('[data-motion="full"]');
  expect(moving[0]?.body).toContain("--dur-resize");
  expect(moving[0]?.body).toContain("--ease-pop");
});

test("it never reads prefers-reduced-motion", () => {
  expect(css).not.toContain("prefers-reduced-motion");
});

test("the parts' ground goes with their transparency, a window keeps most of its own", () => {
  const bodyOf = (selector: string) => rules.find((r) => r.selector.replace(/\s+/g, " ") === selector)?.body ?? "";
  expect(bodyOf(".berth-pv-bar, .berth-pv-tile, .berth-pv-dock")).toContain(
    "background: color-mix(in srgb, var(--at-card) calc(100% - var(--t) * 100%), transparent);",
  );
  // Berth's windows never go under 60 %.
  expect(bodyOf(".berth-pv-win")).toContain("background: color-mix(in srgb, var(--at-pane) calc(100% - var(--t) * 40%), transparent);");
  expect(css).not.toContain("data-glass");
});

test("bare parts lose their ground, the tiles keep a dashed outline", () => {
  const bodyOf = (selector: string) => rules.find((r) => r.selector.endsWith(selector))?.body ?? "";
  const ground = bodyOf(".berth-pv-bar[data-bare],\n.berth-pv-dock[data-bare]");
  expect(ground).toContain("background: none;");
  expect(ground).toContain("border-color: transparent;");
  const tile = bodyOf(".berth-pv-tile[data-bare]");
  expect(tile).toContain("background: none;");
  expect(tile).toContain("border: 1px dashed var(--at-line3);");
});
