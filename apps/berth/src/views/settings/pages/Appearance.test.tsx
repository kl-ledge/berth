// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { callsTo, invoke, settingsWith, snapshot } from "../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

import { Appearance } from "./Appearance";

beforeEach(() => {
  invoke.mockReset();
  invoke.mockImplementation(() => Promise.resolve(undefined));
});

afterEach(cleanup);

test("one Transparence slider replaces the surface cards", () => {
  render(<Appearance settings={settingsWith({ surface: "opaque", glassPct: 0 })} />);
  for (const name of [/^Opaque/, /^Translucide/, /^Verre liquide/]) {
    expect(screen.queryByRole("button", { name })).toBeNull();
  }
  expect(document.querySelector(".berth-surfaces, .berth-surface")).toBeNull();
  expect(screen.queryByText(/Verre liquide/)).toBeNull();
  const slider = screen.getByRole("slider", { name: "Transparence" }) as HTMLInputElement;
  expect([slider.min, slider.max, slider.step, slider.value]).toEqual(["0", "100", "5", "0"]);
  const ends = Array.from(document.querySelectorAll(".berth-range-ends span")).map((e) => e.textContent);
  expect(ends).toEqual(["Opaque", "Translucide"]);
});

test("the caption under the slider says what its ends do and that every window follows it", () => {
  render(<Appearance settings={settingsWith()} />);
  expect(screen.queryByText("S'applique aux widgets et à la barre du haut.")).toBeNull();
  const caption = screen.getByText("0 : opaque. 100 : translucide. S'applique à toutes les fenêtres de Berth.");
  // Right under the slider's group, not at the foot of the page.
  expect(caption.previousElementSibling?.querySelector('[role="slider"], input[type="range"]')).not.toBeNull();
});

test("the theme is chosen among Auto, Clair and Sombre", () => {
  render(<Appearance settings={settingsWith({ theme: "auto" })} />);
  const group = screen.getByRole("group", { name: "Thème" });
  expect(within(group).getByRole("button", { name: "Auto" }).getAttribute("aria-pressed")).toBe("true");
  fireEvent.click(within(group).getByRole("button", { name: "Clair" }));
  fireEvent.click(within(group).getByRole("button", { name: "Sombre" }));
  expect(callsTo("set_theme")).toEqual([{ theme: "light" }, { theme: "dark" }]);
});

test("a note says the tray icons follow Windows' theme", () => {
  render(<Appearance settings={settingsWith()} />);
  expect(screen.getByText("Les icônes de la zone de notification suivent le thème de Windows.")).toBeTruthy();
});

test("the accent is chosen among the swatches and sends set_accent", () => {
  render(<Appearance settings={settingsWith({ accent: "coral" })} />);
  const group = screen.getByRole("radiogroup", { name: "Couleur d'accent" });
  expect(within(group).getByRole("radio", { name: "Corail" }).getAttribute("aria-checked")).toBe("true");
  fireEvent.click(within(group).getByRole("radio", { name: "Sauge" }));
  expect(callsTo("set_accent")).toEqual([{ accent: "sage" }]);
});

test("the Windows swatch shows Windows' accent whatever accent is chosen", () => {
  const swatch = () => within(screen.getByRole("radiogroup", { name: "Couleur d'accent" })).getByRole("radio", { name: "Windows" }) as HTMLElement;
  const { unmount } = render(<Appearance settings={settingsWith({ accent: "coral" })} systemAccent={{ light: "#c21c14", dark: "#f38064" }} />);
  expect(swatch().style.getPropertyValue("--swatch")).toBe("#c21c14");
  unmount();
  // Windows gave no palette: the page's own blue.
  render(<Appearance settings={settingsWith({ accent: "coral" })} systemAccent={null} />);
  expect(swatch().style.getPropertyValue("--swatch")).toBe("#0078d4");
});

test("the free colour picker is on the page, with no native colour dialog", () => {
  const { container } = render(<Appearance settings={settingsWith({ accent: "coral", accentCustom: "#2040c0" })} />);
  expect(screen.getByRole("slider", { name: "Saturation et luminosité" })).toBeTruthy();
  expect(screen.getByRole("slider", { name: "Teinte" })).toBeTruthy();
  expect((screen.getByRole("textbox", { name: "Code couleur" }) as HTMLInputElement).value).toBe("#2040c0");
  expect(container.querySelector('input[type="color"]')).toBeNull();
});

