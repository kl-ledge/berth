// @vitest-environment jsdom
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";

vi.mock("../controls/Switch", async (importOriginal) => {
  const original = await importOriginal<typeof import("./Switch")>();
  return {
    ...original,
    SwitchButton: (props: Parameters<typeof original.SwitchButton>[0]) => (
      <span data-shared="switch-button">
        <original.SwitchButton {...props} />
      </span>
    ),
  };
});

import { BarWidgetsGroup } from "../pages/BarWidgetsGroup";
import { settingsWith, snapshot } from "../testing";

afterEach(cleanup);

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

test("the bar widgets page renders the shared switch button, one per widget", () => {
  render(<BarWidgetsGroup snapshot={{ ...snapshot, settings: settingsWith({ barWidgets: ["clock"] }) }} />);
  const switches = screen.getAllByRole("switch");
  expect(switches.length).toBeGreaterThan(0);
  for (const s of switches) expect(s.closest("[data-shared='switch-button']")).not.toBeNull();
});

test("the off track is an ink fill with an inset ring, never --at-raise", async () => {
  const css = await read("./controls.css");
  const off = ruleBody(css, ".berth-switch")!;
  expect(off).not.toContain("--at-raise");
  expect(off).toMatch(/background: var\(--sw-off\)/);
  expect(off).toMatch(/box-shadow: inset 0 0 0 1px/);
  expect(ruleBody(css, '.berth-switch[aria-checked="true"]')).toContain("background: var(--at-coral)");
});

// Measured with the group wash over the card at the glass' most transparent tint
// (dark 70 %, light 80 %) on an opaque card, a white and a black desktop.
const THEMES = {
  dark: { card: "#2c2924", ink: "#f3eee6", group: 0.04, tint: 0.7 },
  light: { card: "#fffefb", ink: "#251e14", group: 0.03, tint: 0.8 },
} as const;

const rgb = (hex: string) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));
const over = (fg: number[], a: number, bg: number[]) => fg.map((f, i) => f * a + bg[i]! * (1 - a));
const lum = (c: number[]) => {
  const [r, g, b] = c.map((v) => (v / 255 <= 0.03928 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r! + 0.7152 * g! + 0.0722 * b!;
};
const ratio = (a: number[], b: number[]) => {
  const [hi, lo] = [lum(a), lum(b)].sort((x, y) => y - x);
  return (hi! + 0.05) / (lo! + 0.05);
};

test("the off track reaches 3:1 against its group on every card, both themes", async () => {
  const css = await read("./controls.css");
  for (const [theme, t] of Object.entries(THEMES)) {
    const selector = theme === "dark" ? ':root[data-theme="dark"]' : ":root";
    const pct = Number(/--sw-off: color-mix\(in srgb, var\(--at-ink\) (\d+)%, transparent\)/.exec(ruleBody(css, selector) ?? "")?.[1]);
    expect(pct, theme).toBeGreaterThan(0);
    for (const desktop of [null, [255, 255, 255], [0, 0, 0]]) {
      const base = desktop ? over(rgb(t.card), t.tint, desktop) : rgb(t.card);
      const group = over(rgb(t.ink), t.group, base);
      const track = over(rgb(t.ink), pct / 100, group);
      expect(ratio(track, group), `${theme} ${String(desktop)}`).toBeGreaterThanOrEqual(3);
    }
  }
});

test("the control centre chip has an off ring, and its hovers are washes", async () => {
  const cc = await read("../../bar/control/control.css");
  expect(ruleBody(cc, ".berth-cc-chip")).toContain("box-shadow: inset 0 0 0 1px");
  expect(cc).not.toMatch(/:hover[^{]*\{[^}]*background:\s*var\(--at-raise\)/);
  const clock = await read("../../bar/clock/clock.css");
  expect(clock).not.toMatch(/:hover[^{]*\{[^}]*background:\s*var\(--at-raise\)/);
});
