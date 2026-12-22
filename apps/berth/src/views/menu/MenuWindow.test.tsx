// @vitest-environment jsdom
import { act, cleanup, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";
import type { DockItemView } from "../../lib/snapshot";

type Handler = (event: { payload: unknown }) => void;
const handlers = new Map<string, Handler>();
/** Resolves when the mocked `listen` of menu openings registers; a test replaces it to hold it back. */
let listenGate: Promise<void> = Promise.resolve();
/** Resolves when the mocked `listen` of Rust's popup events registers. */
let popupGate: Promise<void> = Promise.resolve();
const invoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, h: Handler) => {
    handlers.set(name, h);
    const stop = () => undefined;
    if (name === "berth://menu") return listenGate.then(() => stop);
    return name.startsWith("berth://popup-") ? popupGate.then(() => stop) : Promise.resolve(stop);
  },
}));

vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({ listen: () => Promise.resolve(() => undefined) }),
}));

import { MenuWindow } from "./MenuWindow";

beforeEach(() => {
  handlers.clear();
  listenGate = Promise.resolve();
  popupGate = Promise.resolve();
  invoke.mockReset();
  invoke.mockImplementation((name: string) => {
    if (name === "get_snapshot") return Promise.resolve(fixture);
    return Promise.resolve(name === "dock_windows" ? [] : undefined);
  });
});

afterEach(cleanup);

const showCalls = () => invoke.mock.calls.filter((call) => call[0] === "show_menu");
const shows = () => showCalls().length;
/** The targets the view asked to be shown for, in order. */
const shownTargets = () => showCalls().map((call) => (call[1] as { target: unknown }).target);
const tile = (id: number) => ({ kind: "tile", id }) as const;
const TERMINAL = "aumid:microsoft.windowsterminal_8wekyb3d8bbwe!app";
const NOTEPAD = "exe:c:\\windows\\notepad.exe";

test("shows itself once the tile of its URL is drawn", async () => {
  render(<MenuWindow target={tile(3)} />);
  await waitFor(() => expect(shows()).toBe(1));
  // jsdom lays nothing out: the card measures 0 × 0 here, its real size in the webview.
  expect(showCalls()[0]).toEqual(["show_menu", { target: tile(3), card: { width: 0, height: 0 } }]);
  expect(screen.getByRole("menuitemradio", { name: "2×1" }).getAttribute("aria-checked")).toBe("true");
});

test("asks to be shown only once it listens for openings", async () => {
  let ready: () => void = () => undefined;
  listenGate = new Promise<void>((resolve) => (ready = resolve));
  render(<MenuWindow target={tile(3)} />);
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("get_snapshot"));
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(shows()).toBe(0);
  await act(async () => ready());
  await waitFor(() => expect(shows()).toBe(1));
});

test("an opening lost during the first load is answered by Rust's re-emit, then shown", async () => {
  // Rust had a second right-click (tile 1) while the view still loaded tile 3: it answers
  // show_menu(3) by sending the pending id again instead of showing.
  invoke.mockImplementation((name: string, args?: { target: { id?: number } }) => {
    if (name === "get_snapshot") return Promise.resolve(fixture);
    if (name === "show_menu" && args?.target.id === 3) {
      setTimeout(() => act(() => handlers.get("berth://menu")?.({ payload: tile(1) })), 0);
    }
    return Promise.resolve(undefined);
  });
  render(<MenuWindow target={tile(3)} />);
  await waitFor(() => expect(shownTargets()).toEqual([tile(3), tile(1)]));
  expect(screen.getByRole("menuitemradio", { name: "1×1" }).getAttribute("aria-checked")).toBe("true");
});

test("an opening for another tile redraws before showing again", async () => {
  render(<MenuWindow target={tile(3)} />);
  await waitFor(() => expect(shows()).toBe(1));
  invoke.mockClear();
  const checkedWhenShown: (string | null)[] = [];
  invoke.mockImplementation((name: string) => {
    if (name === "show_menu") {
      checkedWhenShown.push(screen.getByRole("menuitemradio", { name: "1×1" }).getAttribute("aria-checked"));
    }
    return Promise.resolve(undefined);
  });
  act(() => handlers.get("berth://menu")?.({ payload: tile(1) }));
  // Tile 1 is small: the menu already says so when it is shown.
  await waitFor(() => expect(checkedWhenShown).toEqual(["true"]));
});

