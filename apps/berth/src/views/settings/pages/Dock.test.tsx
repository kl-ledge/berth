// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { callsTo, invoke, settingsWith } from "../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

import { Dock } from "./Dock";

const flush = () => act(async () => void (await vi.advanceTimersByTimeAsync(0)));

/** Routes commands to canned answers; anything else resolves `undefined`. */
function answer(answers: Record<string, unknown>) {
  invoke.mockImplementation((name: string) => Promise.resolve(answers[name]));
}

beforeEach(() => {
  vi.useFakeTimers();
  invoke.mockReset();
  invoke.mockImplementation(() => Promise.resolve(undefined));
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

const size = () => screen.getByRole("slider", { name: "Taille" });
const gap = () => screen.getByRole("slider", { name: "Espacement" });
const magnify = () => screen.getByRole("switch", { name: "Loupe au survol" });

test("Dock page shows size, spacing and magnification from the snapshot", () => {
  render(<Dock settings={settingsWith({ dockPct: 120, dockGap: 8, dockMagnify: false })} />);
  expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Dock");
  expect(screen.getByText("Écrans, taille, espacement, loupe et gestionnaire de fichiers.")).toBeTruthy();
  expect([size().getAttribute("min"), size().getAttribute("max"), size().getAttribute("step")]).toEqual(["75", "150", "5"]);
  expect([gap().getAttribute("min"), gap().getAttribute("max")]).toEqual(["4", "24"]);
  expect(screen.getByText("120 %")).toBeTruthy();
  expect(screen.getByText("8 px")).toBeTruthy();
  expect(screen.getByText("Les icônes grossissent sous le pointeur.")).toBeTruthy();
  expect(magnify().getAttribute("aria-checked")).toBe("false");
});

test("committing a range sends set_dock_pct / set_dock_gap", async () => {
  render(<Dock settings={settingsWith({ dockPct: 100, dockGap: 12 })} />);
  fireEvent.change(size(), { target: { value: "130" } });
  fireEvent.change(gap(), { target: { value: "20" } });
  await act(async () => void (await vi.advanceTimersByTimeAsync(150)));
  expect(callsTo("set_dock_pct")).toEqual([{ pct: 130 }]);
  expect(callsTo("set_dock_gap")).toEqual([{ gap: 20 }]);
});

test("the magnification switch sends set_dock_magnify", () => {
  render(<Dock settings={settingsWith({ dockMagnify: true })} />);
  fireEvent.click(magnify());
  expect(callsTo("set_dock_magnify")).toEqual([{ on: false }]);
});

const TC = "C:\\tc\\TOTALCMD64.EXE";
const manager = () => screen.getByRole("combobox", { name: "Gestionnaire de fichiers" });
const program = () => screen.getByRole("textbox", { name: "Programme" }) as HTMLInputElement;

test("choosing Total Commander fills the detected program", async () => {
  answer({ detect_total_commander: TC, file_program_exists: true });
  render(<Dock settings={settingsWith({ fileManager: { kind: "explorer" } })} />);
  fireEvent.change(manager(), { target: { value: "totalCommander" } });
  await flush();
  expect(callsTo("set_file_manager")).toEqual([{ manager: { kind: "totalCommander", exe: TC } }]);
});

test("Total Commander not found leaves the program empty and Explorer stored", async () => {
  answer({ detect_total_commander: null });
  render(<Dock settings={settingsWith({ fileManager: { kind: "explorer" } })} />);
  fireEvent.change(manager(), { target: { value: "totalCommander" } });
  await flush();
  expect(callsTo("set_file_manager")).toEqual([]);
  expect(program().value).toBe("");
});

const HOLD = "C:\\h\\hold.exe";

test("choosing Hold fills the detected program", async () => {
  answer({ detect_hold: HOLD, file_program_exists: true });
  render(<Dock settings={settingsWith({ fileManager: { kind: "explorer" } })} />);
  fireEvent.change(manager(), { target: { value: "hold" } });
  await flush();
  expect(callsTo("set_file_manager")).toEqual([{ manager: { kind: "hold", exe: HOLD } }]);
  expect(callsTo("detect_total_commander")).toEqual([]);
});

test("Hold not found leaves the program empty and Explorer stored", async () => {
  answer({ detect_hold: null });
  render(<Dock settings={settingsWith({ fileManager: { kind: "explorer" } })} />);
  fireEvent.change(manager(), { target: { value: "hold" } });
  await flush();
  expect(callsTo("set_file_manager")).toEqual([]);
  expect(program().value).toBe("");
});

test("a stored Hold shows its program", async () => {
  answer({ file_program_exists: true });
  render(<Dock settings={settingsWith({ fileManager: { kind: "hold", exe: HOLD } })} />);
  await flush();
  expect(program().value).toBe(HOLD);
});

test("a late Hold detection is ignored once Total Commander is chosen", async () => {
  let resolveHold: (exe: string) => void = () => undefined;
  invoke.mockImplementation((name: string) => {
    if (name === "detect_hold") return new Promise((resolve) => (resolveHold = resolve));
    return Promise.resolve(name === "detect_total_commander" ? TC : undefined);
  });
  render(<Dock settings={settingsWith({ fileManager: { kind: "explorer" } })} />);
  fireEvent.change(manager(), { target: { value: "hold" } });
  fireEvent.change(manager(), { target: { value: "totalCommander" } });
  await flush();
  resolveHold(HOLD);
  await flush();
  expect(callsTo("set_file_manager")).toEqual([{ manager: { kind: "totalCommander", exe: TC } }]);
  expect(program().value).toBe(TC);
});

test("a custom manager is sent once its program is filled", async () => {
  answer({ file_program_exists: true });
  render(<Dock settings={settingsWith({ fileManager: { kind: "explorer" } })} />);
  fireEvent.change(manager(), { target: { value: "custom" } });
  await flush();
  expect(callsTo("set_file_manager")).toEqual([]);
  fireEvent.change(program(), { target: { value: "C:\\x\\fm.exe" } });
  fireEvent.blur(program());
  await flush();
  expect(callsTo("set_file_manager")).toEqual([
    { manager: { kind: "custom", name: "", exe: "C:\\x\\fm.exe", openArgs: '"{chemin}"', revealArgs: "" } },
  ]);
});

test("a missing program is flagged", async () => {
  answer({ file_program_exists: false });
  render(<Dock settings={settingsWith({ fileManager: { kind: "totalCommander", exe: TC } })} />);
  await flush();
  expect(screen.getByText("Programme introuvable")).toBeTruthy();
  expect(program().getAttribute("aria-describedby")).toBeTruthy();
});

test("the switch shows or hides the slot", () => {
  render(<Dock settings={settingsWith({ filesInDock: false })} />);
  fireEvent.click(screen.getByRole("switch", { name: "Afficher dans le dock" }));
  expect(callsTo("set_files_in_dock")).toEqual([{ on: true }]);
});

test("a late Total Commander detection is ignored once another manager is chosen", async () => {
  let resolveDetect: (exe: string) => void = () => undefined;
  invoke.mockImplementation((name: string) =>
    name === "detect_total_commander" ? new Promise((resolve) => (resolveDetect = resolve)) : Promise.resolve(undefined),
  );
  render(<Dock settings={settingsWith({ fileManager: { kind: "explorer" } })} />);
  fireEvent.change(manager(), { target: { value: "totalCommander" } });
  fireEvent.change(manager(), { target: { value: "explorer" } });
  await flush();
  resolveDetect(TC);
  await flush();
  expect(callsTo("set_file_manager")).toEqual([{ manager: { kind: "explorer" } }]);
});

test("Total Commander not found empties the program of a stored custom manager", async () => {
  answer({ detect_total_commander: null, file_program_exists: true });
  const opus = { kind: "custom", name: "Opus", exe: "C:\\x\\dopus.exe", openArgs: '"{chemin}"', revealArgs: "" } as const;
  render(<Dock settings={settingsWith({ fileManager: opus })} />);
  await flush();
  expect(program().value).toBe("C:\\x\\dopus.exe");
  fireEvent.change(manager(), { target: { value: "totalCommander" } });
  await flush();
  expect(program().value).toBe("");
  expect(callsTo("set_file_manager")).toEqual([]);
});

test("choosing File Explorer from Total Commander stores Explorer", async () => {
  answer({ file_program_exists: true });
  render(<Dock settings={settingsWith({ fileManager: { kind: "totalCommander", exe: TC } })} />);
  await flush();
  fireEvent.change(manager(), { target: { value: "explorer" } });
  await flush();
  expect(callsTo("set_file_manager")).toEqual([{ manager: { kind: "explorer" } }]);
});

test("the program is checked again when the settings window comes back", async () => {
  answer({ file_program_exists: true });
  render(<Dock settings={settingsWith({ fileManager: { kind: "totalCommander", exe: TC } })} />);
  await flush();
  expect(screen.queryByText("Programme introuvable")).toBeNull();
  answer({ file_program_exists: false });
  act(() => void window.dispatchEvent(new Event("focus")));
  await flush();
  expect(screen.getByText("Programme introuvable")).toBeTruthy();
  answer({ file_program_exists: true });
  act(() => void document.dispatchEvent(new Event("visibilitychange")));
  await flush();
  expect(screen.queryByText("Programme introuvable")).toBeNull();
  expect(callsTo("file_program_exists")).toEqual([{ path: TC }, { path: TC }, { path: TC }]);
});

const screensChoice = (name: string) => screen.getByRole("button", { name });

test("the screens choice shows the saved one and sends set_dock_screens", () => {
  render(<Dock settings={settingsWith({ dockScreens: "primary" })} />);
  expect(screen.getByRole("group", { name: "Écrans" })).toBeTruthy();
  expect(screensChoice("Écran principal").getAttribute("aria-pressed")).toBe("true");
  expect(screensChoice("Tous les écrans").getAttribute("aria-pressed")).toBe("false");
  fireEvent.click(screensChoice("Tous les écrans"));
  expect(callsTo("set_dock_screens")).toEqual([{ screens: "all" }]);
});

test("a dock on every screen shows « Tous les écrans » chosen", () => {
  render(<Dock settings={settingsWith({ dockScreens: "all" })} />);
  expect(screensChoice("Tous les écrans").getAttribute("aria-pressed")).toBe("true");
  expect(screensChoice("Écran principal").getAttribute("aria-pressed")).toBe("false");
});

test("the open apps choice shows with a dock on every screen and sends set_dock_apps", () => {
  render(<Dock settings={settingsWith({ dockScreens: "all", dockApps: "all" })} />);
  expect(screen.getByRole("group", { name: "Applications ouvertes" })).toBeTruthy();
  expect(screen.getByText("Le dock de l’écran principal les montre toujours toutes.")).toBeTruthy();
  expect(screensChoice("Toutes").getAttribute("aria-pressed")).toBe("true");
  fireEvent.click(screensChoice("Celles de l’écran"));
  expect(callsTo("set_dock_apps")).toEqual([{ apps: "screen" }]);
});

test("the open apps choice is hidden with one dock", () => {
  render(<Dock settings={settingsWith({ dockScreens: "primary", dockApps: "screen" })} />);
  expect(screen.queryByRole("group", { name: "Applications ouvertes" })).toBeNull();
});

const hideChoice = (name: string) => screen.getByRole("button", { name });

test("« Masquer le dock » shows the saved mode and sends set_dock_hide", () => {
  render(<Dock settings={settingsWith({ dockHide: "maximized" })} />);
  expect(screen.getByRole("group", { name: "Masquer le dock" })).toBeTruthy();
  expect(hideChoice("Fenêtre agrandie").getAttribute("aria-pressed")).toBe("true");
  expect(hideChoice("Fenêtre qui le touche").getAttribute("aria-pressed")).toBe("false");
  expect(hideChoice("Toujours").getAttribute("aria-pressed")).toBe("false");
  fireEvent.click(hideChoice("Fenêtre qui le touche"));
  fireEvent.click(hideChoice("Toujours"));
  expect(callsTo("set_dock_hide")).toEqual([{ mode: "touching" }, { mode: "always" }]);
});

test("a dock always hidden shows « Toujours » chosen", () => {
  render(<Dock settings={settingsWith({ dockHide: "always" })} />);
  expect(hideChoice("Toujours").getAttribute("aria-pressed")).toBe("true");
  expect(hideChoice("Fenêtre agrandie").getAttribute("aria-pressed")).toBe("false");
});
