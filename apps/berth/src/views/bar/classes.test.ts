import { expect, test } from "vitest";

/** The bar's views and every style sheet of the app, as text (Vite's raw imports). */
const views = import.meta.glob<string>(["./**/*.tsx", "!./**/*.test.tsx"], {
  query: "?raw",
  import: "default",
  eager: true,
});
/** The app's style sheets, by path; read from disk, as the test run does not load CSS. */
const sheetPaths = Object.keys(import.meta.glob("../../**/*.css"));

/** Node's `readFileSync`, loaded by name: the app's types do not include Node's. */
async function readSheets(): Promise<string> {
  const fsModule = "node:fs";
  const fs = (await import(/* @vite-ignore */ fsModule)) as { readFileSync: (path: URL, encoding: "utf8") => string };
  return sheetPaths.map((path) => fs.readFileSync(new URL(path, import.meta.url), "utf8")).join("\n");
}

/** The `berth-` classes written in the bar's views, literal or in template strings. */
function barClasses(): Set<string> {
  const classes = new Set<string>();
  for (const source of Object.values(views)) {
    for (const match of source.matchAll(/className=(?:"([^"]*)"|\{`([^`]*)`\})/g)) {
      for (const name of (match[1] ?? match[2] ?? "").split(/\s+/)) {
        if (/^berth-[\w-]+$/.test(name)) classes.add(name);
      }
    }
  }
  return classes;
}

/** The CSS without its `@media` blocks: a forced-colors override alone is no style. */
const withoutMedia = (css: string) => css.replace(/@media[^{]*\{(?:[^{}]*\{[^}]*\})*[^{}]*\}/g, "");

test("every class the bar's views use has a rule in Berth's style sheets", async () => {
  const css = withoutMedia(await readSheets());
  const missing = [...barClasses()].filter((name) => !new RegExp(`\\.${name}(?![\\w-])`).test(css));
  expect(missing).toEqual([]);
});

test("the guard sees the window list's dot and the menu's key", () => {
  const classes = barClasses();
  expect(classes.has("berth-mi-dot")).toBe(true);
  expect(classes.has("berth-mi-key")).toBe(true);
});

test("a bar widget's button gives way before the tray, as the group does", async () => {
  const css = await readSheets();
  const rule = /\.bb\.berth-bar-widget\s*\{([^}]*)\}/.exec(css)?.[1] ?? "";
  expect(rule).toMatch(/flex:\s*0 1 auto;/);
  expect(rule).toMatch(/min-width:\s*0;/);
});
