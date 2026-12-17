import { expect, test } from "vitest";
import css from "./settings.css?inline";
import controlsCss from "./controls/controls.css?inline";
import pageCss from "./page.css?inline";
import partCss from "./PartList.css?inline";
import pagesCss from "./pages/pages.css?inline";

/** The declarations of the first rule whose selector is exactly `selector`, in `sheet` (the window's by default). */
function body(selector: string, sheet: string = css): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  return new RegExp(`(?:^|\\}|\\*/)\\s*${escaped}\\s*\\{([^}]*)\\}`).exec(sheet)?.[1] ?? "";
}

/** The body of the `@keyframes name` block. */
function keyframes(name: string): string {
  return new RegExp(`@keyframes ${name}\\s*\\{([^{}]*\\{[^}]*\\})*\\s*\\}`).exec(css)?.[0] ?? "";
}

test("a page enters in 220 ms, sliding under full and fading under reduced, and stays still under none", () => {
  const full = body('[data-motion="full"] .berth-set-pane');
  expect(full).toContain("220ms");
  expect(full).toContain("--ease-out-soft");
  expect(full).toContain("berth-pane-in");
  const slide = keyframes("berth-pane-in");
  expect(slide).toContain("opacity: 0");
  expect(slide).toContain("translateX(10px)");
  const reduced = body('[data-motion="reduced"] .berth-set-pane');
  expect(reduced).toContain("--dur-fade");
  expect(reduced).toContain("berth-pane-fade");
  const fade = keyframes("berth-pane-fade");
  expect(fade).toContain("opacity: 0");
  expect(fade).not.toContain("transform");
  expect(css).not.toContain('[data-motion="none"] .berth-set-pane');
  expect(css).not.toContain("prefers-reduced-motion");
});

test("the rows, chips, search and columns keep the mockup's sizes", () => {
  expect(body(".berth-part", partCss)).toContain("height: 52px");
  expect(body(".berth-part-chip", partCss)).toContain("width: 30px");
  expect(body(".berth-part-chip", partCss)).toContain("height: 30px");
  expect(body('.berth-part[aria-current="page"] .berth-part-chip', partCss)).toContain("var(--at-coral)");
  expect(body(".berth-set-search")).toContain("width: 380px");
  expect(body(".berth-set-left")).toContain("overflow-y: auto");
  expect(body(".berth-settings")).toContain("grid-template-columns: 480px minmax(0, 1fr)");
});

test("the pages are cards of rows, as in the mockup", () => {
  const group = body(".berth-group", pageCss);
  expect(group).toMatch(/background: var\(--at-card\)/);
  expect(group).toContain("border: 1px solid var(--at-line);");
  expect(group).toContain("border-radius: 12px");
  expect(body(".berth-row", pageCss)).toContain("padding: 14px 16px");
  expect(body(".berth-row + .berth-row", pageCss)).toContain("border-top: 1px solid var(--at-line);");
  expect(body(".berth-row-label", pageCss)).toContain("font-size: 14px");
  expect(body(':root[data-surface="translucent"] .berth-settings[data-glass="on"] .berth-group', pageCss)).toContain("background: var(--set-group)");
  expect(body(".berth-switch-row", controlsCss)).toContain("padding: 14px 16px");
  expect(body(".berth-keys", pagesCss)).toContain("padding: 6px 16px");
});

test("the page head sits in the pane's padding, and only the pane scrolls", () => {
  const head = body(".berth-set-head", pageCss);
  expect(head).toContain("flex-direction: column");
  expect(head).toContain("gap: 4px");
  expect(head).not.toContain("padding");
  const title = body(".berth-set-head h1", pageCss);
  expect(title).toContain("font-size: 26px");
  expect(title).toContain("line-height: 1.15");
  expect(title).toContain("font-weight: 600");
  expect(body(".berth-set-head p", pageCss)).toContain("font-size: 14px");
  const crumb = body(".berth-crumb", pageCss);
  expect(crumb).toContain("font-size: 12px");
  expect(crumb).toContain("margin: 0");
  const pageBody = body(".berth-set-body", pageCss);
  expect(pageBody).toContain("gap: 18px");
  expect(pageBody).not.toMatch(/overflow|padding/);
  // The page rules live with the pages; the window's sheet keeps its frame and the part list.
  expect(css).not.toMatch(/\.berth-(set-head|set-body|group|row)\b/);
});

test("the accent button wins over the window's button reset", () => {
  const rule = body(".berth-settings .berth-accent-button", pagesCss);
  expect(rule).toContain("var(--at-coral-ink)");
  expect(rule).toContain("font-weight: 600");
  expect(body(".berth-accent-button", pagesCss)).toBe("");
});

test("the snap preview is the placement preview's frame, in the accent", () => {
  const frame = body(".berth-snap-frame", pagesCss);
  expect(frame).toContain("border: var(--frame-stroke) solid var(--at-coral)");
  expect(frame).toContain("color-mix(in oklab, var(--at-coral) var(--frame-fill), transparent)");
  expect(body('[data-motion="full"] .berth-snap-frame', pagesCss)).toContain("var(--dur-resize");
  expect(body(".berth-snap", pagesCss)).toContain("var(--set-wall)");
  expect(pagesCss).not.toContain("prefers-reduced-motion");
});

test("the lit target card wears an accent ring under full, an accent wash under reduced, and nothing under none", () => {
  const full = body('[data-motion="full"] [data-highlight="on"] .berth-group[data-target]::after', pageCss);
  expect(full).toContain("0 0 0 3px var(--at-coral)");
  expect(full).toContain("1.2s");
  const reduced = body('[data-motion="reduced"] [data-highlight="on"] .berth-group[data-target]::after', pageCss);
  expect(reduced).toContain("color-mix(in oklab, var(--at-coral) 16%, transparent)");
  expect(reduced).not.toContain("box-shadow");
  expect(body(".berth-group[data-target]::after", pageCss)).toContain("pointer-events: none");
  expect(pageCss).toContain("@keyframes berth-target-out");
  for (const sheet of [css, pageCss, controlsCss]) expect(sheet).not.toMatch(/\[data-motion="none"\][^{]*data-target/);
});

test("the part rules live in the part list's own sheet", () => {
  expect(css).not.toMatch(/\.berth-part/);
  expect(partCss).toContain(".berth-part-label");
});

test("the part list never scrolls sideways: its column hides overflow-x and long labels ellipsize", () => {
  const left = body(".berth-set-left");
  expect(left).toContain("overflow-x: hidden");
  expect(left).toContain("overflow-y: auto");
  // 480 px column - 1 px border - 20 px - 19 px padding = the 440 px preview.
  expect(left).toContain("padding: 20px 19px 20px 20px");
  expect(css).toContain("grid-template-columns: 480px");
  for (const selector of [".berth-part-label", ".berth-part-sum"]) {
    const rule = body(selector, partCss);
    expect(rule).toContain("min-width: 0");
    expect(rule).toContain("text-overflow: ellipsis");
    expect(rule).toContain("overflow: hidden");
  }
  expect(body(".berth-parts", partCss)).toContain("min-width: 0");
});

test("a widget's section on the Widgets page has a title and a line, in the page's sheet", () => {
  expect(body(".berth-wsection-head h2", pageCss)).toContain("font-weight: 600");
  expect(body(".berth-wsection-head p", pageCss)).toContain("color: var(--at-ink2)");
  expect(partCss).not.toMatch(/part-(sub|group|config|chevron)/);
});

test("the search field has no native clear button", () => {
  expect(body(".berth-set-search input::-webkit-search-cancel-button")).toContain("appearance: none");
});
