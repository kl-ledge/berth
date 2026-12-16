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

test("the selected row is a see-through wash of the accent, so it holds over glass and opaque cards alike", async () => {
  // Issue #34: a solid `--at-raise` met the translucent card at 53 against 51; a wash keeps
  // its step whatever lies behind the glass, and shows the accent.
  const css = await readSheet();
  expect(ruleBody(css, '.berth-search-row[aria-selected="true"]')).toMatch(/background:\s*var\(--at-wash\)/);
  expect(css).not.toMatch(/data-glass[^{]*aria-selected/);
});
