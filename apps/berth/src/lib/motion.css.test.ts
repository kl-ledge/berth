import { expect, test } from "vitest";
import dock from "../views/dock/dock.css?inline";
import control from "../views/bar/control/control.css?inline";
import controls from "../views/settings/controls/controls.css?inline";

test.each([
  ["dock.css", dock],
  ["control.css", control],
  ["controls.css", controls],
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
