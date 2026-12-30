// @vitest-environment jsdom
import { useContext, type ReactNode } from "react";
import { act, cleanup, createEvent, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";

let snapshot: unknown = fixture;
const invoke = vi.fn((name: string) => Promise.resolve(name === "get_snapshot" ? snapshot : undefined));

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: [string]) => invoke(...args) }));
type Handler = (event: { payload: unknown }) => void;
const handlers = new Map<string, Handler>();
/** Resolves when the mocked `listen` of the tile's own events registers; a test replaces it to hold it back. */
let tileGate: Promise<void> = Promise.resolve();
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, h: Handler) => {
    handlers.set(name, h);
    const stop = () => undefined;
    return name.startsWith("berth://tile-") ? tileGate.then(() => stop) : Promise.resolve(stop);
  },
}));

const systemSelect = vi.fn<() => null>(() => null);
const systemComponent = vi.fn<(props: { size: string }) => ReactNode>(() => null);
vi.mock("@berth/widgets", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@berth/widgets")>();
  const system = {
    kind: "system",
    name: "Système",
    description: "Test",
    sizes: ["small", "wide"],
    select: () => systemSelect(),
    Component: (props: { size: string }) => systemComponent(props),
  };
  return { ...actual, manifestFor: (kind: string) => (kind === "system" ? system : actual.manifestFor(kind)) };
});

import { WidgetActionsContext } from "@berth/widgets";
import { bornFromParams, TILE_LANDED_EVENT, TILE_LEAVING_EVENT, WidgetWindow } from "./WidgetWindow";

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
  systemSelect.mockReset();
  systemSelect.mockImplementation(() => null);
  snapshot = fixture;
  handlers.clear();
  tileGate = Promise.resolve();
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

test("the pointer entering and leaving the tile is reported for the pill", async () => {
  const { container } = render(<WidgetWindow id={3} />);
  await waitFor(() => expect(container.firstElementChild).not.toBeNull());
  const tile = container.firstElementChild as Element;
  invoke.mockClear();
  fireEvent.pointerEnter(tile);
  expect(invoke.mock.calls).toContainEqual(["size_pill_hover", { id: 3, over: true }]);
  fireEvent.pointerLeave(tile);
  expect(invoke.mock.calls.at(-1)).toEqual(["size_pill_hover", { id: 3, over: false }]);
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
  expect([card.style.left, card.style.top]).toEqual(["6px", "2px"]);
  expect(document.documentElement.dataset.surface).toBe("opaque");
});

test("a glass card fills its window and marks the root with its surface", async () => {
  snapshot = { ...fixture, settings: { ...fixture.settings, surface: "translucent", glassPct: 100 } };
  const { container } = render(<WidgetWindow id={1} />);
  await waitFor(() => expect(container.firstElementChild).not.toBeNull());
  const card = container.firstElementChild?.firstElementChild as HTMLElement;
  expect([card.style.left, card.style.top]).toEqual(["0px", "0px"]);
  expect(document.documentElement.dataset.surface).toBe("translucent");
});

/** The fixture in the light theme at Transparence 100, with the parts of `bare` bare. */
const bareSnapshot = (bare: Partial<Record<"topbar" | "widgets" | "dock", boolean>>) => ({
  ...fixture,
  settings: {
    ...fixture.settings,
    theme: "light",
    surface: "translucent",
    glassPct: 100,
    bare: { topbar: false, widgets: false, dock: false, ...bare },
  },
});

test("a bare tile is dark, opaque and inside its margin whatever the theme and the slider, and goes back to them", async () => {
  snapshot = bareSnapshot({ widgets: true });
  const { container } = render(<WidgetWindow id={1} />);
  await waitFor(() => expect(container.firstElementChild).not.toBeNull());
  const root = document.documentElement;
  const place = () => {
    const card = container.firstElementChild?.firstElementChild as HTMLElement;
    return [card.style.left, card.style.top];
  };
  expect(root.hasAttribute("data-bare")).toBe(true);
  expect([root.dataset.theme, root.dataset.surface]).toEqual(["dark", "opaque"]);
  expect(place()).toEqual(["6px", "2px"]);
  act(() => handlers.get("berth://snapshot")?.({ payload: bareSnapshot({}) }));
  expect(root.hasAttribute("data-bare")).toBe(false);
  expect([root.dataset.theme, root.dataset.surface]).toEqual(["light", "translucent"]);
  expect(place()).toEqual(["0px", "0px"]);
});

