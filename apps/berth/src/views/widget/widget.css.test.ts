import { expect, test } from "vitest";
import css from "./widget.css?inline";

/** The declarations of the first block whose prelude contains `prelude` (a keyframes block up to its first step's end). */
function block(prelude: string): string {
  const start = css.indexOf(prelude);
  expect(start, prelude).toBeGreaterThanOrEqual(0);
  const open = css.indexOf("{", start);
  return css.slice(open + 1, css.indexOf("}", open));
}

test("under full motion a leaving tile shrinks to 96 % and fades in 140 ms", () => {
  expect(block(':root[data-motion="full"] [data-leaving] .berth-tile-place')).toContain("140ms");
  expect(block("@keyframes tile-leave")).toMatch(/scale\(0?\.96\)/);
});

test("under reduced motion a leaving tile only fades", () => {
  const rule = block(':root[data-motion="reduced"] [data-leaving] .berth-tile-place');
  expect(rule).toContain("var(--dur-fade)");
  expect(rule).not.toContain("scale(");
});

test("the landing halo is an inset accent ring for --dur-halo", () => {
  expect(block('[data-born="halo"] .berth-tile::after')).toContain("var(--dur-halo)");
  const keyframes = block("@keyframes tile-halo");
  expect(keyframes).toContain("inset");
  expect(keyframes).toContain("var(--at-coral)");
});

test("nothing of a tile's birth or exit plays without motion", () => {
  expect(block(':root[data-motion="none"]')).toMatch(/animation:\s*none/);
});

test("a leaving tile no longer takes the pointer", () => {
  expect(block("[data-leaving] {")).toMatch(/pointer-events:\s*none/);
});
