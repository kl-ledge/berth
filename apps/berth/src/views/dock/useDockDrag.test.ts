// @vitest-environment jsdom
import { act, cleanup, fireEvent, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";
import { fake, renderDock, resetFake, sentBy } from "./testing";

const invoke = vi.fn();
/** Publishes a snapshot as the core would; set once the dock listens. */
let publish: ((event: { payload: unknown }) => void) | null = null;

vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({ listen: () => Promise.resolve(() => undefined) }),
}));
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (_name: string, handler: (event: { payload: unknown }) => void) => {
    publish = handler;
    return Promise.resolve(() => undefined);
  },
}));

// jsdom has no pointer capture.
Element.prototype.setPointerCapture = () => undefined;
Element.prototype.releasePointerCapture = () => undefined;
Element.prototype.hasPointerCapture = () => true;

beforeEach(() => resetFake(invoke));
afterEach(cleanup);

const sent = () => sentBy(invoke).filter((call) => call[0] !== "close_menu");
const EXPLORER = "exe:c:\\windows\\explorer.exe";
const NOTEPAD = "exe:c:\\windows\\notepad.exe";
const TERMINAL = "aumid:microsoft.windowsterminal_8wekyb3d8bbwe!app";

/**
 * The fixture's dock at rest, 32 px icons 12 px apart after 16 px of padding, its shell
 * 100 px from the window's left: Explorer and its separator from 16 (centre 32), Notepad
 * from 81 (centre 97), the automatic separator 125 to 134, Terminal from 146 (centre 162).
 */
async function dock() {
  const { container } = await renderDock();
  const shell = container.querySelector<HTMLElement>(".berth-dock-shell");
  if (!shell) throw new Error("no shell");
  shell.getBoundingClientRect = () => ({ left: 100, width: 194, top: 0, height: 58, right: 294, bottom: 58, x: 100, y: 0, toJSON: () => ({}) });
  const slots: [number, number][] = [
    [116, 32],
    [160, 9],
    [181, 32],
    [225, 9],
    [246, 32],
  ];
  Array.from(shell.children).forEach((slot, index) => {
    const [left, width] = slots[index] ?? [0, 0];
    (slot as HTMLElement).getBoundingClientRect = () => ({
      left,
      width,
      top: 0,
      height: 32,
      right: left + width,
      bottom: 32,
      x: left,
      y: 0,
      toJSON: () => ({}),
    });
  });
  const button = (name: string) => screen.getByRole("button", { name });
  return {
    shell,
    explorer: button("Explorateur de fichiers"),
    separator: button("Séparateur : cliquer pour le retirer"),
    notepad: button("Bloc-notes"),
    terminal: button("Terminal"),
  };
}

/** Presses the left button on `button` at `x` (in window px), then moves to each of `to`. */
function drag(button: HTMLElement, x: number, ...to: number[]) {
  fireEvent.pointerDown(button, { button: 0, pointerId: 1, clientX: x, clientY: 30 });
  for (const at of to) fireEvent.pointerMove(button, { pointerId: 1, buttons: 1, clientX: at, clientY: 30 });
}

test("a move under 4 px is a click", async () => {
  const { notepad } = await dock();
  drag(notepad, 197, 200);
  expect(notepad.dataset.dragging).toBeUndefined();
  fireEvent.pointerUp(notepad, { button: 0, pointerId: 1, clientX: 200, clientY: 30 });
  fireEvent.click(notepad);
  expect(sent()).toEqual([["dock_click", { key: NOTEPAD, newInstance: false, monitor: null }]]);
});

test("dragging past a neighbour opens the slot before or after it", async () => {
  const { shell, explorer, separator, notepad } = await dock();
  fireEvent.pointerMove(shell, { clientX: 197 });
  expect(notepad.style.width).toBe("52px");
  // Not yet past Explorer's centre (132): nothing moves aside.
  drag(notepad, 197, 140);
  expect(notepad.dataset.dragging).toBe("true");
  // The magnifier rests during the gesture.
  expect(notepad.style.width).toBe("32px");
  expect(explorer.style.transform).toBe("");
  expect(notepad.style.transform).toBe("translateX(-57px)");
  // Past it: Explorer and its separator make room, by Notepad's width and a gap.
  fireEvent.pointerMove(notepad, { pointerId: 1, buttons: 1, clientX: 125, clientY: 30 });
  expect(explorer.style.transform).toBe("translateX(44px)");
  expect(separator.style.transform).toBe("translateX(44px)");
  expect(notepad.style.transform).toBe("translateX(-72px)");
  // Leaving the shell mid-gesture keeps the gesture going.
  fireEvent.pointerLeave(shell);
  // Back after it: the slot closes.
  fireEvent.pointerMove(notepad, { pointerId: 1, buttons: 1, clientX: 150, clientY: 30 });
  expect(explorer.style.transform).toBe("");
});

