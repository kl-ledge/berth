// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { callsTo, invoke, settingsWith } from "../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

import { Windows } from "./Windows";
import { snapInset } from "./SnapPreview";

beforeEach(() => {
  vi.useFakeTimers();
  invoke.mockReset();
  invoke.mockImplementation(() => Promise.resolve(undefined));
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

const hides = () => screen.getByRole("switch", { name: "Masquer la barre et le dock en plein écran" });

test("fullscreen switch reflects the snapshot and sends set_fullscreen_hides_bar", () => {
  const { rerender } = render(<Windows settings={settingsWith({ fullscreenHidesBar: true })} />);
  expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Fenêtres");
  expect(screen.getByText("Placement au clavier et à la souris, avec la même respiration que le dock.")).toBeTruthy();
  expect(screen.getByText("F11 ou une vidéo en plein écran prennent tout l'écran.")).toBeTruthy();
  expect(hides().getAttribute("aria-checked")).toBe("true");
  fireEvent.click(hides());
  expect(callsTo("set_fullscreen_hides_bar")).toEqual([{ on: false }]);
  rerender(<Windows settings={settingsWith({ fullscreenHidesBar: false })} />);
  expect(hides().getAttribute("aria-checked")).toBe("false");
  fireEvent.click(hides());
  expect(callsTo("set_fullscreen_hides_bar")).toEqual([{ on: false }, { on: true }]);
});

test("Windows page names the bar and the dock", () => {
  render(<Windows settings={settingsWith()} />);
  expect(screen.getByText("Masquer la barre et le dock en plein écran")).toBeTruthy();
});

test("margin slider shows the gap and sends set_window_gap", async () => {
  render(<Windows settings={settingsWith({ windowGap: 10 })} />);
  const slider = screen.getByRole("slider", { name: "Marge autour des fenêtres" }) as HTMLInputElement;
  expect(slider.value).toBe("10");
  expect(screen.getByText("10 px")).toBeTruthy();
  expect([slider.min, slider.max, slider.step]).toEqual(["0", "24", "2"]);
  fireEvent.change(slider, { target: { value: "12" } });
  await act(async () => void (await vi.advanceTimersByTimeAsync(150)));
  expect(callsTo("set_window_gap")).toEqual([{ gap: 12 }]);
});

test("shortcuts are listed as in the mockup", () => {
  render(<Windows settings={settingsWith()} />);
  const rows: [string, string][] = [
    ["Moitié gauche, moitié droite", "Ctrl Alt ← →"],
    ["Remplir", "Ctrl Alt ↑"],
    ["Centrer", "Ctrl Alt ↓"],
    ["Quarts", "Ctrl Alt U I J K"],
    ["Tiers", "Ctrl Alt D F G"],
    ["Deux tiers", "Ctrl Alt R Y"],
  ];
  expect(screen.getAllByRole("listitem")).toHaveLength(rows.length);
  for (const [label, keys] of rows) {
    expect(screen.getByText(label)).toBeTruthy();
    expect(screen.getByText(keys)).toBeTruthy();
  }
  expect(screen.getByText("Glisser une fenêtre vers un bord ou un coin la place aussi.")).toBeTruthy();
  expect(screen.getByText("Sur un écran vertical, les tiers s'empilent de haut en bas.")).toBeTruthy();
});

test("AltGr is said never to be taken, and nothing is named as already used", () => {
  render(<Windows settings={settingsWith()} />);
  expect(screen.getByText("L'Alt de droite (AltGr) n'est jamais pris : la frappe passe à l'application.")).toBeTruthy();
  expect(screen.queryByText(/Déjà utilisés/)).toBeNull();
});

test("the Ctrl drop zones are told", () => {
  render(<Windows settings={settingsWith()} />);
  expect(screen.getByText("Ctrl maintenu pendant le glisser affiche les zones où poser la fenêtre.")).toBeTruthy();
});

test("snapInset places the frame in the 92 px drawing", () => {
  expect(snapInset(10)).toEqual({ inset: 11, middle: 5 });
  expect(snapInset(0)).toEqual({ inset: 6, middle: 0 });
});

test("the snap preview follows the margin", () => {
  const { container, rerender } = render(<Windows settings={settingsWith({ windowGap: 10 })} />);
  const frame = () => container.querySelector(".berth-snap-frame") as HTMLElement;
  expect([frame().style.left, frame().style.top, frame().style.bottom, frame().style.right]).toEqual(["11px", "11px", "11px", "calc(50% + 5px)"]);
  rerender(<Windows settings={settingsWith({ windowGap: 24 })} />);
  expect([frame().style.left, frame().style.right]).toEqual(["18px", "calc(50% + 12px)"]);
  expect(container.querySelector(".berth-snap")?.getAttribute("aria-hidden")).toBe("true");
  expect(screen.getByText("Aperçu d'aimantation")).toBeTruthy();
  expect(screen.getByText("Cadre et fond transparent dans la couleur principale.")).toBeTruthy();
});