test("opening the same tile again shows it again", async () => {
  render(<MenuWindow target={tile(3)} />);
  await waitFor(() => expect(shows()).toBe(1));
  act(() => handlers.get("berth://menu")?.({ payload: tile(3) }));
  await waitFor(() => expect(shows()).toBe(2));
});

test("the tile menu draws its header, sizes and rows", async () => {
  render(<MenuWindow target={tile(1)} />);
  await screen.findByRole("menu", { name: "Menu du widget" });
  expect(screen.getByText("Horloge")).toBeTruthy();
  expect(screen.getByText("Heure de ce PC")).toBeTruthy();
  expect(screen.getByRole("group", { name: "Taille" })).toBeTruthy();
  expect(screen.getAllByRole("menuitem").map((row) => row.textContent)).toEqual(["Dupliquer", "Ajouter un widget…", "Retirer ce widget"]);
  expect(screen.getAllByRole("menuitemcheckbox")).toHaveLength(1);
});

test("a malformed opening event is ignored", async () => {
  render(<MenuWindow target={tile(3)} />);
  await waitFor(() => expect(shows()).toBe(1));
  act(() => handlers.get("berth://menu")?.({ payload: 1 }));
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(shows()).toBe(1);
});

test("a dock app's menu is shown once its windows are listed", async () => {
  let list: (windows: unknown) => void = () => undefined;
  invoke.mockImplementation((name: string) => {
    if (name === "get_snapshot") return Promise.resolve(fixture);
    if (name === "dock_windows") return new Promise((resolve) => (list = resolve));
    return Promise.resolve(undefined);
  });
  render(<MenuWindow target={{ kind: "dockApp", key: TERMINAL, monitor: null }} />);
  await screen.findByRole("menu", { name: "Terminal" });
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(shows()).toBe(0);
  await act(async () => list([{ id: 5, title: "PowerShell", current: true }]));
  await waitFor(() => expect(shownTargets()).toEqual([{ kind: "dockApp", key: TERMINAL, monitor: null }]));
  expect(screen.getByRole("menuitemradio", { name: "PowerShell" })).toBeTruthy();
});

test("an opening on another dock app redraws, then shows again", async () => {
  render(<MenuWindow target={{ kind: "dockApp", key: TERMINAL, monitor: null }} />);
  await waitFor(() => expect(shows()).toBe(1));
  act(() => handlers.get("berth://menu")?.({ payload: { kind: "dockApp", key: NOTEPAD, monitor: null } }));
  await waitFor(() => expect(shows()).toBe(2));
  expect(screen.getByRole("menu", { name: "Bloc-notes" })).toBeTruthy();
  act(() => handlers.get("berth://menu")?.({ payload: { kind: "dockBackground" } }));
  await waitFor(() => expect(shows()).toBe(3));
  expect(shownTargets()[2]).toEqual({ kind: "dockBackground" });
  expect(screen.getByRole("menuitem", { name: "Réglages du dock…" })).toBeTruthy();
});

test("a secondary dock's menu follows its own list, and is shown for its screen", async () => {
  // Terminal, unpinned, is on the primary screen; Notepad, pinned, is open there only.
  const items = (fixture.dock.items as DockItemView[]).map((item) =>
    item.kind === "app" && item.key === NOTEPAD ? { ...item, running: true } : item,
  );
  const own = (fixture.dock.items as DockItemView[]).filter((item) => item.kind !== "app" || item.key !== TERMINAL);
  const dock = { ...fixture.dock, items, screens: [{ monitor: "B", items: own }] };
  invoke.mockImplementation((name: string) => {
    if (name === "get_snapshot") return Promise.resolve({ ...fixture, dock });
    return Promise.resolve(name === "dock_windows" ? [{ id: 5, title: "notes.txt", current: false }] : undefined);
  });
  const target = { kind: "dockApp", key: NOTEPAD, monitor: "B" } as const;
  render(<MenuWindow target={target} />);
  await waitFor(() => expect(shownTargets()).toEqual([target]));
  expect(invoke).toHaveBeenCalledWith("dock_windows", { key: NOTEPAD, monitor: "B" });
  expect(screen.getByRole("menuitemradio", { name: "notes.txt" })).toBeTruthy();
  expect(screen.queryByRole("menuitem", { name: "Fermer" })).toBeNull();

  // An app that left this screen's list draws nothing; the next opening is shown.
  act(() => handlers.get("berth://menu")?.({ payload: { kind: "dockApp", key: TERMINAL, monitor: "B" } }));
  expect(screen.queryByRole("menu")).toBeNull();
  act(() => handlers.get("berth://menu")?.({ payload: target }));
  await waitFor(() => expect(shownTargets()).toEqual([target, target]));
});

