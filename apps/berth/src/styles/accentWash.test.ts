import { expect, test } from "vitest";

/** Node's `readFileSync`, loaded by name: the app's types do not include Node's. */
async function read(path: string): Promise<string> {
  const fsModule = "node:fs";
  const fs = (await import(/* @vite-ignore */ fsModule)) as { readFileSync: (path: URL, encoding: "utf8") => string };
  return fs.readFileSync(new URL(path, import.meta.url), "utf8");
}

/** The declarations of the rule whose selector is exactly `selector`, or `undefined`. */
function ruleBody(css: string, selector: string): string | undefined {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  return new RegExp(`(?:^|\\}|\\*/)\\s*${escaped}\\s*\\{([^}]*)\\}`).exec(css)?.[1];
}

const WASH = "background: var(--at-wash)";

test("the accent wash is 16 % of the accent in dark and 14 % in light", async () => {
  const tokens = await read("./tokens.css");
  expect(ruleBody(tokens, ':root[data-theme="dark"]')).toContain("--at-wash: color-mix(in oklab, var(--at-coral) 16%, transparent)");
  expect(ruleBody(tokens, ':root, :root[data-theme="light"]')).toContain("--at-wash: color-mix(in oklab, var(--at-coral) 14%, transparent)");
});

test("menu rows, bar buttons, search rows, previews and settings parts wear the wash, not a solid raise", async () => {
  const menu = await read("../views/menu/menu.css");
  expect(ruleBody(menu, "button.berth-mi:hover,\nbutton.berth-mi:focus-visible")).toContain(WASH);
  const bar = await read("../views/bar/bar.css");
  expect(ruleBody(bar, 'button.bb:hover,\nbutton.bb[aria-expanded="true"]')).toContain(WASH);
  const search = await read("../views/search/search.css");
  expect(ruleBody(search, '.berth-search-row[aria-selected="true"]')).toContain(WASH);
  const settings = await read("../views/settings/settings.css");
  const parts = await read("../views/settings/PartList.css");
  expect(ruleBody(parts, ".berth-part:hover")).toContain(WASH);
  expect(ruleBody(settings, ".berth-set-winbtn:hover")).toMatch(/color-mix\(in oklab, var\(--at-ink\) \d+%, transparent\)/);
  const pages = await read("../views/settings/pages/pages.css");
  expect(ruleBody(pages, ".berth-city-results button:hover")).toMatch(/color-mix\(in oklab, var\(--at-ink\) \d+%, transparent\)/);
  const preview = await read("../views/preview/preview.css");
  expect(preview).not.toMatch(/:hover[^{]*\{[^}]*background:\s*var\(--at-raise\)/);
});

test("the menu's size row is scoped to the menu, so settings pickers keep theirs", async () => {
  const menu = await read("../views/menu/menu.css");
  expect(menu).toContain('[data-glass="on"] .berth-menu .berth-seg');
  expect(menu).not.toMatch(/\[data-glass="on"\] \.berth-seg/);
});

test("the dock's attention badge wears the accent and beats only with full motion", async () => {
  const dock = await read("../views/dock/dock.css");
  const badge = ruleBody(dock, ".dk .badge");
  expect(badge).toContain("background: var(--at-coral)");
  expect(badge).not.toContain("animation");
  expect(badge).not.toContain("box-shadow");
  expect(ruleBody(dock, '[data-motion="full"] .dk .badge')).toContain("animation: dk-badge 1.1s ease-in-out infinite");
  expect(dock.match(/animation:\s*dk-badge/g)).toHaveLength(1);
});

test("the dock's open dot wears the accent", async () => {
  const dock = await read("../views/dock/dock.css");
  expect(ruleBody(dock, ".dk .dot")).toContain("background: var(--at-coral)");
});

test("--ring and the selection follow the accent", async () => {
  const accent = await read("../lib/accent.ts");
  expect(accent).toContain('["--ring", "accent"]');
  expect(accent).toContain('["--sidebar-ring", "accent"]');
  const tokens = await read("./tokens.css");
  expect(tokens).toMatch(/::selection\s*\{[^}]*color-mix\(in oklab, var\(--at-coral\)/);
});

/** Relative luminance of a `#rrggbb` colour (WCAG 2). */
function luminance(rgb: number[]): number {
  const [r, g, b] = rgb.map((c) => {
    const s = c / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r! + 0.7152 * g! + 0.0722 * b!;
}
const parse = (hex: string) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));
const over = (fg: number[], bg: number[], a: number) => fg.map((c, i) => c * a + bg[i]! * (1 - a));
const ratio = (a: number[], b: number[]) => {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi! + 0.05) / (lo! + 0.05);
};

test.each([
  ["light", "#d6543d", "#fffefb", "#fbf7f1", "#251e14", 0.14],
  ["dark", "#f27a63", "#2c2924", "#221f1b", "#f3eee6", 0.16],
])("primary ink on the default coral wash stays >= 4.5:1 (%s)", (theme, coral, card, pane, ink, alpha) => {
  for (const ground of [card, pane]) {
    const wash = over(parse(coral), parse(ground), alpha);
    const value = ratio(parse(ink), wash);
    console.info(`${theme} ink on wash over ${ground}: ${value.toFixed(2)}:1`);
    expect(value).toBeGreaterThanOrEqual(4.5);
  }
});

test("the accent preview declares its own wash, so a pending colour on it reaches the selected row", async () => {
  const picker = await read("../views/settings/controls/picker.css");
  expect(ruleBody(picker, ".berth-accent-preview")).toContain("--at-wash: color-mix(in oklab, var(--at-coral) 14%, transparent)");
  expect(ruleBody(picker, ':root[data-theme="dark"] .berth-accent-preview')).toContain(
    "--at-wash: color-mix(in oklab, var(--at-coral) 16%, transparent)",
  );
  expect(ruleBody(picker, ".berth-preview-row")).toContain(WASH);
  const controls = await read("../views/settings/controls/controls.css");
  expect(controls).not.toContain('input[type="color"]');
});
