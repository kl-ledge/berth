// @vitest-environment jsdom
import { act, cleanup, createEvent, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";
import type { TileView } from "../../lib/snapshot";
import pillCss from "./pill.css?inline";

type Handler = (event: { payload: unknown }) => void;
const handlers = new Map<string, Handler>();
const invoke = vi.fn();
let snapshot: unknown = fixture;

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, h: Handler) => {
    handlers.set(name, h);
    return Promise.resolve(() => undefined);
  },
}));

vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({ listen: () => Promise.resolve(() => undefined) }),
}));

import { PILL_EVENT, SizePillWindow } from "./SizePillWindow";

beforeEach(() => {
  handlers.clear();
  snapshot = fixture;
  invoke.mockReset();
  invoke.mockImplementation((name: string) => Promise.resolve(name === "get_snapshot" ? snapshot : undefined));
});

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

const callsTo = (name: string) => invoke.mock.calls.filter((call) => call[0] === name);
/** Every command sent but the snapshot and the glass the window reads. */
const sent = () => invoke.mock.calls.filter((call) => call[0] !== "get_snapshot" && call[0] !== "popup_glass");
const sizeButtons = () => screen.getAllByRole("button");

/** The fixture with tile 3 (weather, 2×1) given `changes`. */
function withTile(changes: Partial<TileView>) {
  return { ...fixture, tiles: fixture.tiles.map((t) => (t.id === 3 ? { ...t, ...changes } : t)) };
}