test("a note says so when the current theme's accent was adjusted", () => {
  const base = snapshot.appearance.accent;
  document.documentElement.dataset.theme = "light";
  const adjusted = { ...base, light: { ...base.light, adjusted: true }, dark: { ...base.dark, adjusted: false } };
  const { unmount } = render(<Appearance settings={settingsWith({ accent: "custom" })} accent={adjusted} />);
  expect(screen.getByText("Ajustée pour rester lisible")).toBeTruthy();
  unmount();
  render(<Appearance settings={settingsWith({ accent: "custom" })} accent={base} />);
  expect(screen.queryByText("Ajustée pour rester lisible")).toBeNull();
});

test("the Transparence slider sends set_glass_pct", () => {
  vi.useFakeTimers();
  try {
    render(<Appearance settings={settingsWith({ surface: "translucent", glassPct: 100 })} />);
    const slider = screen.getByRole("slider", { name: "Transparence" }) as HTMLInputElement;
    expect([slider.min, slider.max, slider.step, slider.value, slider.disabled]).toEqual(["0", "100", "5", "100", false]);
    fireEvent.change(slider, { target: { value: "60" } });
    vi.advanceTimersByTime(200);
    fireEvent.change(slider, { target: { value: "0" } });
    vi.advanceTimersByTime(200);
    expect(callsTo("set_glass_pct")).toEqual([{ pct: 60 }, { pct: 0 }]);
    expect(callsTo("set_surface")).toEqual([]);
  } finally {
    vi.useRealTimers();
  }
});

test("the Transparence slider is never disabled, even at 0", () => {
  render(<Appearance settings={settingsWith({ surface: "opaque", glassPct: 0 })} />);
  const slider = screen.getByRole("slider", { name: "Transparence" }) as HTMLInputElement;
  expect(slider.disabled).toBe(false);
  expect(slider.value).toBe("0");
});

test("the animations segments send set_motion, and the current one is pressed", () => {
  render(<Appearance settings={settingsWith({ motion: "reduced" })} />);
  const group = screen.getByRole("group", { name: "Animations" });
  const labels = Array.from(group.querySelectorAll("button")).map((b) => [b.textContent, b.getAttribute("aria-pressed")]);
  expect(labels).toEqual([
    ["Comme Windows", "false"],
    ["Réduites", "true"],
    ["Aucune", "false"],
  ]);
  fireEvent.click(screen.getByRole("button", { name: "Aucune" }));
  expect(callsTo("set_motion")).toEqual([{ motion: "none" }]);
});

const PARTS = [
  ["topbar", "Barre du haut"],
  ["widgets", "Widgets"],
  ["dock", "Dock"],
] as const;

test("the « Sans fond » group sits between the slider's caption and « Animations »", () => {
  render(<Appearance settings={settingsWith()} />);
  const description = screen.getByText("Posé directement sur le fond d'écran. Même apparence en clair et en sombre.");
  const group = description.closest(".berth-group")!;
  expect(within(group as HTMLElement).getByText("Sans fond")).toBeTruthy();
  expect(group.previousElementSibling?.textContent).toMatch(/^0 : opaque/);
  expect(group.nextElementSibling?.querySelector('[aria-label="Animations"]')).not.toBeNull();
  const switches = within(group as HTMLElement).getAllByRole("switch");
  expect(switches.map((s) => s.getAttribute("aria-label"))).toEqual(["Barre du haut sans fond", "Widgets sans fond", "Dock sans fond"]);
  expect(Array.from(group.querySelectorAll(".berth-switch-row .berth-row-label")).map((e) => e.textContent)).toEqual(PARTS.map(([, label]) => label));
});

test.each(PARTS)("the %s switch shows the snapshot and sends the opposite value", (part, label) => {
  for (const on of [false, true]) {
    invoke.mockClear();
    const bare = { topbar: false, widgets: false, dock: false, [part]: on };
    const { unmount } = render(<Appearance settings={settingsWith({ bare })} />);
    const control = screen.getByRole("switch", { name: `${label} sans fond` });
    expect(control.getAttribute("aria-checked")).toBe(String(on));
    fireEvent.click(control);
    expect(callsTo("set_bare")).toEqual([{ part, on: !on }]);
    unmount();
  }
});

test("the slider's caption follows the bare parts", () => {
  render(<Appearance settings={settingsWith({ bare: { topbar: false, widgets: false, dock: true } })} />);
  expect(screen.getByText("0 : opaque. 100 : translucide. Règle la barre du haut, les widgets, les menus et les fenêtres de Berth.")).toBeTruthy();
});

test("the line under « Sans fond » describes each of the three switches", () => {
  render(<Appearance settings={settingsWith()} />);
  const line = screen.getByText("Posé directement sur le fond d'écran. Même apparence en clair et en sombre.");
  expect(line.id).not.toBe("");
  for (const [, label] of PARTS) {
    expect(screen.getByRole("switch", { name: `${label} sans fond` }).getAttribute("aria-describedby")).toBe(line.id);
  }
});
