// @vitest-environment jsdom
import { act, cleanup, fireEvent, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { DockHover, ReportStamp } from "../../lib/ipc";
import { renderDock, resetFake } from "./testing";

const invoke = vi.fn();

const { listened } = vi.hoisted(() => ({
  listened: new Map<string, (event: { payload: unknown }) => void>(),
}));

vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({
    listen: (event: string, handler: (event: { payload: unknown }) => void) => {
      listened.set(event, handler);
      return Promise.resolve(() => undefined);
    },
  }),
}));
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => undefined) }));

beforeEach(() => resetFake(invoke));
afterEach(cleanup);

const NOTEPAD = "exe:c:\\windows\\notepad.exe";
const EXPLORER = "exe:c:\\windows\\explorer.exe";

/** What the dock told Rust about the preview, oldest first. */
const previewCalls = () => invoke.mock.calls.filter((call) => ["dock_hover", "dock_dismiss_preview"].includes(call[0] as string));
const hovers = () => previewCalls().filter((call) => call[0] === "dock_hover");
const stampOf = (call: unknown[]) => (call[1] as { stamp: ReportStamp }).stamp;
/** A `dock_hover` call, whatever its stamp. */
const hoverCall = (hover: DockHover | null) => ["dock_hover", { hover, stamp: expect.anything() as unknown }];

/** Gives every slot of the shell a 100 px box from x = 100, so a button's centre is known. */
function layOut(shell: Element) {
  Array.from(shell.children).forEach((slot, index) => {
    const left = 100 + index * 100;
    (slot as HTMLElement).getBoundingClientRect = () => ({
      left,
      width: 100,
      top: 0,
      height: 58,
      right: left + 100,
      bottom: 58,
      x: left,
      y: 0,
      toJSON: () => ({}),
    });
  });
}

async function renderLaidOut() {
  const { container } = await renderDock();
  const shell = container.querySelector<HTMLElement>(".berth-dock-shell");
  if (!shell) throw new Error("no shell");
  layOut(shell);
  return {
    shell,
    notepad: screen.getByRole("button", { name: "Bloc-notes" }),
    explorer: screen.getByRole("button", { name: "Explorateur de fichiers" }),
  };
}

test("reports an app once while the pointer moves on it", async () => {
  const { shell, notepad } = await renderLaidOut();
  fireEvent.pointerMove(notepad, { clientX: 330 });
  fireEvent.pointerMove(notepad, { clientX: 340 });
  // Notepad is the third slot: x from 300 to 400.
  expect(hovers()).toEqual([hoverCall({ key: NOTEPAD, center: 350 })]);
  expect(shell).toBeTruthy();
});

test("reports null between icons and off the dock", async () => {
  const { shell, notepad } = await renderLaidOut();
  fireEvent.pointerMove(notepad, { clientX: 330 });
  fireEvent.pointerMove(screen.getByRole("button", { name: "Séparateur : cliquer pour le retirer" }), { clientX: 250 });
  fireEvent.pointerLeave(shell);
  expect(hovers()).toEqual([hoverCall({ key: NOTEPAD, center: 350 }), hoverCall(null)]);
});

test("sends no null for a pointer that was on no app", async () => {
  const { shell } = await renderLaidOut();
  fireEvent.pointerMove(screen.getByRole("button", { name: "Séparateur : cliquer pour le retirer" }), { clientX: 250 });
  fireEvent.pointerLeave(shell);
  expect(hovers()).toEqual([]);
});

test("moving straight from one app to another sends the second with no null between", async () => {
  const { explorer, notepad } = await renderLaidOut();
  fireEvent.pointerMove(explorer, { clientX: 150 });
  fireEvent.pointerMove(notepad, { clientX: 330 });
  expect(hovers()).toEqual([hoverCall({ key: EXPLORER, center: 150 }), hoverCall({ key: NOTEPAD, center: 350 })]);
});

test("any press on the dock dismisses the panel", async () => {
  await renderLaidOut();
  const notepad = screen.getByRole("button", { name: "Bloc-notes" });
  for (const button of [0, 1, 2]) fireEvent.mouseDown(notepad, { button });
  const dismissal = ["dock_dismiss_preview", { stamp: expect.anything() as unknown }];
  expect(previewCalls()).toEqual([dismissal, dismissal, dismissal]);
});

test("hovers and dismissals carry their document's session and one growing count", async () => {
  const { shell, notepad, explorer } = await renderLaidOut();
  fireEvent.pointerMove(explorer, { clientX: 150 });
  fireEvent.pointerMove(notepad, { clientX: 330 });
  fireEvent.mouseDown(notepad, { button: 0 });
  fireEvent.pointerLeave(shell);
  expect(previewCalls().map((call) => call[0])).toEqual(["dock_hover", "dock_hover", "dock_dismiss_preview", "dock_hover"]);
  const stamps = previewCalls().map(stampOf);
  expect(stamps[0]?.session).toMatch(/^[0-9a-f-]{36}$/);
  expect(new Set(stamps.map((stamp) => stamp.session)).size).toBe(1);
  const counts = stamps.map((stamp) => stamp.seq);
  expect(counts).toEqual([...new Set(counts)].sort((a, b) => a - b));
});

test("a click does not bring the panel back: the app that was pressed is not sent again", async () => {
  const { shell, notepad } = await renderLaidOut();
  fireEvent.pointerMove(notepad, { clientX: 330 });
  fireEvent.pointerDown(notepad, { button: 0, clientX: 330, pointerId: 1 });
  fireEvent.mouseDown(notepad, { button: 0 });
  fireEvent.pointerMove(notepad, { clientX: 331 });
  expect(hovers()).toHaveLength(1);
  // Once the pointer has left, the same app counts again.
  fireEvent.pointerLeave(shell);
  fireEvent.pointerMove(notepad, { clientX: 330 });
  expect(hovers().map((call) => (call[1] as { hover: unknown }).hover)).toEqual([{ key: NOTEPAD, center: 350 }, null, { key: NOTEPAD, center: 350 }]);
});

test("a drag reports nothing, and the next move after it reports the app", async () => {
  const { shell, notepad, explorer } = await renderLaidOut();
  fireEvent.pointerMove(notepad, { clientX: 330 });
  expect(hovers()).toHaveLength(1);
  fireEvent.pointerDown(notepad, { button: 0, buttons: 1, clientX: 330, clientY: 10, pointerId: 1 });
  shell.setPointerCapture = vi.fn();
  shell.hasPointerCapture = () => false;
  fireEvent.pointerMove(notepad, { buttons: 1, clientX: 360, clientY: 10, pointerId: 1 });
  fireEvent.pointerMove(explorer, { buttons: 1, clientX: 150, clientY: 10, pointerId: 1 });
  fireEvent.pointerLeave(shell);
  expect(hovers()).toHaveLength(1);
  fireEvent.pointerUp(shell, { clientX: 150, pointerId: 1 });
  fireEvent.pointerMove(explorer, { clientX: 150 });
  expect(hovers().at(-1)).toEqual(hoverCall({ key: EXPLORER, center: 150 }));
  expect(hovers()).toHaveLength(2);
});

test("the name hides while the panel is open", async () => {
  await renderDock();
  const notepad = screen.getByRole("button", { name: "Bloc-notes" });
  expect(notepad.querySelector(".tip")).not.toBeNull();
  act(() => listened.get("dock-preview")?.({ payload: true }));
  expect(notepad.querySelector(".tip")).toBeNull();
  act(() => listened.get("dock-preview")?.({ payload: false }));
  expect(notepad.querySelector(".tip")).not.toBeNull();
});