/** Every rule of the stylesheet as [selector, body], comments and keyframes left out. */
const rules = (css: string) =>
  [...css.replace(/\/\*[^]*?\*\//g, "").matchAll(/([^{}@]+)\{([^{}]*)\}/g)].map((m) => [(m[1] ?? "").trim(), m[2] ?? ""] as const);

test("offers the widget's sizes as 1×1, 2×1, 2×2 with the current one pressed", async () => {
  render(<SizePillWindow id={3} count={0} />);
  await waitFor(() => expect(sizeButtons()).toHaveLength(3));
  expect(sizeButtons().map((b) => b.textContent)).toEqual(["1×1", "2×1", "2×2"]);
  expect(sizeButtons().map((b) => b.getAttribute("aria-label"))).toEqual(["Taille 1×1", "Taille 2×1", "Taille 2×2"]);
  expect(sizeButtons().map((b) => b.getAttribute("aria-pressed"))).toEqual(["false", "true", "false"]);
  expect(document.querySelector(".berth-pill")).not.toBeNull();
});

test("offers the tile's sizes in the order the core gives them", async () => {
  snapshot = withTile({ size: "1x4", sizes: ["2x1", "1x1", "1x4", "2x4", "4x2", "3x3"], canGrow: ["1x1", "1x4"] });
  render(<SizePillWindow id={3} count={0} />);
  await waitFor(() => expect(sizeButtons()).toHaveLength(6));
  expect(sizeButtons().map((b) => b.textContent)).toEqual(["2×1", "1×1", "1×4", "2×4", "4×2", "3×3"]);
  expect(sizeButtons().map((b) => b.getAttribute("aria-pressed"))).toEqual(["false", "false", "true", "false", "false", "false"]);
  expect(sizeButtons().map((b) => b.getAttribute("aria-disabled"))).toEqual(["true", "false", "false", "true", "true", "true"]);
});

test("a tile at a size it is not offered presses none", async () => {
  snapshot = withTile({ size: "3x3" });
  render(<SizePillWindow id={3} count={0} />);
  await waitFor(() => expect(sizeButtons()).toHaveLength(3));
  expect(sizeButtons().map((b) => b.getAttribute("aria-pressed"))).toEqual(["false", "false", "false"]);
});

test("a size without room is disabled with « Pas de place sur cet écran » and sends nothing", async () => {
  snapshot = withTile({ canGrow: ["1x1", "2x1"] });
  render(<SizePillWindow id={3} count={0} />);
  const large = await screen.findByRole("button", { name: "Taille 2×2" });
  expect(large.getAttribute("aria-disabled")).toBe("true");
  expect(large.getAttribute("title")).toBe("Pas de place sur cet écran");
  expect(screen.getByRole("button", { name: "Taille 1×1" }).getAttribute("aria-disabled")).toBe("false");
  await waitFor(() => expect(callsTo("show_size_pill")).toHaveLength(1));
  invoke.mockClear();
  fireEvent.click(large);
  expect(sent()).toEqual([]);
});

test("a click resizes and the pill stays", async () => {
  render(<SizePillWindow id={3} count={0} />);
  await waitFor(() => expect(callsTo("show_size_pill")).toHaveLength(1));
  invoke.mockClear();
  fireEvent.click(screen.getByRole("button", { name: "Taille 2×2" }));
  expect(sent()).toEqual([["widget_resize", { id: 3, size: "2x2" }]]);
  fireEvent.click(screen.getByRole("button", { name: "Taille 2×1" }));
  expect(sent()).toHaveLength(1);
  expect(document.querySelector(".berth-pill")).not.toBeNull();
});

test("shows itself once it listens, with its card's size", async () => {
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue({ width: 131.5, height: 32 } as DOMRect);
  render(<SizePillWindow id={3} count={0} />);
  await waitFor(() => expect(callsTo("show_size_pill")).toHaveLength(1));
  expect(handlers.has(PILL_EVENT)).toBe(true);
  expect(callsTo("show_size_pill")[0]).toEqual(["show_size_pill", { id: 3, count: 0, card: { width: 132, height: 32 } }]);
});

test("a new opening event redraws for that tile and count", async () => {
  render(<SizePillWindow id={3} count={0} />);
  await waitFor(() => expect(callsTo("show_size_pill")).toHaveLength(1));
  const before = document.querySelector(".berth-pill");
  act(() => handlers.get(PILL_EVENT)?.({ payload: { id: 1, count: 1 } }));
  await waitFor(() => expect(callsTo("show_size_pill")).toHaveLength(2));
  expect(callsTo("show_size_pill")[1]?.[1]).toMatchObject({ id: 1, count: 1 });
  // Tile 1 is a clock at 1×1: its own size is pressed, in a new card that plays its entrance.
  expect(screen.getByRole("button", { name: "Taille 1×1" }).getAttribute("aria-pressed")).toBe("true");
  expect(document.querySelector(".berth-pill")).not.toBe(before);
});

test("the pointer on the pill is reported", async () => {
  render(<SizePillWindow id={3} count={0} />);
  await waitFor(() => expect(sizeButtons()).toHaveLength(3));
  const card = document.querySelector(".berth-pill") as Element;
  invoke.mockClear();
  fireEvent.pointerEnter(card);
  expect(sent()).toEqual([["size_pill_pointer", { over: true }]]);
  fireEvent.pointerLeave(card);
  expect(sent().at(-1)).toEqual(["size_pill_pointer", { over: false }]);
});

test("its buttons never take the focus", async () => {
  render(<SizePillWindow id={3} count={0} />);
  await waitFor(() => expect(sizeButtons()).toHaveLength(3));
  for (const button of sizeButtons()) {
    expect(button.getAttribute("tabindex")).toBe("-1");
    expect(fireEvent.mouseDown(button)).toBe(false);
  }
  const event = createEvent.mouseDown(sizeButtons()[0] as Element);
  fireEvent(sizeButtons()[0] as Element, event);
  expect(event.defaultPrevented).toBe(true);
});

test("the pill is a raised card with a 10 px radius", () => {
  const card = rules(pillCss).find(([sel]) => sel === ".berth-pill");
  expect(card?.[1]).toContain("border-radius: 10px");
  expect(card?.[1]).toContain("var(--at-raise)");
});

test("under full the pill rises 4 px and fades in 150 ms; under glass it only fades", () => {
  const full = rules(pillCss).filter(([sel]) => sel.includes('[data-motion="full"]'));
  const opaque = full.filter(([sel]) => !sel.includes("translucent")).map(([, body]) => body);
  expect(opaque.join("")).toContain("150ms");
  expect(opaque.join("")).toContain("pill-in");
  expect(pillCss).toMatch(/@keyframes pill-in\s*\{[^}]*translateY\(4px\)/);
  const glass = full.filter(([sel]) => sel.includes('[data-surface="translucent"]')).map(([, body]) => body);
  expect(glass.join("")).toContain("berth-fade-in 150ms");
  expect(glass.join("")).not.toContain("pill-in");
});

test("reduced only fades the pill, none leaves it still", () => {
  for (const [sel, body] of rules(pillCss)) {
    if (sel.includes('[data-motion="reduced"]')) expect(body).not.toContain("translateY");
    if (sel.includes('[data-motion="none"]')) expect(body).not.toContain("animation:");
  }
  const reduced = rules(pillCss).filter(([sel]) => sel.includes('[data-motion="reduced"]'));
  expect(reduced.map(([, body]) => body).join("")).toContain("berth-fade-in 150ms");
});

test("a free size the pointer is over takes the accent wash, as a menu row does", () => {
  const hover = rules(pillCss).filter(([sel]) => sel.includes(":hover"));
  expect(hover).toHaveLength(1);
  const [sel, body] = hover[0] ?? ["", ""];
  expect(body).toContain("var(--at-wash)");
  // The pressed size keeps its coral; a size without room stays as it is.
  expect(sel).toContain(':not([aria-pressed="true"])');
  expect(sel).toContain(':not([aria-disabled="true"])');
});
