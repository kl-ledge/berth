import { expect, test } from "vitest";
import gallery from "./gallery.css?inline";
import source from "./Gallery.tsx?raw";
import motion from "../../styles/motion.css?inline";

/** Every rule of the stylesheet as [selector, body], comments left out. */
const rules = (css: string) =>
  [...css.replace(/\/\*[^]*?\*\//g, "").matchAll(/([^{}@]+)\{([^{}]*)\}/g)].map((m) => [(m[1] ?? "").trim(), m[2] ?? ""] as const);

test("the gallery card is a popup card, so lot A's entrance, exit and glass apply", () => {
  expect(source).toContain('className="berth-panel berth-gallery"');
});

test("under full the gallery rises from the dock in 260 ms and leaves in 160 ms", () => {
  const full = (phase: string) =>
    rules(gallery).filter(
      ([sel]) => sel.includes('[data-motion="full"]') && sel.includes(".berth-gallery") && sel.includes(`[data-popup-phase="${phase}"]`),
    );
  const enter = full("in")
    .map(([, body]) => body)
    .join("");
  expect(enter).toContain("var(--dur-rise)");
  expect(enter).toContain("50% 100%");
  expect(
    full("out")
      .map(([, body]) => body)
      .join(""),
  ).toContain("160ms");
});

test("the line of an empty search stays rendered without its text, or it would not be read when it comes", () => {
  for (const [sel, body] of rules(gallery)) if (sel.includes("berth-gallery-none")) expect(body).not.toContain("display");
});

test("reduced never scales the gallery", () => {
  for (const [sel, body] of rules(gallery)) {
    if (sel.includes('[data-motion="reduced"]')) expect(body).not.toContain("scale(");
  }
});

/**
 * The heaviest selector of a list, weighed as attributes, classes and `:root`, an `:is`
 * counted by its first choice (enough for these rules).
 */
const weight = (list: string) =>
  Math.max(
    ...list.split(/,(?![^()]*\))/).map(
      (sel) =>
        (
          sel
            .replace(/:is\(([^,)]*)[^)]*\)/g, "$1")
            .replace(/:not\(([^)]*)\)/g, "$1")
            .match(/\[|\.|:root/g) ?? []
        ).length,
    ),
  );

test("under glass the gallery only fades, 260 ms in and 160 ms out, whatever the import order", () => {
  const glass = (phase: string) =>
    rules(gallery).filter(
      ([sel]) => sel.includes('[data-surface="translucent"]') && sel.includes(".berth-gallery") && sel.includes(`[data-popup-phase="${phase}"]`),
    );
  const [enterSel, enter] = glass("in")[0] ?? ["", ""];
  const [leaveSel, leave] = glass("out")[0] ?? ["", ""];
  expect(enter).toMatch(/animation:\s*berth-fade-in var\(--dur-rise\)/);
  expect(leave).toMatch(/animation:\s*berth-fade-out 160ms/);
  // Lot A's glass switch for every popup card weighs as much as the gallery's full rules: these weigh more.
  const lotA = rules(motion).find(([sel]) => sel.includes('[data-surface="translucent"]') && sel.includes('[data-popup-phase="in"]'))?.[0] ?? "";
  const full = rules(gallery).find(([sel]) => sel.includes('[data-motion="full"]') && !sel.includes("translucent"))?.[0] ?? "";
  for (const sel of [enterSel, leaveSel]) {
    expect(weight(sel)).toBeGreaterThan(weight(lotA));
    expect(weight(sel)).toBeGreaterThan(weight(full));
  }
});
