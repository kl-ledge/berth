import { expect, test } from "vitest";
import css from "./bare.css?inline";

const RULES = [...css.replace(/\/\*[\s\S]*?\*\//g, "").matchAll(/([^{}]+)\{([^{}]*)\}/g)].map(([, selector = "", body = ""]) => ({
  selector: selector.trim().replace(/\s+/g, " "),
  body: body.replace(/\s+/g, " "),
}));

/** The declarations of every rule whose selector is `selector`, joined. */
function bodyOf(selector: string): string {
  const found = RULES.filter((rule) => rule.selector === selector);
  expect(found, selector).not.toHaveLength(0);
  return found.map((rule) => rule.body).join(" ");
}

const PARTS = ":is(:root, .berth-fade)[data-bare] :is(.berth-bar, .berth-tile, .berth-dock-shell)";
const DARK = ':is(:root, .berth-fade)[data-bare][data-theme="dark"]';
const DARK_PARTS = `${DARK} :is(.berth-bar, .berth-tile, .berth-dock-shell)`;
const LIGHT_PARTS = ':is(:root, .berth-fade)[data-bare][data-theme="light"] :is(.berth-bar, .berth-tile, .berth-dock-shell)';

test("nothing applies outside a bare window", () => {
  expect(RULES.length).toBeGreaterThan(5);
  for (const { selector } of RULES) expect(selector).toMatch(/^:is\(:root, \.berth-fade\)\[data-bare\]/);
  // One prefix per rule: a second selector in a list could leave the bare root.
  for (const { selector } of RULES) expect(selector.replace(/\([^()]*(?:\([^()]*\)[^()]*)*\)/g, "")).not.toContain(",");
});

test("the bar, the tiles and the dock's shell lose their fill, border colour and shadow", () => {
  const body = bodyOf(PARTS);
  expect(body).toMatch(/background: none;/);
  expect(body).toMatch(/border-color: transparent;/);
  expect(body).toMatch(/box-shadow: none;/);
});

test("the light theme gets no dark shadow under its text, icons, gauges nor dots", () => {
  expect(bodyOf(LIGHT_PARTS)).toBe(" text-shadow: 0 0 2px color-mix(in srgb, var(--at-card) 30%, transparent); ");
  for (const { selector, body } of RULES) {
    if (selector === LIGHT_PARTS) continue;
    const shades =
      /text-shadow: (?!none|inherit)/.test(body) ||
      (/drop-shadow/.test(body) && / svg$/.test(selector)) ||
      (/box-shadow: [^;]*rgba\(0, 0, 0/.test(body) && /(track|dot)$/.test(selector));
    if (shades) expect(selector).toMatch(/^:is\(:root, \.berth-fade\)\[data-bare\]\[data-theme="dark"\] /);
  }
});

test("in dark, the text and the icons wear the thin dark shadow of the mockup, buttons included", () => {
  expect(bodyOf(DARK_PARTS)).toContain("text-shadow: 0 0 1px rgba(0, 0, 0, 0.5), 0 1px 2px rgba(0, 0, 0, 0.35);");
  // Not the dock's buttons: they hold no text but the initial (shaded by its filter) and the name pill.
  expect(bodyOf(":is(:root, .berth-fade)[data-bare] :is(.berth-bar, .berth-tile) button")).toContain("text-shadow: inherit;");
  const icon = bodyOf(`${DARK} :is(.berth-bar, .berth-tile) svg`);
  expect(icon).toContain("filter: drop-shadow(0 0.5px 1px rgba(0, 0, 0, 0.45));");
  // One shadow, not two, on the text drawn inside a picture.
  expect(icon).toContain("text-shadow: none;");
});

test("accent-filled controls have no shadow, and the dock's name pill keeps its own look", () => {
  expect(bodyOf(`${PARTS} .berth-filled`)).toContain("text-shadow: none;");
  expect(bodyOf(`${DARK} :is(.berth-bar, .berth-tile) .berth-filled svg`)).toContain("filter: none;");
  // The pill sits in a button, which Chromium's sheet leaves unshaded: nothing to undo.
  for (const { selector } of RULES) expect(selector).not.toContain(".tip");
});

test("the inks and lines follow the text's ink", () => {
  const tokens = RULES[0]?.body ?? "";
  for (const [name, pct] of [
    ["--at-ink2", 88],
    ["--at-line", 26],
    ["--at-line2", 42],
    ["--at-line3", 60],
    ["--at-raise", 22],
    ["--at-well", 14],
  ] as const) {
    expect(tokens).toContain(`${name}: color-mix(in srgb, var(--at-ink) ${pct}%, transparent);`);
  }
});

test("a card inside a widget keeps a hairline alone, a track gets an edge", () => {
  // The widgets write their fill inline: only `!important` takes it off.
  expect(bodyOf(":is(:root, .berth-fade)[data-bare] .berth-inset")).toMatch(
    /background: none !important; box-shadow: inset 0 0 0 1px var\(--at-line2\);/,
  );
  expect(bodyOf(`${DARK} .berth-track`)).toContain("box-shadow: 0 0 1px rgba(0, 0, 0, 0.45);");
});

test("the hairline appears at once when the window has no motion, a preview's included", () => {
  // `data-motion` is on the root only: a preview looks above itself.
  const still = '[data-motion="none"]';
  expect(bodyOf(`:is(:root, .berth-fade)[data-bare]:not(${still}, ${still} *) .berth-tile`)).toContain("transition: border-color 0.15s;");
});

test("a tile shows a hairline under the pointer", () => {
  expect(bodyOf(":is(:root, .berth-fade)[data-bare] .berth-tile:hover")).toContain("border-color: var(--at-line2);");
});

test("a picture behind a whole tile is left out, and its texts take the tile's inks", () => {
  expect(bodyOf(":is(:root, .berth-fade)[data-bare] .berth-backdrop")).toContain("display: none;");
  const tokens = RULES[0]?.body ?? "";
  for (const [name, from] of [
    ["--splash-ink", "--at-ink"],
    ["--splash-ink2", "--at-ink2"],
    ["--splash-line", "--at-line2"],
    ["--splash-raise", "--at-raise"],
  ]) {
    expect(tokens).toContain(`${name}: var(${from});`);
  }
});

test("a chip of the bar's editor keeps a hairline, and its card only while it is dragged", () => {
  expect(bodyOf(":is(:root, .berth-fade)[data-bare] .berth-chip:not([data-dragging])")).toContain("background: none;");
  // The × sits astride the chip's hairline: it needs a full base.
  expect(bodyOf(":is(:root, .berth-fade)[data-bare] .berth-chip-x")).toContain("background: var(--at-card);");
});

test("the dock's icons, initials and dots stand off the wallpaper", () => {
  expect(bodyOf(":is(:root, .berth-fade)[data-bare] .berth-dock-shell :is(img, .dk-initial)")).toContain(
    "filter: drop-shadow(0 3px 5px rgba(0, 0, 0, 0.45));",
  );
  expect(bodyOf(`${DARK} .dk .dot`)).toContain("box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.8);");
});