/** The element the stylesheet animates the card from: the frame around it. */
const frameEl = () => document.querySelector<HTMLElement>("[data-popup-phase]");

test("a tile menu pops and a dock menu rises", async () => {
  render(<MenuWindow target={tile(3)} />);
  await waitFor(() => expect(shows()).toBe(1));
  expect(frameEl()?.dataset.popupFrom).toBe("pop");
  expect(frameEl()?.firstElementChild?.classList.contains("berth-menu")).toBe(true);
  act(() => handlers.get("berth://menu")?.({ payload: { kind: "dockApp", key: TERMINAL, monitor: null } }));
  await waitFor(() => expect(shows()).toBe(2));
  expect(frameEl()?.dataset.popupFrom).toBe("rise");
  act(() => handlers.get("berth://menu")?.({ payload: { kind: "dockBackground" } }));
  await waitFor(() => expect(shows()).toBe(3));
  expect(frameEl()?.dataset.popupFrom).toBe("rise");
});

/** Records the frame's phase each time the view asks to be shown. */
function recordPhaseAtShow(): (string | undefined)[] {
  const phases: (string | undefined)[] = [];
  invoke.mockImplementation((name: string) => {
    if (name === "get_snapshot") return Promise.resolve(fixture);
    if (name === "show_menu") phases.push(frameEl()?.dataset.popupPhase);
    return Promise.resolve(name === "dock_windows" ? [] : undefined);
  });
  return phases;
}

test("the card is measured in the before phase and enters when shown", async () => {
  const phases = recordPhaseAtShow();
  render(<MenuWindow target={tile(3)} />);
  await waitFor(() => expect(phases).toEqual(["before"]));
  act(() => handlers.get("berth://popup-shown")?.({ payload: { x: 10, y: 4 } }));
  expect(frameEl()?.dataset.popupPhase).toBe("in");
});

test("a new target is measured again before it enters", async () => {
  const phases = recordPhaseAtShow();
  render(<MenuWindow target={tile(3)} />);
  await waitFor(() => expect(phases).toHaveLength(1));
  act(() => handlers.get("berth://popup-shown")?.({ payload: { x: 10, y: 4 } }));
  expect(frameEl()?.dataset.popupPhase).toBe("in");
  act(() => handlers.get("berth://menu")?.({ payload: tile(1) }));
  await waitFor(() => expect(phases).toEqual(["before", "before"]));
});

test("asks to be shown only once it listens for Rust's shown and out events too", async () => {
  let ready: () => void = () => undefined;
  popupGate = new Promise<void>((resolve) => (ready = resolve));
  render(<MenuWindow target={tile(3)} />);
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("get_snapshot"));
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(shows()).toBe(0);
  await act(async () => ready());
  await waitFor(() => expect(shows()).toBe(1));
});

test("a card already in is not measured again while it stays", async () => {
  render(<MenuWindow target={tile(3)} />);
  await waitFor(() => expect(shows()).toBe(1));
  act(() => handlers.get("berth://popup-shown")?.({ payload: { x: 10, y: 4 } }));
  // The tile goes and comes back while its menu is up: the scaled card is not measured.
  act(() => handlers.get("berth://snapshot")?.({ payload: { ...fixture, tiles: [] } }));
  act(() => handlers.get("berth://snapshot")?.({ payload: fixture }));
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(screen.getByRole("menu", { name: "Menu du widget" })).toBeTruthy();
  expect(shows()).toBe(1);
});
