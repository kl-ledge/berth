import { expect, test } from "vitest";
import css from "./settings.css?inline";

/** The declarations of the first rule whose selector is exactly `selector`. */
function body(selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  return new RegExp(`(?:^|\\}|\\*/)\\s*${escaped}\\s*\\{([^}]*)\\}`).exec(css)?.[1] ?? "";
}

/** The body of the `@keyframes name` block. */
function keyframes(name: string): string {
  return new RegExp(`@keyframes ${name}\\s*\\{([^{}]*\\{[^}]*\\})*\\s*\\}`).exec(css)?.[0] ?? "";
}

test("a page enters in 220 ms, sliding under full and fading under reduced, and stays still under none", () => {
  const full = body('[data-motion="full"] .berth-set-pane');
  expect(full).toContain("220ms");
  expect(full).toContain("--ease-out-soft");
  expect(full).toContain("berth-pane-in");
  const slide = keyframes("berth-pane-in");
  expect(slide).toContain("opacity: 0");
  expect(slide).toContain("translateX(10px)");
  const reduced = body('[data-motion="reduced"] .berth-set-pane');
  expect(reduced).toContain("--dur-fade");
  expect(reduced).toContain("berth-pane-fade");
  const fade = keyframes("berth-pane-fade");
  expect(fade).toContain("opacity: 0");
  expect(fade).not.toContain("transform");
  expect(css).not.toContain('[data-motion="none"] .berth-set-pane');
  expect(css).not.toContain("prefers-reduced-motion");
});

test("the rows, chips, search and columns keep the mockup's sizes", () => {
  expect(body(".berth-part")).toContain("height: 52px");
  expect(body(".berth-part-chip")).toContain("width: 30px");
  expect(body(".berth-part-chip")).toContain("height: 30px");
  expect(body('.berth-part[aria-current="page"] .berth-part-chip')).toContain("var(--at-coral)");
  expect(body(".berth-set-search")).toContain("width: 380px");
  expect(body(".berth-set-left")).toContain("overflow-y: auto");
  expect(body(".berth-settings")).toContain("grid-template-columns: 480px minmax(0, 1fr)");
});
