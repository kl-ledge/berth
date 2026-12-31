// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import type { Transparency as TransparencySetting } from "../../../lib/snapshot";
import { Transparency, transparencySummary, transparencyText } from "./Transparency";

afterEach(cleanup);

const setting = (changes: Partial<TransparencySetting> = {}): TransparencySetting => ({
  mode: "together",
  all: 60,
  topbar: 20,
  widgets: 100,
  dock: 0,
  windows: 100,
  ...changes,
});

/** Shows the group; `onMode` and `onPct` record what it asks for. */
function show(changes?: Partial<TransparencySetting>) {
  const asked = { onMode: vi.fn(), onPct: vi.fn() };
  const { rerender } = render(<Transparency setting={setting(changes)} {...asked} />);
  return { ...asked, change: (next: Partial<TransparencySetting>) => rerender(<Transparency setting={setting(next)} {...asked} />) };
}

/** The sliders in order: name, value and what is read out. */
const sliders = () =>
  screen
    .getAllByRole<HTMLInputElement>("slider")
    .map((s) => [document.getElementById(s.getAttribute("aria-labelledby") ?? "")?.textContent, s.value, s.getAttribute("aria-valuetext")]);

test.each([
  [0, "all", "Opaque"],
  [60, "all", "60 %"],
  [100, "all", "Sans fond"],
  [100, "topbar", "Sans fond"],
  [100, "widgets", "Sans fond"],
  [100, "dock", "Sans fond"],
  // The windows keep a ground.
  [100, "windows", "100 %"],
  [0, "windows", "Opaque"],
] as const)("%i on the « %s » slider reads « %s »", (pct, slider, text) => {
  expect(transparencyText(pct, slider)).toBe(text);
});

test("together, one slider drives all of Berth", () => {
  show();
  expect(sliders()).toEqual([["Tout Berth", "60", "60 %"]]);
  const values = [...document.querySelectorAll(".berth-range-value")].map((e) => e.textContent);
  expect(values).toEqual(["60 %"]);
});

test("separately, each part has its slider, in the order of the screen", () => {
  show({ mode: "separate" });
  expect(sliders()).toEqual([
    ["Barre du haut", "20", "20 %"],
    ["Widgets", "100", "Sans fond"],
    ["Dock", "0", "Opaque"],
    ["Menus et fenêtres", "100", "100 %"],
  ]);
});

test("choosing the other way asks for the mode and nothing else", () => {
  const { onMode, onPct, change } = show();
  const together = screen.getByRole("button", { name: "Ensemble" });
  const separate = screen.getByRole("button", { name: "Séparément" });
  expect(screen.getByRole("group", { name: "Réglage de la transparence" }).contains(separate)).toBe(true);
  expect([together, separate].map((b) => b.getAttribute("aria-pressed"))).toEqual(["true", "false"]);
  fireEvent.click(separate);
  change({ mode: "separate" });
  expect([together, separate].map((b) => b.getAttribute("aria-pressed"))).toEqual(["false", "true"]);
  expect(onMode.mock.calls).toEqual([["separate"]]);
  expect(onPct).not.toHaveBeenCalled();
});

test("a slider sends its value once, when it is released", () => {
  const { onPct } = show({ mode: "separate" });
  const dock = screen.getByRole("slider", { name: "Dock" });
  fireEvent.pointerDown(dock);
  for (const value of ["10", "25", "40"]) fireEvent.change(dock, { target: { value } });
  expect(onPct).not.toHaveBeenCalled();
  expect(dock.getAttribute("aria-valuetext")).toBe("40 %");
  fireEvent.pointerUp(window);
  expect(onPct.mock.calls).toEqual([["dock", 40]]);
});

test("the group says what its ends do and what « Menus et fenêtres » covers", () => {
  show();
  expect(screen.getByText("0 % : opaque. 100 % : sans fond, posé sur le fond d'écran. Les menus restent en verre.")).toBeTruthy();
  expect(
    screen.getByText(
      "« Menus et fenêtres » : menus, centre de contrôle, calendrier, recherche, galerie, aperçus du dock et Réglages. À 100 %, ils gardent un verre flouté pour rester lisibles au-dessus des applications.",
    ),
  ).toBeTruthy();
});

test.each([
  [{ all: 0 }, "Opaque"],
  [{ all: 100 }, "Sans fond"],
  [{ all: 60 }, "Transparence 60 %"],
  [{ mode: "separate", all: 60 }, "Transparence par partie"],
] as const)("the page's summary of %o is « %s »", (changes, text) => {
  expect(transparencySummary(setting(changes))).toBe(text);
});
