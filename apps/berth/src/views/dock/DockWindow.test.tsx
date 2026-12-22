// @vitest-environment jsdom
import { act, cleanup, createEvent, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { fake, ICON, renderDock, resetFake, sentBy } from "./testing";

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
afterEach(() => {
  cleanup();
  window.history.replaceState(null, "", "/");
});

const sent = () => sentBy(invoke);
const EXPLORER = "exe:c:\\windows\\explorer.exe";
const NOTEPAD = "exe:c:\\windows\\notepad.exe";

/** The text of the elements `button` points at with `aria-describedby`. */
function description(button: HTMLElement): string {
  return (button.getAttribute("aria-describedby") ?? "")
    .split(" ")
    .filter(Boolean)
    .map((id) => document.getElementById(id)?.textContent ?? "")
    .join(" ");
}

test("renders pinned, the auto separator, then running apps", async () => {
  await renderDock();
  const toolbar = screen.getByRole("toolbar", { name: "Dock" });
  const shell = toolbar.querySelector(".berth-dock-shell");
  if (!shell) throw new Error("no shell");
  const slots = Array.from(shell.children).map((slot) =>
    slot.tagName === "BUTTON" ? (slot.getAttribute("aria-label") ?? "") : `${slot.tagName}:${slot.getAttribute("aria-hidden")}`,
  );
  expect(slots).toEqual(["Explorateur de fichiers", "Séparateur : cliquer pour le retirer", "Bloc-notes", "SPAN:true", "Terminal"]);
  // The name only: the state is a description.
  for (const name of ["Explorateur de fichiers", "Bloc-notes", "Terminal"]) {
    expect(screen.getByRole("button", { name }).getAttribute("aria-label")).not.toMatch(/ouverte|active/);
  }
  // Terminal has an icon; the others show their initial until theirs comes.
  await waitFor(() => expect(toolbar.querySelector(`img[src="${ICON}"]`)).not.toBeNull());
  expect(invoke).toHaveBeenCalledWith("dock_icon", { id: "icon-terminal" });
  expect(screen.getByRole("button", { name: "Bloc-notes" }).querySelector(".dk-initial")?.textContent).toBe("B");
  expect(screen.getByRole("button", { name: "Terminal" }).querySelector(".dk-initial")).toBeNull();
});

test("active app has the coral mark, running ones a dot", async () => {
  fake.dock = {
    ...fake.dock,
    items: fake.dock.items.map((item) => (item.kind === "app" && item.key === NOTEPAD ? { ...item, running: true } : item)),
  };
  await renderDock();
  const terminal = screen.getByRole("button", { name: "Terminal" });
  const notepad = screen.getByRole("button", { name: "Bloc-notes" });
  const explorer = screen.getByRole("button", { name: "Explorateur de fichiers" });
  expect(terminal.dataset.on).toBe("true");
  expect(terminal.querySelector(".dot")).not.toBeNull();
  expect(description(terminal)).toBe("au premier plan");
  expect(notepad.dataset.on).toBe("false");
  expect(notepad.querySelector(".dot")).not.toBeNull();
  expect(description(notepad)).toBe("ouverte");
  expect(explorer.querySelector(".dot")).toBeNull();
  expect(explorer.hasAttribute("aria-describedby")).toBe(false);
});

test("an app asking for attention wears the badge", async () => {
  fake.dock = {
    ...fake.dock,
    items: fake.dock.items.map((item) => (item.kind === "app" && item.key === NOTEPAD ? { ...item, running: true, attention: true } : item)),
  };
  await renderDock();
  const notepad = screen.getByRole("button", { name: "Bloc-notes" });
  const terminal = screen.getByRole("button", { name: "Terminal" });
  expect(notepad.querySelector(".badge")?.getAttribute("aria-hidden")).toBe("true");
  expect(description(notepad)).toBe("ouverte demande votre attention");
  expect(terminal.querySelector(".badge")).toBeNull();
  expect(description(terminal)).toBe("au premier plan");
});

test("click sends dock_click; shift-click asks a new instance", async () => {
  await renderDock();
  const notepad = screen.getByRole("button", { name: "Bloc-notes" });
  fireEvent.click(notepad);
  fireEvent.click(notepad, { shiftKey: true });
  fireEvent(notepad, new MouseEvent("auxclick", { bubbles: true, button: 1 }));
  // A right click opens the menu: no click.
  fireEvent(notepad, new MouseEvent("auxclick", { bubbles: true, button: 2 }));
  expect(sent()).toEqual([
    ["dock_click", { key: NOTEPAD, newInstance: false, monitor: null }],
    ["dock_click", { key: NOTEPAD, newInstance: true, monitor: null }],
    ["dock_click", { key: NOTEPAD, newInstance: true, monitor: null }],
  ]);
});

test("arrow keys move the focus along the toolbar", async () => {
  await renderDock();
  const explorer = screen.getByRole("button", { name: "Explorateur de fichiers" });
  const separator = screen.getByRole("button", { name: "Séparateur : cliquer pour le retirer" });
  const notepad = screen.getByRole("button", { name: "Bloc-notes" });
  const terminal = screen.getByRole("button", { name: "Terminal" });
  // One Tab stop: the first item.
  expect([explorer, separator, notepad, terminal].map((b) => b.tabIndex)).toEqual([0, -1, -1, -1]);
  explorer.focus();
  fireEvent.keyDown(explorer, { key: "ArrowRight" });
  expect(document.activeElement).toBe(separator);
  fireEvent.keyDown(separator, { key: "ArrowRight" });
  expect(document.activeElement).toBe(notepad);
  expect(notepad.tabIndex).toBe(0);
  expect(explorer.tabIndex).toBe(-1);
  fireEvent.keyDown(notepad, { key: "End" });
  expect(document.activeElement).toBe(terminal);
  fireEvent.keyDown(terminal, { key: "ArrowRight" });
  expect(document.activeElement).toBe(explorer);
  fireEvent.keyDown(explorer, { key: "ArrowLeft" });
  expect(document.activeElement).toBe(terminal);
  fireEvent.keyDown(terminal, { key: "Home" });
  expect(document.activeElement).toBe(explorer);
  expect(sent()).toEqual([]);
});

test("a removable separator removes itself on click", async () => {
  await renderDock();
  const separator = screen.getByRole("button", { name: "Séparateur : cliquer pour le retirer" });
  // The label says it all: no tooltip repeating it as a description.
  expect(separator.hasAttribute("title")).toBe(false);
  fireEvent.click(separator);
  expect(sent()).toEqual([["dock_separator", { key: EXPLORER, on: false }]]);
});

test("hovering the shell magnifies, leaving puts it back, and neither tells Rust", async () => {
  const { container } = await renderDock();
  const shell = container.querySelector<HTMLElement>(".berth-dock-shell");
  if (!shell) throw new Error("no shell");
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
  const terminal = screen.getByRole("button", { name: "Terminal" });
  expect(terminal.style.width).toBe("32px");
  fireEvent.pointerEnter(shell);
  // Five slots of 100 px from x = 100: x = 550 is rank 4.5, Terminal's centre.
  fireEvent.pointerMove(shell, { clientX: 550 });
  expect(terminal.style.width).toBe("52px");
  fireEvent.pointerLeave(shell);
  expect(terminal.style.width).toBe("32px");
  // The window no longer moves on hover: Rust follows the cursor itself (ADR 0007).
  expect(sent()).toEqual([]);
});

test("a right click on an app opens its menu; on the shell, the dock's", async () => {
  const { container } = await renderDock();
  const notepad = screen.getByRole("button", { name: "Bloc-notes" });
  const event = createEvent.contextMenu(notepad);
  fireEvent(notepad, event);
  expect(event.defaultPrevented).toBe(true);
  const shell = container.querySelector(".berth-dock-shell");
  if (!shell) throw new Error("no shell");
  fireEvent.contextMenu(shell);
  // Around the shell the window is transparent: no menu.
  const outside = createEvent.contextMenu(container.querySelector(".berth-dock") as Element);
  fireEvent(container.querySelector(".berth-dock") as Element, outside);
  expect(outside.defaultPrevented).toBe(true);
  // A separator belongs to the shell.
  fireEvent.contextMenu(screen.getByRole("button", { name: "Séparateur : cliquer pour le retirer" }));
  // On the icon's image, inside the app's button.
  const terminal = screen.getByRole("button", { name: "Terminal" });
  const image = await waitFor(() => {
    const found = terminal.querySelector("img");
    if (!found) throw new Error("no icon yet");
    return found;
  });
  fireEvent.contextMenu(image);
  expect(sent()).toEqual([
    ["open_menu", { target: { kind: "dockApp", key: NOTEPAD, monitor: null } }],
    ["open_menu", { target: { kind: "dockBackground" } }],
    ["open_menu", { target: { kind: "dockBackground" } }],
    ["open_menu", { target: { kind: "dockApp", key: "aumid:microsoft.windowsterminal_8wekyb3d8bbwe!app", monitor: null } }],
  ]);
});

test("the name pill is hidden while the dock menu is open", async () => {
  await renderDock();
  const notepad = screen.getByRole("button", { name: "Bloc-notes" });
  expect(notepad.querySelector(".tip")).not.toBeNull();
  act(() => listened.get("dock-menu")?.({ payload: true }));
  expect(notepad.querySelector(".tip")).toBeNull();
  act(() => listened.get("dock-menu")?.({ payload: false }));
  expect(notepad.querySelector(".tip")).not.toBeNull();
});

test("a left press on the dock closes an open menu; a right one leaves it to the next", async () => {
  await renderDock();
  const notepad = screen.getByRole("button", { name: "Bloc-notes" });
  fireEvent.mouseDown(notepad, { button: 0 });
  fireEvent.mouseDown(notepad, { button: 2 });
  expect(sent()).toEqual([["close_menu"]]);
});

test("a dock with its own list shows it, and acts for its screen", async () => {
  window.history.replaceState(null, "", "/?view=dock&monitor=B");
  const own = fake.dock.items.filter((item) => item.kind === "app" && item.key === NOTEPAD);
  fake.dock = { ...fake.dock, screens: [{ monitor: "B", items: own }] };
  await renderDock();
  const notepad = screen.getByRole("button", { name: "Bloc-notes" });
  expect(screen.getAllByRole("button")).toEqual([notepad]);
  fireEvent.click(notepad);
  fireEvent.contextMenu(notepad);
  expect(sent()).toEqual([
    ["dock_click", { key: NOTEPAD, newInstance: false, monitor: "B" }],
    ["open_menu", { target: { kind: "dockApp", key: NOTEPAD, monitor: "B" } }],
  ]);
});

test("Alt+arrow on a dock with its own list ranks the app among the common pins", async () => {
  window.history.replaceState(null, "", "/?view=dock&monitor=B");
  const { items } = fake.dock;
  const terminal = items.find((item) => item.kind === "app" && !item.pinned);
  if (terminal?.kind !== "app") throw new Error("no running app in the fixture");
  const CODE = "exe:c:\\code.exe";
  const code = { ...terminal, key: CODE, name: "Code" };
  // Terminal is open on another screen: Code takes its place in this dock's list.
  const own = items.map((item) => (item === terminal ? code : item));
  fake.dock = { ...fake.dock, items: [...items, code], screens: [{ monitor: "B", items: own }] };
  await renderDock();
  expect(screen.queryByRole("button", { name: "Terminal" })).toBeNull();
  fireEvent.keyDown(screen.getByRole("button", { name: "Bloc-notes" }), { key: "ArrowLeft", altKey: true });
  // Not pinned: pinned last, after Explorer and Notepad.
  fireEvent.keyDown(screen.getByRole("button", { name: "Code" }), { key: "ArrowLeft", altKey: true });
  expect(sent()).toEqual([
    ["dock_move", { key: NOTEPAD, to: 0 }],
    ["dock_move", { key: CODE, to: 2 }],
  ]);
});
