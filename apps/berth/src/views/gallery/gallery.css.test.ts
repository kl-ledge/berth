import { expect, test } from "vitest";
import gallery from "./gallery.css?inline";
import source from "./Gallery.tsx?raw";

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

test("reduced never scales the gallery", () => {
  for (const [sel, body] of rules(gallery)) {
    if (sel.includes('[data-motion="reduced"]')) expect(body).not.toContain("scale(");
  }
});
