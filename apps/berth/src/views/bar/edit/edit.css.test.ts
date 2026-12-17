import { expect, test } from "vitest";

/** The bar editor's style sheet without its comments, read from disk: the test run does not load CSS. */
async function editSheet(): Promise<string> {
  const fsModule = "node:fs";
  const fs = (await import(/* @vite-ignore */ fsModule)) as { readFileSync: (path: URL, encoding: "utf8") => string };
  return fs.readFileSync(new URL("./edit.css", import.meta.url), "utf8").replace(/\/\*[\s\S]*?\*\//g, "");
}

/** The selector lists of the rules whose body contains `needle`. */
function selectorsWith(css: string, needle: string): string[] {
  return [...css.matchAll(/([^{}]+)\{([^{}]*)\}/g)].filter((rule) => (rule[2] ?? "").includes(needle)).map((rule) => (rule[1] ?? "").trim());
}

test("under full motion the drawer enters on its own keyframes, rise duration and pop easing", async () => {
  const css = await editSheet();
  const rules = selectorsWith(css, "var(--dur-rise)").filter((selector) => selector.includes(".berth-drawer"));
  expect(rules.length).toBeGreaterThan(0);
  for (const selector of rules) expect(selector).toContain('[data-motion="full"]');
  expect(css).toMatch(/var\(--dur-rise\)\s+var\(--ease-pop\)/);
  expect(css).toMatch(/@keyframes[^{]+\{[^}]*translateY\(-10px\) scale\(0?\.97\)/);
});

test("the drawer's own entrance moves only where the glass switch lets a surface move", async () => {
  const css = await editSheet();
  for (const selector of selectorsWith(css, "var(--dur-rise)")) {
    for (const part of selector.split(",")) expect(part).toContain(':root:not([data-surface="translucent"])[data-motion="full"]');
  }
});

test("the drawer leaves its origin to lot A's anchor", async () => {
  expect(await editSheet()).not.toContain("transform-origin");
});

test("the ghost wears lot A's placement-preview frame, on its own radius", async () => {
  const css = await editSheet();
  const ghost = [...css.matchAll(/([^{}]+)\{([^{}]*)\}/g)].find((rule) => (rule[1] ?? "").trim() === ".berth-chip-ghost")?.[2] ?? "";
  expect(ghost).toContain("border: var(--frame-stroke) solid var(--at-coral)");
  expect(ghost).toContain("color-mix(in oklab, var(--at-coral) var(--frame-fill), transparent)");
  expect(ghost).toContain("border-radius: 8px");
});

test("only full motion scales the dragged chip", async () => {
  const css = await editSheet();
  const rules = selectorsWith(css, "scale(1.04)");
  expect(rules.length).toBeGreaterThan(0);
  for (const selector of rules) for (const part of selector.split(",")) expect(part).toContain('[data-motion="full"]');
});

test("a chip arrives on its born keyframes and leaves on its gone ones", async () => {
  const css = await editSheet();
  expect(css).toMatch(/berth-chip-born\s+380ms\s+var\(--ease-born\)/);
  expect(css).toMatch(/berth-chip-gone\s+160ms/);
  expect(css).toMatch(/@keyframes berth-chip-born\s*\{[^}]*opacity: 0;\s*transform: scale\(0?\.6\)/);
});

test("reduced motion only fades the chips and the ghost", async () => {
  const css = await editSheet();
  const reduced = [...css.matchAll(/([^{}]+)\{([^{}]*)\}/g)].filter((rule) => (rule[1] ?? "").includes('[data-motion="reduced"]'));
  expect(reduced.length).toBeGreaterThan(0);
  for (const rule of reduced) {
    expect(rule[2]).toContain("var(--dur-fade)");
    expect(rule[2]).not.toContain("scale(");
  }
});
