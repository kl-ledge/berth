// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { callsTo, invoke, settingsWith, snapshot } from "../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

import { Widgets } from "./Widgets";

beforeEach(() => {
  vi.useFakeTimers();
  invoke.mockReset();
  invoke.mockImplementation(() => Promise.resolve(undefined));
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

const wait = (ms: number) => act(async () => void (await vi.advanceTimersByTimeAsync(ms)));
const slider = () => screen.getByRole("slider", { name: "Taille" });

test("widget scale sends set_widget_pct with the slider value", async () => {
  render(<Widgets settings={settingsWith()} tiles={snapshot.tiles} />);
  expect(slider().getAttribute("min")).toBe("75");
  expect(slider().getAttribute("max")).toBe("150");
  expect(slider().getAttribute("step")).toBe("5");
  // Keyboard steps: the value shows at once, one command 150 ms after the last step.
  fireEvent.change(slider(), { target: { value: "105" } });
  fireEvent.change(slider(), { target: { value: "110" } });
  expect(screen.getByText("110 %")).toBeTruthy();
  await wait(149);
  expect(callsTo("set_widget_pct")).toEqual([]);
  await wait(1);
  expect(callsTo("set_widget_pct")).toEqual([{ pct: 110 }]);
  // A drag: the value follows the pointer; one command when it is released.
  fireEvent.pointerDown(slider());
  for (const value of ["115", "120", "125"]) fireEvent.change(slider(), { target: { value } });
  expect(screen.getByText("125 %")).toBeTruthy();
  await wait(500);
  expect(callsTo("set_widget_pct")).toEqual([{ pct: 110 }]);
  fireEvent.pointerUp(window);
  expect(callsTo("set_widget_pct")).toEqual([{ pct: 110 }, { pct: 125 }]);
  await wait(500);
  expect(callsTo("set_widget_pct")).toHaveLength(2);
});

test("the scale follows a new snapshot", () => {
  const { rerender } = render(<Widgets settings={settingsWith({ widgetPct: 100 })} tiles={snapshot.tiles} />);
  rerender(<Widgets settings={settingsWith({ widgetPct: 135 })} tiles={snapshot.tiles} />);
  expect((slider() as HTMLInputElement).value).toBe("135");
  expect(screen.getByText("135 %")).toBeTruthy();
});

test("lock switch reflects the snapshot and sends set_locked", () => {
  const { rerender } = render(<Widgets settings={settingsWith({ locked: false })} tiles={snapshot.tiles} />);
  const lock = screen.getByRole("switch", { name: "Verrouiller la disposition" });
  expect(lock.getAttribute("aria-checked")).toBe("false");
  expect(screen.getByText("Les widgets ne se déplacent plus à la souris.")).toBeTruthy();
  fireEvent.click(lock);
  expect(callsTo("set_locked")).toEqual([{ locked: true }]);
  rerender(<Widgets settings={settingsWith({ locked: true })} tiles={snapshot.tiles} />);
  expect(screen.getByRole("switch", { name: "Verrouiller la disposition" }).getAttribute("aria-checked")).toBe("true");
});

test("the tiles on the desktop are listed with their size", () => {
  render(<Widgets settings={settingsWith()} tiles={snapshot.tiles} />);
  const list = screen.getByRole("list");
  expect(
    within(list)
      .getAllByRole("listitem")
      .map((li) => li.textContent),
  ).toEqual(["Horloge1×1", "Calendrier1×1", "Météo2×1", "Musique2×1", "Calendrier2×1"]);
});

test("no tile on the desktop says so", () => {
  render(<Widgets settings={settingsWith()} tiles={[]} />);
  expect(screen.getByText("Aucun widget sur le bureau.")).toBeTruthy();
  expect(screen.queryByRole("list")).toBeNull();
});

test("« Ajouter un widget… » opens the gallery", () => {
  render(<Widgets settings={settingsWith()} tiles={snapshot.tiles} />);
  fireEvent.click(screen.getByRole("button", { name: "Ajouter un widget…" }));
  expect(callsTo("open_widget_gallery")).toHaveLength(1);
  expect(callsTo("widget_add")).toEqual([]);
  expect(screen.queryByRole("button", { name: "Petite" })).toBeNull();
});

test("a tile whose kind is not in the registry shows the kind", () => {
  render(
    <Widgets settings={settingsWith()} tiles={[{ id: 9, kind: "mystery", size: "1x4", sizes: ["1x4"], canGrow: [], resizable: false } as never]} />,
  );
  expect(screen.getByRole("listitem").textContent).toBe("mystery1×4");
});

test("each widget with options has its own section below the page's cards, lit only when targeted", () => {
  const { container, rerender } = render(<Widgets settings={settingsWith()} tiles={snapshot.tiles} />);
  const sections = [...container.querySelectorAll("[data-section]")];
  expect(sections.map((el) => el.getAttribute("data-section"))).toEqual(["weather", "aircraft", "lol", "mercedes"]);
  expect(screen.getAllByRole("heading", { level: 2 }).map((h) => h.textContent)).toEqual(["Météo", "Avions", "League of Legends", "Mercedes"]);
  const lastCard = [...container.querySelectorAll(".berth-set-body > .berth-group")].at(-1) as HTMLElement;
  expect(lastCard.compareDocumentPosition(sections[0] as Element) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  expect(container.querySelector("[data-target]")).toBeNull();
  rerender(<Widgets settings={settingsWith()} tiles={snapshot.tiles} section="aircraft" />);
  const targets = container.querySelectorAll("[data-target]");
  expect(targets).toHaveLength(1);
  expect(sections[1]?.contains(targets[0] ?? null)).toBe(true);
});

test("installed widgets are named on the desktop list, and follow it with their settings", () => {
  const tiles = [{ id: 9, kind: "countdown", size: "1x4", sizes: ["1x4"], canGrow: [], resizable: false } as never];
  const { container } = render(<Widgets settings={settingsWith()} tiles={tiles} external={snapshot.external} />);
  expect(within(container.querySelector(".berth-placed") as HTMLElement).getByRole("listitem").textContent).toBe("Compte à rebours1×4");
  expect([...container.querySelectorAll("[data-section]")].map((el) => el.getAttribute("data-section"))[0]).toBe("external:countdown");
  const installed = screen.getByText("Widgets installés").closest(".berth-group");
  const desktop = screen.getByText("Sur le bureau").closest(".berth-group");
  expect(desktop?.nextElementSibling).toBe(installed);
  expect(installed?.nextElementSibling?.getAttribute("data-section")).toBe("external:countdown");
});
