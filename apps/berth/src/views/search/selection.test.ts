import { expect, test } from "vitest";

/** The search panel's style sheet, read from disk: the test run does not load CSS. */
async function readSheet(): Promise<string> {
  const fsModule = "node:fs";
  const fs = (await import(/* @vite-ignore */ fsModule)) as { readFileSync: (path: URL, encoding: "utf8") => string };
  return fs.readFileSync(new URL("./search.css", import.meta.url), "utf8");
}

/** The declarations of the rule whose selector is exactly `selector` (after a rule, a comment
 * or the start), or `undefined`. */
function ruleBody(css: string, selector: string): string | undefined {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  return new RegExp(`(?:^|\\}|\\*/)\\s*${escaped}\\s*\\{([^}]*)\\}`).exec(css)?.[1];
}

const glassSelected = '.berth-search[data-glass="on"] .berth-search-row[aria-selected="true"]';

test("under glass, the selected row is a see-through wash of the ink, not an opaque colour", async () => {
  // Issue #34: the acrylic darkens a light ground until the translucent card meets the
  // opaque `--at-raise` (bench: 51 against 53). A wash of the ink keeps the same step from
  // the card whatever lies behind the glass.
  const body = ruleBody(await readSheet(), glassSelected);
  expect(body).toBeDefined();
  expect(body).toMatch(/background:\s*color-mix\(in oklab, var\(--at-ink\) \d+%, transparent\)/);
});

test("the opaque card keeps the mockup's raised row", async () => {
  expect(ruleBody(await readSheet(), '.berth-search-row[aria-selected="true"]')).toMatch(/background:\s*var\(--at-raise\)/);
});
