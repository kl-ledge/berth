import { expect, test } from "vitest";
import css from "./fade.css?inline";

const RULES = [...css.replace(/\/\*[\s\S]*?\*\//g, "").matchAll(/([^{}]+)\{([^{}]*)\}/g)].map(([, selector = "", body = ""]) => ({
  selector: selector.trim().replace(/\s+/g, " "),
  body: body.replace(/\s+/g, " ").trim(),
}));

/** The declarations of the one rule whose selector is `selector`. */
function bodyOf(selector: string): string {
  const found = RULES.filter((rule) => rule.selector === selector);
  expect(found, selector).toHaveLength(1);
  return found[0]?.body ?? "";
}

const PARTS = ":is(.berth-bar, .berth-tile, .berth-dock-shell)";
const kept = (color: string) => `color-mix(in srgb, ${color} var(--keep), transparent)`;

test("nothing applies at 0 nor at 100, where the root has no data-fade", () => {
  expect(RULES.length).toBeGreaterThan(5);
  for (const { selector, body } of RULES) {
    // The one thing read from outside the fading part: the theme's own secondary ink.
    if (selector === ":root") {
      expect(body).toBe("--fade-ink2: var(--at-ink2);");
      continue;
    }
    expect(selector).toMatch(/^:is\(:root, \.berth-fade\)\[data-fade(="far")?\]/);
    // One prefix per rule: a second selector in a list could leave the fading root.
    expect(selector.replace(/\([^()]*\)/g, "")).not.toContain(",");
  }
});

test("the card, its lines and its shadow go with the part's transparency", () => {
  expect(bodyOf(":is(:root, .berth-fade)[data-fade]")).toContain("--keep: calc(100% - var(--t) * 100%);");
  expect(bodyOf(`:is(:root, .berth-fade)[data-fade] ${PARTS}`)).toContain(`background: ${kept("var(--at-card)")};`);
  const tile = bodyOf(":is(:root, .berth-fade)[data-fade] .berth-tile");
  expect(tile).toContain(`border-color: ${kept("var(--at-line2)")};`);
  expect(tile).toContain(`box-shadow: 0 4px 12px -6px ${kept("rgba(0, 0, 0, 0.6)")};`);
  expect(bodyOf(":is(:root, .berth-fade)[data-fade] .berth-bar")).toContain(`border-bottom-color: ${kept("var(--at-line2)")};`);
  expect(bodyOf(":is(:root, .berth-fade)[data-fade] .berth-dock-shell")).toContain(
    `box-shadow: 0 0 0 1px ${kept("var(--at-line2)")}, 0 14px 34px -12px ${kept("rgba(0, 0, 0, 0.75)")};`,
  );
});

test("the bar editor's chips go with the bar, but for the dragged one, which passes over the others", () => {
  expect(bodyOf(":is(:root, .berth-fade)[data-fade] .berth-chip:not([data-dragging])")).toBe(`background: ${kept("var(--at-card)")};`);
});

test("the secondary ink goes to the ink, from the root's own", () => {
  // Naming itself would be a cycle, which leaves the variable without a value.
  expect(bodyOf(":root")).toContain("--fade-ink2: var(--at-ink2);");
  expect(bodyOf(`:is(:root, .berth-fade)[data-fade] ${PARTS}`)).toContain(
    "--at-ink2: color-mix(in srgb, var(--at-ink) calc(var(--t) * 100%), var(--fade-ink2));",
  );
});

test("the text's halo is the card's colour: two layers in dark, one faint one in light", () => {
  const body = bodyOf(`:is(:root, .berth-fade)[data-fade] ${PARTS}`);
  expect(body).toContain("--halo: color-mix(in srgb, var(--at-card) min(100%, var(--t) * 160%), transparent);");
  expect(body).toContain("text-shadow: 0 0 2px var(--halo), 0 0 5px var(--halo);");
  const light = bodyOf(`:is(:root, .berth-fade)[data-fade][data-theme="light"] ${PARTS}`);
  expect(light).toBe("text-shadow: 0 0 2px color-mix(in srgb, var(--at-card) calc(var(--t) * 30%), transparent);");
});

test("the buttons of the bar and the tiles wear the halo, accent-filled controls none", () => {
  expect(bodyOf(":is(:root, .berth-fade)[data-fade] :is(.berth-bar, .berth-tile) button")).toBe("text-shadow: inherit;");
  expect(bodyOf(`:is(:root, .berth-fade)[data-fade] ${PARTS} .berth-filled`)).toBe("text-shadow: none;");
});

test("a card inside a widget and a picture under a tile fade too", () => {
  // The widgets write their fill inline: only `!important` outweighs it.
  expect(bodyOf(":is(:root, .berth-fade)[data-fade] .berth-inset")).toBe(`background: ${kept("var(--at-raise)")} !important;`);
  expect(bodyOf(":is(:root, .berth-fade)[data-fade] .berth-backdrop")).toBe("opacity: calc(1 - var(--t));");
});

test("over a picture more than half gone, the texts take the tile's inks", () => {
  // On the tile, not the root: `--at-ink2` is the tile's own.
  const body = bodyOf(':is(:root, .berth-fade)[data-fade="far"] .berth-tile');
  for (const [name, from] of [
    ["--splash-ink", "--at-ink"],
    ["--splash-ink2", "--at-ink2"],
    ["--splash-line", "--at-line2"],
    ["--splash-raise", "--at-raise"],
  ]) {
    expect(body).toContain(`${name}: var(${from});`);
  }
});
