// @vitest-environment jsdom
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

test("over the glass, and only there, the inks and the fields follow the slider", () => {
  const glass = inMedia(css, "prefers-reduced-transparency: no-preference");
  for (const declaration of [
    "--at-ink2: color-mix(in srgb, var(--at-ink) calc(62% + var(--glass-t, 0) * 28%), transparent);",
    "--at-line: color-mix(in srgb, var(--at-ink) 14%, transparent);",
    "--at-line2: color-mix(in srgb, var(--at-ink) 22%, transparent);",
  ])
    expect(glass).toContain(declaration);
  expect(glass).toContain(
    `${GLASS} :is(.berth-field, .berth-set-search, .berth-gallery-search) { background: color-mix(in srgb, var(--at-field) calc(100% - var(--glass-t, 0) * 50%), transparent);`,
  );
});

test("the gallery's columns take the glass inks, never its stage, whose tile is the desktop's", () => {
  document.documentElement.dataset.surface = "translucent";
  document.body.innerHTML = `
    <div data-glass="on" id="gallery"><section class="berth-panel berth-gallery"><div class="berth-gallery-side"></div>
      <div><div class="berth-gallery-stage"><div class="berth-tile"></div></div><div class="berth-gallery-info"></div></div></section></div>
    <div data-glass="on" id="menu"><div class="berth-menu"></div></div>`;
  const [, selector = ""] = /([^{}]+)\{ --at-ink2/.exec(inMedia(css, "prefers-reduced-transparency: no-preference")) ?? [];
  const taking = [...document.querySelectorAll(selector.trim())].map((element) => element.id || element.className);
  expect(taking).toEqual(["berth-gallery-side", "berth-gallery-info", "menu"]);
});
