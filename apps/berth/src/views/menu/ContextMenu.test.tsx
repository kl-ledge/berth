// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { TileView } from "../../lib/snapshot";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));

vi.mock("@berth/widgets", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@berth/widgets")>();
  const system = { kind: "system", name: "Système", description: "Test", sizes: ["small", "wide"], select: () => null, Component: () => null };
  return { ...actual, manifestFor: (kind: string) => (kind === "system" ? system : actual.manifestFor(kind)) };
});

import { ContextMenu } from "./ContextMenu";
import menuCss from "./menu.css?inline";

const tile: TileView = { id: 7, kind: "clock", size: "small", canGrow: ["small", "wide"] };

beforeEach(() => {
  invoke.mockReset();
  invoke.mockResolvedValue(undefined);
});

afterEach(cleanup);

/** Names of the commands sent so far, in order. */
const sent = () => invoke.mock.calls.map((call) => call[0]);

test("current size is checked", () => {
  render(<ContextMenu tile={tile} locked={false} />);
  // A menu may own only menu items, groups and separators: the segment is a group of menuitemradio.
  expect(screen.getByRole("group", { name: "Taille" })).toBeTruthy();
  expect(screen.queryByRole("radiogroup")).toBeNull();
  expect(screen.getByRole("menuitemradio", { name: "Petite" }).getAttribute("aria-checked")).toBe("true");
  expect(screen.getByRole("menuitemradio", { name: "Large" }).getAttribute("aria-checked")).toBe("false");
});

test("a size without room is disabled and says why", () => {
  render(<ContextMenu tile={tile} locked={false} />);
  const large = screen.getByRole("menuitemradio", { name: "Grande" });
  expect(large.getAttribute("aria-disabled")).toBe("true");
  expect(large.getAttribute("title")).toBe("Pas de place sur cet écran");
  fireEvent.click(large);
  expect(sent()).not.toContain("widget_resize");
});

test("locked: remove is disabled, label is « Déverrouiller la disposition »", () => {
  render(<ContextMenu tile={tile} locked={true} />);
  const remove = screen.getByRole("menuitem", { name: "Retirer ce widget" });
  expect(remove.getAttribute("aria-disabled")).toBe("true");
  fireEvent.click(remove);
  expect(sent()).not.toContain("widget_remove");
  fireEvent.click(screen.getByRole("menuitem", { name: "Déverrouiller la disposition" }));
  expect(invoke.mock.calls[0]).toEqual(["set_locked", { locked: false }]);
});

test("choosing a size sends resize then closes", () => {
  render(<ContextMenu tile={tile} locked={false} />);
  fireEvent.click(screen.getByRole("menuitemradio", { name: "Large" }));
  expect(invoke.mock.calls).toEqual([["widget_resize", { id: 7, size: "wide" }], ["close_menu"]]);
});

test("a refused resize is logged and the menu still closes", async () => {
  const log = vi.spyOn(console, "error").mockImplementation(() => undefined);
  invoke.mockImplementation((name: string) => (name === "widget_resize" ? Promise.reject("noRoom") : Promise.resolve()));
  render(<ContextMenu tile={tile} locked={false} />);
  fireEvent.click(screen.getByRole("menuitemradio", { name: "Large" }));
  await vi.waitFor(() => expect(log).toHaveBeenCalledWith("widget_resize refused", "noRoom"));
  expect(sent()).toContain("close_menu");
  log.mockRestore();
});

test("arrow keys move focus, Escape closes", () => {
  render(<ContextMenu tile={tile} locked={true} />);
  const small = screen.getByRole("menuitemradio", { name: "Petite" });
  expect(document.activeElement).toBe(small);
  fireEvent.keyDown(small, { key: "ArrowRight" });
  const wide = screen.getByRole("menuitemradio", { name: "Large" });
  expect(document.activeElement).toBe(wide);
  // Grande has no room: the segment wraps back to Petite.
  fireEvent.keyDown(wide, { key: "ArrowRight" });
  expect(document.activeElement).toBe(small);
  fireEvent.keyDown(small, { key: "ArrowDown" });
  const add = screen.getByRole("menuitem", { name: "Ajouter un widget…" });
  expect(document.activeElement).toBe(add);
  // Locked: « Retirer ce widget » is skipped.
  fireEvent.keyDown(add, { key: "ArrowDown" });
  const unlock = screen.getByRole("menuitem", { name: "Déverrouiller la disposition" });
  expect(document.activeElement).toBe(unlock);
  fireEvent.keyDown(unlock, { key: "ArrowUp" });
  expect(document.activeElement).toBe(add);
  fireEvent.keyDown(add, { key: "ArrowUp" });
  expect(document.activeElement).toBe(small);
  fireEvent.keyDown(small, { key: "ArrowUp" });
  expect(document.activeElement).toBe(screen.getByRole("menuitem", { name: "Quitter Berth" }));
  expect(sent()).toEqual([]);
  fireEvent.keyDown(document.activeElement as Element, { key: "Escape" });
  expect(sent()).toEqual(["close_menu"]);
});