test("a bare bar leaves the tiles as they are", async () => {
  snapshot = bareSnapshot({ topbar: true });
  const { container } = render(<WidgetWindow id={1} />);
  await waitFor(() => expect(container.firstElementChild).not.toBeNull());
  const root = document.documentElement;
  expect(root.hasAttribute("data-bare")).toBe(false);
  expect([root.dataset.theme, root.dataset.surface]).toEqual(["light", "translucent"]);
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
  expect(button.className).toContain("berth-button");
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

test("send resolves with the source's answer", async () => {
  let result: unknown;
  function Probe() {
    const actions = useContext(WidgetActionsContext);
    return <button onClick={() => void actions.send("ping").then((value) => (result = value))}>go</button>;
  }
  systemComponent.mockImplementation(() => <Probe />);
  snapshot = withTile({ id: 7, kind: "system" });
  invoke.mockImplementation((name: string) =>
    name === "widget_action" ? Promise.resolve({ ok: 1 }) : Promise.resolve(name === "get_snapshot" ? snapshot : undefined),
  );
  render(<WidgetWindow id={7} />);
  fireEvent.click(await screen.findByRole("button", { name: "go" }));
  await waitFor(() => expect(result).toEqual({ ok: 1 }));
  invoke.mockImplementation((name: string) => Promise.resolve(name === "get_snapshot" ? snapshot : undefined));
});

test("send rejects with the failure after logging it", async () => {
  let result: unknown;
  function Probe() {
    const actions = useContext(WidgetActionsContext);
    return (
      <button
        onClick={() =>
          void actions.send("ping").then(
            () => (result = "ok"),
            (e: unknown) => (result = e),
          )
        }
      >
        go
      </button>
    );
  }
  systemComponent.mockImplementation(() => <Probe />);
  snapshot = withTile({ id: 7, kind: "system" });
  const error = vi.spyOn(console, "error").mockImplementation(() => undefined);
  invoke.mockImplementation((name: string) =>
    name === "widget_action" ? Promise.reject(new Error("no actions")) : Promise.resolve(name === "get_snapshot" ? snapshot : undefined),
  );
  render(<WidgetWindow id={7} />);
  fireEvent.click(await screen.findByRole("button", { name: "go" }));
  await waitFor(() => expect(result).toBeInstanceOf(Error));
  expect(error).toHaveBeenCalled();
  invoke.mockImplementation((name: string) => Promise.resolve(name === "get_snapshot" ? snapshot : undefined));
  error.mockRestore();
});

test("a widget whose select throws falls back to the unavailable tile, which can still be removed", async () => {
  systemSelect.mockImplementation(() => {
    throw new TypeError("undefined is not an object");
  });
  snapshot = withTile({ id: 3, kind: "system" });
  const error = vi.spyOn(console, "error").mockImplementation(() => undefined);
  const { container } = render(<WidgetWindow id={3} />);
  await screen.findByText("Widget indisponible");
  // The frame that carries the tile menu is still there.
  const event = createEvent.contextMenu(container.firstElementChild as Element);
  fireEvent(container.firstElementChild as Element, event);
  expect(event.defaultPrevented).toBe(true);
  invoke.mockClear();
  fireEvent.click(screen.getByRole("button", { name: "Retirer" }));
  expect(invoke).toHaveBeenCalledWith("widget_remove", { id: 3 });
  error.mockRestore();
});

test("a widget whose component throws falls back the same way", async () => {
  systemComponent.mockImplementation(() => {
    throw new Error("boom");
  });
  snapshot = withTile({ id: 3, kind: "system" });
  const error = vi.spyOn(console, "error").mockImplementation(() => undefined);
  render(<WidgetWindow id={3} />);
  await screen.findByText("Widget indisponible");
  error.mockRestore();
});

/** The `tile_drawn` calls sent so far. */
const drawnCalls = () => invoke.mock.calls.filter((call) => call[0] === "tile_drawn");

test("a flying tile says it is drawn once it listens", async () => {
  let open: () => void = () => undefined;
  tileGate = new Promise((resolve) => (open = resolve));
  invoke.mockClear();
  const { container } = render(<WidgetWindow id={3} born="flight" />);
  await waitFor(() => expect(container.firstElementChild).not.toBeNull());
  expect(drawnCalls()).toEqual([]);
  await act(async () => open());
  await waitFor(() => expect(drawnCalls()).toEqual([["tile_drawn", { id: 3 }]]));
  cleanup();
  invoke.mockClear();
  const plain = render(<WidgetWindow id={3} />);
  await waitFor(() => expect(plain.container.firstElementChild).not.toBeNull());
  await act(async () => undefined);
  expect(drawnCalls()).toEqual([]);
});

test("landing lights the accent halo", async () => {
  const { container } = render(<WidgetWindow id={3} born="flight" />);
  await waitFor(() => expect(handlers.has(TILE_LANDED_EVENT)).toBe(true));
  await waitFor(() => expect(container.firstElementChild).not.toBeNull());
  act(() => handlers.get(TILE_LANDED_EVENT)?.({ payload: null }));
  expect((container.firstElementChild as HTMLElement).dataset.born).toBe("halo");
});

test("a tile born under reduced motion fades in", async () => {
  const { container } = render(<WidgetWindow id={3} born="fade" />);
  await waitFor(() => expect(container.firstElementChild).not.toBeNull());
  expect((container.firstElementChild as HTMLElement).dataset.born).toBe("fade");
  expect(container.querySelector(".berth-tile-place")).not.toBeNull();
});

test("a leaving tile fades out", async () => {
  const { container } = render(<WidgetWindow id={3} />);
  await waitFor(() => expect(container.firstElementChild).not.toBeNull());
  expect((container.firstElementChild as HTMLElement).hasAttribute("data-leaving")).toBe(false);
  await waitFor(() => expect(handlers.has(TILE_LEAVING_EVENT)).toBe(true));
  act(() => handlers.get(TILE_LEAVING_EVENT)?.({ payload: null }));
  expect((container.firstElementChild as HTMLElement).hasAttribute("data-leaving")).toBe(true);
});

test("bornFromParams reads fade and flight only", () => {
  expect(bornFromParams(new URLSearchParams("born=fade"))).toBe("fade");
  expect(bornFromParams(new URLSearchParams("born=flight"))).toBe("flight");
  expect(bornFromParams(new URLSearchParams("born=x"))).toBeNull();
  expect(bornFromParams(new URLSearchParams("view=widget"))).toBeNull();
});

test("a removed tile keeps its card for its exit when the snapshot no longer has it", async () => {
  snapshot = withTile({ id: 3, kind: "notes" });
  const { container } = render(<WidgetWindow id={3} />);
  await screen.findByText("Widget indisponible");
  await waitFor(() => expect(handlers.has("berth://snapshot")).toBe(true));
  act(() => handlers.get(TILE_LEAVING_EVENT)?.({ payload: null }));
  act(() => handlers.get("berth://snapshot")?.({ payload: { ...fixture, tiles: fixture.tiles.filter((t) => t.id !== 3) } }));
  expect(screen.getByText("Widget indisponible")).toBeTruthy();
  expect((container.firstElementChild as HTMLElement).hasAttribute("data-leaving")).toBe(true);
});

test("an installed widget is drawn in its frame, at a size it declares", async () => {
  snapshot = withTile({ kind: "countdown", size: "large" });
  const { container } = render(<WidgetWindow id={1} />);
  await waitFor(() => expect(container.querySelector("iframe")).not.toBeNull());
  expect(container.querySelector("iframe")?.getAttribute("src")).toBe("http://berth-widget.countdown-widget.localhost/");
  const tile = container.querySelector(".berth-tile") as HTMLElement;
  expect([tile.style.width, tile.style.height]).toEqual(["298px", "150px"]);
});

test("an installed widget that no longer has the tile's size still fits its card in the window", async () => {
  snapshot = { ...withTile({ kind: "countdown", size: "small" }), external: [{ ...fixture.external[0], sizes: ["large"] }] };
  const { container } = render(<WidgetWindow id={1} />);
  await waitFor(() => expect(container.querySelector("iframe")).not.toBeNull());
  const source = container.querySelector("iframe")?.contentWindow ?? null;
  act(() => void window.dispatchEvent(new MessageEvent("message", { data: { type: "failed" }, source })));
  expect(screen.getByRole("button", { name: "Recharger" })).toBeTruthy();
  const tile = container.querySelector(".berth-tile") as HTMLElement;
  expect([tile.style.width, tile.style.height]).toEqual(["142px", "150px"]);
});

test("a widget whose folder is in error shows the error card with its folder's name", async () => {
  const broken = { ...fixture.external[1], id: "mon-essai", name: "mon-essai" };
  snapshot = { ...withTile({ kind: "mon-essai" }), external: [broken] };
  const { container } = render(<WidgetWindow id={1} />);
  await screen.findByText("Ce widget a rencontré une erreur.");
  expect(screen.getByText("mon-essai")).toBeTruthy();
  expect(screen.getByRole("button", { name: "Recharger" })).toBeTruthy();
  expect(container.querySelector("iframe")).toBeNull();
});

test("an uninstalled widget becomes « Widget indisponible »", async () => {
  snapshot = withTile({ kind: "countdown" });
  const { container } = render(<WidgetWindow id={1} />);
  await waitFor(() => expect(container.querySelector("iframe")).not.toBeNull());
  await waitFor(() => expect(handlers.has("berth://snapshot")).toBe(true));
  act(() => handlers.get("berth://snapshot")?.({ payload: { ...withTile({ kind: "countdown" }), external: [] } }));
  expect(screen.getByText("Widget indisponible")).toBeTruthy();
  expect(screen.getByText("countdown")).toBeTruthy();
  expect(container.querySelector("iframe")).toBeNull();
});

test("a folder that goes into error keeps the frame, hidden, until its view is known to answer", async () => {
  snapshot = withTile({ kind: "countdown" });
  const { container } = render(<WidgetWindow id={1} />);
  await waitFor(() => expect(container.querySelector("iframe")).not.toBeNull());
  await waitFor(() => expect(handlers.has("berth://snapshot")).toBe(true));
  const frame = container.querySelector("iframe");
  const external = [{ ...fixture.external[1], id: "countdown", name: "countdown" }];
  act(() => handlers.get("berth://snapshot")?.({ payload: { ...withTile({ kind: "countdown" }), external } }));
  expect(screen.getByText("Ce widget a rencontré une erreur.")).toBeTruthy();
  expect(container.querySelector("iframe")).toBe(frame);
});