test("dropping sends dock_move with the slot among pinned apps", async () => {
  const { explorer, terminal } = await dock();
  // Terminal, running, dropped between Explorer and Notepad: pinned at rank 1.
  drag(terminal, 262, 200, 160);
  fireEvent.pointerUp(terminal, { button: 0, pointerId: 1, clientX: 160, clientY: 30 });
  // The release would click the icon: the gesture eats that click.
  fireEvent.click(terminal);
  expect(terminal.dataset.dragging).toBeUndefined();
  // Explorer taken past Notepad: rank 1 once it is out.
  drag(explorer, 132, 220);
  fireEvent.pointerUp(explorer, { button: 0, pointerId: 1, clientX: 220, clientY: 30 });
  // Terminal dropped among the running apps again: nothing to send.
  drag(terminal, 262, 250);
  fireEvent.pointerUp(terminal, { button: 0, pointerId: 1, clientX: 250, clientY: 30 });
  expect(sent()).toEqual([
    ["dock_move", { key: TERMINAL, to: 1 }],
    ["dock_move", { key: EXPLORER, to: 1 }],
  ]);
});

test("Escape cancels and sends nothing", async () => {
  const { explorer, notepad } = await dock();
  drag(notepad, 197, 125);
  expect(explorer.style.transform).toBe("translateX(44px)");
  fireEvent.keyDown(window, { key: "Escape" });
  expect(notepad.dataset.dragging).toBeUndefined();
  expect(explorer.style.transform).toBe("");
  fireEvent.pointerUp(notepad, { button: 0, pointerId: 1, clientX: 125, clientY: 30 });
  fireEvent.click(notepad);
  // The pointer lost on the way cancels too.
  drag(notepad, 197, 125);
  fireEvent.pointerCancel(notepad, { pointerId: 1 });
  expect(explorer.style.transform).toBe("");
  expect(sent()).toEqual([]);
});

test("Alt+ArrowLeft moves the focused pinned app one rank", async () => {
  const { explorer, notepad, terminal } = await dock();
  notepad.focus();
  fireEvent.keyDown(notepad, { key: "ArrowLeft", altKey: true });
  expect(document.activeElement).toBe(notepad);
  // Already first, already last pinned: nowhere to go.
  fireEvent.keyDown(explorer, { key: "ArrowLeft", altKey: true });
  fireEvent.keyDown(notepad, { key: "ArrowRight", altKey: true });
  fireEvent.keyDown(explorer, { key: "ArrowRight", altKey: true });
  // A running app crosses the separator: pinned last.
  fireEvent.keyDown(terminal, { key: "ArrowLeft", altKey: true });
  fireEvent.keyDown(terminal, { key: "ArrowRight", altKey: true });
  expect(sent()).toEqual([
    ["dock_move", { key: NOTEPAD, to: 0 }],
    ["dock_move", { key: EXPLORER, to: 1 }],
    ["dock_move", { key: TERMINAL, to: 2 }],
  ]);
});

test("a press whose release went elsewhere ends at the next move without the button", async () => {
  const { notepad } = await dock();
  fireEvent.pointerDown(notepad, { button: 0, pointerId: 1, clientX: 197, clientY: 30 });
  // Released outside the shell: the next move comes with no button held.
  fireEvent.pointerMove(notepad, { pointerId: 1, buttons: 0, clientX: 150, clientY: 30 });
  expect(notepad.dataset.dragging).toBeUndefined();
  fireEvent.pointerMove(notepad, { pointerId: 1, buttons: 1, clientX: 120, clientY: 30 });
  expect(notepad.dataset.dragging).toBeUndefined();
  fireEvent.pointerUp(notepad, { button: 0, pointerId: 1, clientX: 120, clientY: 30 });
  fireEvent.click(notepad);
  expect(sent()).toEqual([["dock_click", { key: NOTEPAD, newInstance: false, monitor: null }]]);
});

test("Alt+ArrowRight keeps the focus on the app once the dock is reordered", async () => {
  const { explorer } = await dock();
  explorer.focus();
  fireEvent.keyDown(explorer, { key: "ArrowRight", altKey: true });
  expect(sent()).toEqual([["dock_move", { key: EXPLORER, to: 1 }]]);
  // The core's answer: Notepad first, then Explorer with its separator.
  const [first, separator, second, ...rest] = fake.dock.items;
  // Chromium blurs a focused node that React moves right (insertBefore); jsdom does not.
  explorer.blur();
  act(() => publish?.({ payload: { ...fixture, dock: { ...fake.dock, items: [second, first, separator, ...rest] } } }));
  expect(screen.getAllByRole("button").map((button) => button.getAttribute("aria-label"))[1]).toBe("Explorateur de fichiers");
  expect(document.activeElement).toBe(screen.getByRole("button", { name: "Explorateur de fichiers" }));
});

test("a right click during a drag opens no menu", async () => {
  const { notepad } = await dock();
  drag(notepad, 197, 125);
  fireEvent.contextMenu(notepad);
  expect(sent()).toEqual([]);
});

test("the pending UAC prompt cannot be dragged", async () => {
  fake.dock = {
    ...fake.dock,
    items: fake.dock.items.map((item) => (item.kind === "app" && item.key === TERMINAL ? { ...item, prompt: true, attention: true } : item)),
  };
  const { terminal } = await dock();
  drag(terminal, 262, 200, 160);
  expect(terminal.dataset.dragging).toBeUndefined();
  fireEvent.pointerUp(terminal, { button: 0, pointerId: 1, clientX: 160, clientY: 30 });
  expect(sent()).toEqual([]);
});