test("Enter in the segment chooses the focused size", () => {
  render(<ContextMenu tile={tile} locked={false} />);
  const small = screen.getByRole("menuitemradio", { name: "Petite" });
  fireEvent.keyDown(small, { key: "ArrowRight" });
  fireEvent.keyDown(screen.getByRole("menuitemradio", { name: "Large" }), { key: "Enter" });
  expect(sent()).toEqual(["widget_resize", "close_menu"]);
});

test("the current size only closes", () => {
  render(<ContextMenu tile={tile} locked={false} />);
  fireEvent.click(screen.getByRole("menuitemradio", { name: "Petite" }));
  expect(sent()).toEqual(["close_menu"]);
});

test("remove sends widget_remove with the tile id", () => {
  render(<ContextMenu tile={tile} locked={false} />);
  fireEvent.click(screen.getByRole("menuitem", { name: "Retirer ce widget" }));
  expect(invoke.mock.calls).toEqual([["widget_remove", { id: 7 }], ["close_menu"]]);
});

test("tile menu still offers Réglages… and Quitter Berth", () => {
  render(<ContextMenu tile={tile} locked={false} />);
  expect(screen.getByRole("menuitem", { name: "Réglages…" })).toBeTruthy();
  fireEvent.click(screen.getByRole("menuitem", { name: "Quitter Berth" }));
  expect(invoke.mock.calls).toEqual([["quit"], ["close_menu"]]);
});

test("the other rows send their command, then close", () => {
  render(<ContextMenu tile={tile} locked={false} />);
  fireEvent.click(screen.getByRole("menuitem", { name: "Ajouter un widget…" }));
  fireEvent.click(screen.getByRole("menuitem", { name: "Verrouiller la disposition" }));
  fireEvent.click(screen.getByRole("menuitem", { name: "Réglages…" }));
  fireEvent.click(screen.getByRole("menuitem", { name: "Quitter Berth" }));
  expect(invoke.mock.calls).toEqual([
    ["open_settings", { page: "widgets" }],
    ["close_menu"],
    ["set_locked", { locked: true }],
    ["close_menu"],
    ["open_settings", { page: undefined }],
    ["close_menu"],
    ["quit"],
    ["close_menu"],
  ]);
});

test("the segment offers only the sizes the widget declares", () => {
  render(<ContextMenu tile={{ id: 8, kind: "system", size: "small", canGrow: ["small", "wide", "large"] }} locked={false} />);
  expect(screen.getByRole("menuitemradio", { name: "Petite" })).toBeTruthy();
  expect(screen.getByRole("menuitemradio", { name: "Large" })).toBeTruthy();
  expect(screen.queryByText("Grande")).toBeNull();
});

test("an unknown kind shows only its current size", () => {
  render(<ContextMenu tile={{ id: 9, kind: "notes", size: "wide", canGrow: ["small", "wide", "large"] }} locked={false} />);
  expect(screen.getAllByRole("menuitemradio").map((radio) => radio.textContent)).toEqual(["Large"]);
});

test("a tile stored at an undeclared size keeps one reachable segment stop", () => {
  render(<ContextMenu tile={{ id: 8, kind: "system", size: "large", canGrow: ["small", "wide", "large"] }} locked={false} />);
  const stops = screen.getAllByRole("menuitemradio").filter((radio) => radio.tabIndex === 0);
  expect(stops.map((radio) => radio.textContent)).toEqual(["Large"]);
});

/** The widest the tile menu's card measured in Chromium (French labels « Petite », « Large »,
 * « Grande » with their paddings): 238 px in Geist, 269 px in a larger fallback font. */
const WIDEST_MEASURED = 269;

test("the tile menu's card is never narrower than its size row in the widest font measured", () => {
  const rule = /\.berth-menu\.berth-tile-menu \{([^}]*)\}/.exec(menuCss)?.[1] ?? "";
  const min = Number(/min-width:\s*(\d+)px/.exec(rule)?.[1]);
  expect(min).toBeGreaterThanOrEqual(WIDEST_MEASURED);
  // Still free to grow with a larger font: the view measures the card and Rust fits the window to it.
  expect(rule).toMatch(/width:\s*max-content/);
});
