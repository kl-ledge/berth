import { expect, test } from "vitest";
import settings from "../views/settings/settings.css?inline";
import pill from "../views/pill/pill.css?inline";
import search from "../views/search/search.css?inline";
import whatsNew from "../views/whatsNew/whatsNew.css?inline";
import css from "./berth.css?inline";

/** `source` without its comments, on single spaces. */
const flat = (source: string) => source.replace(/\/\*[\s\S]*?\*\//g, "").replace(/\s+/g, " ");
/** The bodies of the `@media (feature)` blocks of `source`, together. */
const inMedia = (source: string, feature: string) =>
  [...flat(source).matchAll(/@media \(([^)]*)\) \{((?:[^{}]*\{[^{}]*\})*) ?\}/g)].flatMap(([, of, body]) => (of === feature ? [body] : [])).join("");
const GLASS = ':root[data-surface="translucent"] [data-glass="on"]';

test("the fill goes from opaque to 60 % of the card, never under", () => {
  expect(flat(css)).toContain("--translucent-fill: color-mix(in srgb, var(--at-card) calc(100% - var(--glass-t, 0) * 40%), transparent);");
  expect(css).not.toMatch(/translucent-tint|glass-k/);
});

test.each([
  ["berth.css", css, "--at-card"],
  ["search.css", search, "--at-card"],
  ["settings.css", settings, "--at-pane"],
  ["whatsNew.css", whatsNew, "--at-pane"],
  ["pill.css", pill, "--at-raise"],
])("in %s, what wears the fill goes back to its opaque ground when Windows turns transparency off", (_file, source, ground) => {
  const fill = [
    ...flat(source).matchAll(/([^{}]+)\{ background: var\(--translucent-fill\);|([^{}]+)\{ [^{}]* background: var\(--translucent-fill\);/g),
  ];
  expect(fill).toHaveLength(1);
  const selector = (fill[0]?.[1] ?? fill[0]?.[2] ?? "").trim();
  expect(inMedia(source, "prefers-reduced-transparency: reduce")).toContain(`${selector} { background: var(${ground});`);
});

test("over the glass, and only there, the inks, the fields and the inner cards follow the slider", () => {
  const glass = inMedia(css, "prefers-reduced-transparency: no-preference");
  for (const declaration of [
    "--at-ink2: color-mix(in srgb, var(--at-ink) calc(62% + var(--glass-t, 0) * 28%), transparent);",
    "--at-line: color-mix(in srgb, var(--at-ink) 14%, transparent);",
    "--at-line2: color-mix(in srgb, var(--at-ink) 22%, transparent);",
  ])
    expect(glass.slice(glass.indexOf(`${GLASS} {`))).toContain(declaration);
  expect(glass).toContain(
    `${GLASS} :is(.berth-field, .berth-set-search) { background: color-mix(in srgb, var(--at-field) calc(100% - var(--glass-t, 0) * 50%), transparent);`,
  );
  expect(glass).toContain(
    `${GLASS} .berth-gallery-card { background: color-mix(in srgb, var(--at-pane) calc(100% - var(--glass-t, 0) * 55%), transparent);`,
  );
});

test("a tile previewed over the glass keeps the theme's own inks", () => {
  expect(flat(css)).toContain(
    '[data-glass="on"] .berth-fade { --at-ink2: var(--theme-ink2); --at-line: var(--theme-line); --at-line2: var(--theme-line2); }',
  );
  expect(flat(css)).toContain("--theme-ink2: var(--at-ink2); --theme-line: var(--at-line); --theme-line2: var(--at-line2);");
});
