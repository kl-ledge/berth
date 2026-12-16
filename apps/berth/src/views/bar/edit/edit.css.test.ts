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
