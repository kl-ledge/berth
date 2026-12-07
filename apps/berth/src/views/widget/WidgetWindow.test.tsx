// @vitest-environment jsdom
import { useContext, type ReactNode } from "react";
import { cleanup, createEvent, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";

let snapshot: unknown = fixture;
const invoke = vi.fn((name: string) => Promise.resolve(name === "get_snapshot" ? snapshot : undefined));

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: [string]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => undefined) }));

const systemComponent = vi.fn<(props: { size: string }) => ReactNode>(() => null);
vi.mock("@berth/widgets", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@berth/widgets")>();
  const system = {
    kind: "system",
    name: "Système",
    description: "Test",
    sizes: ["small", "wide"],
    select: () => null,
    Component: (props: { size: string }) => systemComponent(props),
  };
  return { ...actual, manifestFor: (kind: string) => (kind === "system" ? system : actual.manifestFor(kind)) };
});

import { WidgetActionsContext } from "@berth/widgets";
import { WidgetWindow } from "./WidgetWindow";

/** A widget body that sends "ping" with a payload through its actions. */
function Pinger() {
  const actions = useContext(WidgetActionsContext);
  return <button onClick={() => void actions.send("ping", { a: 1 })}>ping</button>;
}

/** The fixture with its first tile replaced by `tile`, optionally locked. */
function withTile(tile: Record<string, unknown>, locked = false) {
  return {
    ...fixture,
    settings: { ...fixture.settings, locked },
    tiles: [{ ...fixture.tiles[0], ...tile }, ...fixture.tiles.slice(1)],
  };
}

afterEach(() => {
  cleanup();
  systemComponent.mockReset();
  systemComponent.mockImplementation(() => null);
  snapshot = fixture;
});

test("a right click opens the tile menu instead of the webview's", async () => {
  const { container } = render(<WidgetWindow id={1} />);
  await waitFor(() => expect(container.firstElementChild).not.toBeNull());
  const tile = container.firstElementChild as Element;
  const event = createEvent.contextMenu(tile);
  fireEvent(tile, event);
  expect(event.defaultPrevented).toBe(true);
  expect(invoke).toHaveBeenCalledWith("open_menu", { target: { kind: "tile", id: 1 } });
});

test("a left press on a tile closes an open menu, which keeps the focus otherwise", async () => {
  const { container } = render(<WidgetWindow id={1} />);
  await waitFor(() => expect(container.firstElementChild).not.toBeNull());
  invoke.mockClear();
  fireEvent.mouseDown(container.firstElementChild as Element, { button: 0 });
  expect(invoke.mock.calls.map((call) => call[0])).toEqual(["close_menu", "widget_grab"]);
  invoke.mockClear();
  fireEvent.mouseDown(container.firstElementChild as Element, { button: 2 });
  expect(invoke).not.toHaveBeenCalled();
});

test("an opaque card sits inside its shadow margin and marks the root opaque", async () => {
  const { container } = render(<WidgetWindow id={1} />);
  await waitFor(() => expect(container.firstElementChild).not.toBeNull());
  const card = container.firstElementChild?.firstElementChild as HTMLElement;
  expect([card.style.left, card.style.top]).toEqual(["10px", "6px"]);
  expect(document.documentElement.dataset.surface).toBe("opaque");
});

test("a glass card fills its window and marks the root with its surface", async () => {
  snapshot = { ...fixture, settings: { ...fixture.settings, surface: "liquid" } };
  const { container } = render(<WidgetWindow id={1} />);
  await waitFor(() => expect(container.firstElementChild).not.toBeNull());
  const card = container.firstElementChild?.firstElementChild as HTMLElement;
  expect([card.style.left, card.style.top]).toEqual(["0px", "0px"]);
  expect(document.documentElement.dataset.surface).toBe("liquid");
});

test("the frame carries the glass radius for the widget scale", async () => {
  snapshot = { ...fixture, settings: { ...fixture.settings, surface: "translucent", widgetPct: 150 } };
  const { container } = render(<WidgetWindow id={1} />);
  await waitFor(() => expect(container.firstElementChild).not.toBeNull());
  const frame = container.firstElementChild as HTMLElement;
  expect(frame.style.getPropertyValue("--glass-radius")).toBe(`${800 / 150}px`);
});

test("an unknown kind shows « Widget indisponible » with its id, and Retirer removes the tile", async () => {
  snapshot = withTile({ kind: "notes" });
  render(<WidgetWindow id={1} />);
  await screen.findByText("Widget indisponible");
  expect(screen.getByText("notes")).toBeTruthy();
  invoke.mockClear();
  fireEvent.click(screen.getByRole("button", { name: "Retirer" }));
  expect(invoke).toHaveBeenCalledWith("widget_remove", { id: 1 });
});

test("locked: Retirer is aria-disabled and does nothing", async () => {
  snapshot = withTile({ kind: "notes" }, true);
  render(<WidgetWindow id={1} />);
  const button = await screen.findByRole("button", { name: "Retirer" });
  expect(button.getAttribute("aria-disabled")).toBe("true");
  invoke.mockClear();
  fireEvent.click(button);
  expect(invoke).not.toHaveBeenCalled();
});

test("a tile larger than the declared sizes renders at the largest declared one", async () => {
  snapshot = withTile({ kind: "system", size: "large" });
  render(<WidgetWindow id={1} />);
  await waitFor(() => expect(systemComponent).toHaveBeenCalled());
  expect(systemComponent.mock.calls[0]?.[0].size).toBe("wide");
});

test("the unavailable tile keeps the stored size", async () => {
  snapshot = withTile({ kind: "notes", size: "wide" });
  const { container } = render(<WidgetWindow id={1} />);
  await screen.findByText("Widget indisponible");
  const tile = container.querySelector(".berth-tile") as HTMLElement;
  expect([tile.style.width, tile.style.height]).toEqual(["298px", "150px"]);
});

test("send reaches the widget source with the tile's kind and id", async () => {
  systemComponent.mockImplementation(() => <Pinger />);
  snapshot = withTile({ id: 7, kind: "system" });
  render(<WidgetWindow id={7} />);
  invoke.mockClear();
  fireEvent.click(await screen.findByRole("button", { name: "ping" }));
  expect(invoke).toHaveBeenCalledWith("widget_action", { kind: "system", tile: 7, name: "ping", payload: { a: 1 } });
});
