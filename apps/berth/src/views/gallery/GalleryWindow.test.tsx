// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { registry, SAMPLE_COVER } from "@berth/widgets";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";

type Handler = (event: { payload: unknown }) => void;
const handlers = new Map<string, Handler>();
const invoke = vi.fn();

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

import { GALLERY_CLOSED_EVENT, GALLERY_EVENT, GalleryWindow } from "./GalleryWindow";

beforeEach(() => {
  handlers.clear();
  // jsdom has none, and « system » reads it.
  vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener: () => undefined, removeEventListener: () => undefined }));
  invoke.mockReset();
  invoke.mockImplementation((name: string) => Promise.resolve(name === "get_snapshot" ? fixture : undefined));
});

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

const callsTo = (name: string) => invoke.mock.calls.filter((call) => call[0] === name);

/** Answers the view with `snapshot`; `answers` gives the other commands' replies. */
function answer(snapshot: unknown, answers: Record<string, () => Promise<unknown>> = {}) {
  invoke.mockImplementation((name: string) =>
    name === "get_snapshot" ? Promise.resolve(snapshot) : (answers[name]?.() ?? Promise.resolve(undefined)),
  );
}
/** The fixture with its installed widget « Compte à rebours » changed. */
const withCountdown = (change: object) => ({
  ...fixture,
  external: fixture.external.map((widget) => (widget.id === "countdown" ? { ...widget, ...change } : widget)),
});
const noRoom = { gallery_add: () => Promise.reject("noRoom") };

/** Opens the gallery and waits for its field. */
async function open() {
  render(<GalleryWindow count={0} />);
  return (await screen.findByRole("combobox")) as HTMLInputElement;
}
const rows = () => screen.queryAllByRole("option");
const row = (name: string) => rows().find((option) => option.querySelector(".berth-gallery-row-name")?.textContent === name) as HTMLElement;
const names = () => rows().map((option) => option.querySelector(".berth-gallery-row-name")?.textContent);
const chosen = () => rows().filter((option) => option.getAttribute("aria-selected") === "true");
const title = () => screen.getByRole("heading", { level: 3 }).textContent;
const sizes = () => within(screen.getByRole("group", { name: "Taille" })).getAllByRole("button");
const pressed = () =>
  sizes()
    .filter((button) => button.getAttribute("aria-pressed") === "true")
    .map((button) => button.textContent);
const size = (label: string) => screen.getByRole("button", { name: label });
const add = () => screen.getByRole("button", { name: "Ajouter" });
const tile = () => document.querySelector(".berth-gallery-tile") as HTMLElement;
const stage = () => document.querySelector(".berth-gallery-stage") as HTMLElement;

test("lists Berth's widgets, then the installed ones that are not in error", async () => {
  await open();
  expect(registry).toHaveLength(11);
  expect(fixture.external.some((widget) => widget.error !== null)).toBe(true);
  expect(names()).toEqual([...registry.map((manifest) => manifest.name), "Compte à rebours"]);
  expect(screen.getByRole("heading", { level: 2 }).textContent).toBe("Ajouter un widget");
  expect(document.querySelector(".berth-panel.berth-gallery")).not.toBeNull();
});

test("« posé » is on the widgets of the snapshot's tiles only", async () => {
  await open();
  const placed = new Set(fixture.tiles.map((placedTile) => placedTile.kind));
  const expected = [...registry, { kind: "countdown", name: "Compte à rebours" }].filter(({ kind }) => placed.has(kind)).map(({ name }) => name);
  expect(expected.length).toBeGreaterThan(0);
  expect(expected.length).toBeLessThan(rows().length);
  expect(names().filter((name) => row(name as string).textContent?.endsWith("posé"))).toEqual(expected);
});

test("shows itself once it listens", async () => {
  render(<GalleryWindow count={0} />);
  await waitFor(() => expect(callsTo("show_gallery")).toHaveLength(1));
  expect(handlers.has(GALLERY_EVENT)).toBe(true);
  expect(handlers.has("berth://popup-shown")).toBe(true);
  expect(callsTo("show_gallery")[0]).toEqual(["show_gallery", { count: 0 }]);
});

test("the field has the focus and the first widget is chosen at its smallest size", async () => {
  const field = await open();
  expect(document.activeElement).toBe(field);
  expect(chosen()).toEqual([row("Horloge")]);
  expect(field.getAttribute("aria-activedescendant")).toBe(row("Horloge").id);
  expect(title()).toBe("Horloge");
  expect(sizes().map((button) => button.textContent)).toEqual(["1×1", "2×1", "2×2"]);
  expect(pressed()).toEqual(["1×1"]);
});

test("the arrows move in the list, stop at its ends and keep the chosen row in sight", async () => {
  const seen: (string | null)[] = [];
  Element.prototype.scrollIntoView = function (this: Element) {
    seen.push(this.id);
  };
  const field = await open();
  fireEvent.keyDown(field, { key: "ArrowUp" });
  expect(title()).toBe("Horloge");
  fireEvent.keyDown(field, { key: "ArrowDown" });
  expect(title()).toBe("Météo");
  expect(seen.at(-1)).toBe(row("Météo").id);
  expect(field.getAttribute("aria-activedescendant")).toBe(row("Météo").id);
  fireEvent.keyDown(field, { key: "ArrowUp" });
  expect(title()).toBe("Horloge");
  for (let i = 0; i < 20; i++) fireEvent.keyDown(field, { key: "ArrowDown" });
  expect(title()).toBe("Compte à rebours");
  expect(document.activeElement).toBe(field);
  Reflect.deleteProperty(Element.prototype, "scrollIntoView");
});

test("choosing another widget takes its smallest size", async () => {
  await open();
  fireEvent.click(size("2×2"));
  expect(pressed()).toEqual(["2×2"]);
  fireEvent.click(row("Météo"));
  expect(title()).toBe("Météo");
  expect(pressed()).toEqual(["1×1"]);
});

test("a widget with one size shows it, pressed", async () => {
  answer(withCountdown({ sizes: ["3x3"] }));
  await open();
  fireEvent.click(row("Compte à rebours"));
  expect(sizes().map((button) => button.textContent)).toEqual(["3×3"]);
  expect(pressed()).toEqual(["3×3"]);
  fireEvent.click(add());
  expect(callsTo("gallery_add")[0]?.[1]).toMatchObject({ kind: "countdown", size: "3x3" });
});

test("a search narrows the list, and what it brought up stays chosen once it is emptied", async () => {
  const field = await open();
  fireEvent.change(field, { target: { value: "meteo" } });
  expect(names()).toEqual(["Météo"]);
  expect(title()).toBe("Météo");
  fireEvent.change(field, { target: { value: "" } });
  expect(rows()).toHaveLength(12);
  expect(title()).toBe("Météo");
});

test("a search that finds nothing says so, keeps the preview, and Enter adds nothing", async () => {
  const field = await open();
  fireEvent.change(field, { target: { value: "zzz" } });
  expect(rows()).toHaveLength(0);
  expect(screen.getByText("Aucun widget de ce nom.")).toBeTruthy();
  expect(field.hasAttribute("aria-activedescendant")).toBe(false);
  expect(title()).toBe("Horloge");
  fireEvent.keyDown(field, { key: "Enter" });
  expect(callsTo("gallery_add")).toHaveLength(0);
});

test.each(["the button", "Enter"])("%s sends the kind, the size and the preview tile's rectangle, once", async (by) => {
  const field = await open();
  fireEvent.click(row("Météo"));
  fireEvent.click(size("2×1"));
  tile().getBoundingClientRect = () => ({ x: 383, y: 50, left: 383, top: 50, width: 298, height: 150, right: 681, bottom: 200, toJSON: () => ({}) });
  const send = () => (by === "Enter" ? fireEvent.keyDown(field, { key: "Enter" }) : fireEvent.click(add()));
  send();
  send();
  expect(callsTo("gallery_add")).toEqual([["gallery_add", { kind: "weather", size: "2x1", card: { x: 383, y: 50, width: 298, height: 150 } }]]);
});

test("Enter held down, or used by an input method, adds nothing", async () => {
  const field = await open();
  fireEvent.keyDown(field, { key: "Enter", repeat: true });
  fireEvent.keyDown(field, { key: "Enter", isComposing: true });
  expect(callsTo("gallery_add")).toHaveLength(0);
});

test("a refusal says there is no room beside the button, until another size is chosen", async () => {
  answer(fixture, noRoom);
  await open();
  await act(async () => fireEvent.click(add()));
  const line = add().previousElementSibling;
  expect(line?.getAttribute("role")).toBe("status");
  expect(line?.textContent).toBe("Pas de place sur cet écran");
  expect(callsTo("close_gallery")).toHaveLength(0);
  fireEvent.click(size("2×1"));
  expect(line?.textContent).toBe("");
  // The refusal over, another add may be asked.
  await act(async () => fireEvent.click(add()));
  expect(callsTo("gallery_add")).toHaveLength(2);
});

test("a refusal that comes once another widget is chosen is not said of it", async () => {
  let refuse: (reason: string) => void = () => undefined;
  answer(fixture, { gallery_add: () => new Promise((_, reject) => (refuse = reject)) });
  await open();
  fireEvent.click(add());
  fireEvent.click(row("Météo"));
  await act(async () => refuse("noRoom"));
  expect(screen.queryByText("Pas de place sur cet écran")).toBeNull();
});

test("a new opening starts afresh, shows again with its count and may add again", async () => {
  // The add stays pending, as while Rust closes the gallery.
  answer(fixture, { gallery_add: () => new Promise(() => undefined) });
  const field = await open();
  await waitFor(() => expect(callsTo("show_gallery")).toHaveLength(1));
  fireEvent.change(field, { target: { value: "meteo" } });
  fireEvent.click(add());
  act(() => handlers.get(GALLERY_EVENT)?.({ payload: { count: 1 } }));
  await waitFor(() => expect(callsTo("show_gallery")).toHaveLength(2));
  expect(callsTo("show_gallery")[1]).toEqual(["show_gallery", { count: 1 }]);
  expect((screen.getByRole("combobox") as HTMLInputElement).value).toBe("");
  expect(document.activeElement).toBe(screen.getByRole("combobox"));
  expect(title()).toBe("Horloge");
  fireEvent.click(add());
  expect(callsTo("gallery_add")).toHaveLength(2);
});

test("Escape closes the gallery, wherever the focus is", async () => {
  const field = await open();
  fireEvent.keyDown(field, { key: "Escape" });
  field.blur();
  fireEvent.keyDown(document.body, { key: "Escape" });
  expect(callsTo("close_gallery")).toEqual([["close_gallery"], ["close_gallery"]]);
});

test("an installed widget says who made it, and shows its icon and name in a tile of its size", async () => {
  await open();
  fireEvent.click(row("Compte à rebours"));
  expect(screen.getByText("Les jours qui restent avant une date.")).toBeTruthy();
  expect(screen.getByText("Par Camille")).toBeTruthy();
  fireEvent.click(size("2×1"));
  const card = tile().querySelector(".berth-tile") as HTMLElement;
  expect(card.textContent).toBe("Compte à rebours");
  expect([card.style.width, card.style.height]).toEqual(["298px", "150px"]);
  expect(card.querySelector("path")?.getAttribute("d")).toBe(fixture.external.find((widget) => widget.id === "countdown")?.icon);
  expect(document.querySelector("iframe")).toBeNull();
});

test("a widget without an author has no such line", async () => {
  answer(withCountdown({ author: null }));
  await open();
  fireEvent.click(row("Compte à rebours"));
  expect(screen.getByText("Les jours qui restent avant une date.")).toBeTruthy();
  expect(screen.queryByText(/^Par /)).toBeNull();
});

test("the chosen widget uninstalled, the first of the list takes its place", async () => {
  await open();
  fireEvent.click(row("Compte à rebours"));
  act(() => handlers.get("berth://snapshot")?.({ payload: { ...fixture, external: [] } }));
  await waitFor(() => expect(title()).toBe("Horloge"));
  expect(chosen()).toEqual([row("Horloge")]);
  expect(pressed()).toEqual(["1×1"]);
});

test("the preview is inert and wears the widgets' transparency and the theme", async () => {
  const worn = { ...fixture.settings.worn, widgets: 60 };
  answer({ ...fixture, settings: { ...fixture.settings, worn, theme: "light" } });
  await open();
  expect(stage().hasAttribute("inert")).toBe(true);
  expect(stage().classList.contains("berth-fade")).toBe(true);
  expect(stage().style.getPropertyValue("--t")).toBe("0.6");
  expect(stage().dataset).toMatchObject({ fade: "far", theme: "light" });
  // The root is the window's, not a widget's.
  expect(document.documentElement.hasAttribute("data-fade")).toBe(false);
});

test("the preview shows the sample and asks Rust for nothing", async () => {
  await open();
  fireEvent.click(row("Musique"));
  await waitFor(() => expect(tile().innerHTML).toContain(SAMPLE_COVER.url.slice(0, 40)));
  for (const { name } of registry) fireEvent.click(row(name));
  await act(async () => undefined);
  expect(callsTo("media_art")).toHaveLength(0);
  expect(callsTo("widget_action")).toHaveLength(0);
});

test("a widget that fails to draw gives its icon and name, and the gallery lives", async () => {
  const quiet = vi.spyOn(console, "error").mockImplementation(() => undefined);
  const weather = registry.find((manifest) => manifest.kind === "weather");
  const sample = vi.spyOn(weather as { sample: (now: Date) => unknown }, "sample").mockImplementation(() => {
    throw new Error("broken");
  });
  await open();
  fireEvent.click(row("Météo"));
  expect(tile().textContent).toBe("Météo");
  fireEvent.click(row("Horloge"));
  expect(tile().querySelector(".berth-gallery-named")).toBeNull();
  sample.mockRestore();
  quiet.mockRestore();
});

test("the stage shows the screen's wallpaper, asked at each opening, or its plain ground", async () => {
  const wallpapers = ["data:image/png;base64,AA", null];
  answer(fixture, { gallery_wallpaper: () => Promise.resolve(wallpapers.shift()) });
  await open();
  await waitFor(() => expect(stage().querySelector(".berth-gallery-wall")?.getAttribute("src")).toBe("data:image/png;base64,AA"));
  act(() => handlers.get(GALLERY_EVENT)?.({ payload: { count: 1 } }));
  await waitFor(() => expect(stage().querySelector(".berth-gallery-wall")).toBeNull());
  expect(callsTo("gallery_wallpaper")).toHaveLength(2);
});

test("the tile is scaled down to the stage, never up", async () => {
  const room = { width: 566, height: 178 };
  vi.spyOn(Element.prototype, "clientWidth", "get").mockImplementation(() => room.width);
  vi.spyOn(Element.prototype, "clientHeight", "get").mockImplementation(() => room.height);
  await open();
  expect(tile().style.zoom).toBe("1");
  fireEvent.click(size("2×2"));
  expect(Number(tile().style.zoom)).toBeCloseTo(150 / 314);
  vi.restoreAllMocks();
});

test.each([
  ["at the end of its exit", "system", "berth://popup-out", 7],
  ["at once without motion", "none", "berth://gallery-closed", undefined],
])("the card leaves the hidden window %s, and the next opening brings it back", async (_when, motion, event, payload) => {
  answer({ ...fixture, settings: { ...fixture.settings, motion } }, { gallery_wallpaper: () => Promise.resolve("data:image/png;base64,AA") });
  await open();
  fireEvent.click(row("Musique"));
  fireEvent.click(size("2×2"));
  await waitFor(() => expect(document.querySelector(".berth-gallery-wall")).not.toBeNull());
  act(() => handlers.get("berth://popup-shown")?.({ payload: { x: 0, y: 0 } }));
  expect(handlers.has(GALLERY_CLOSED_EVENT)).toBe(true);
  const cleared = vi.spyOn(globalThis, "clearInterval");
  act(() => handlers.get(event)?.({ payload }));
  // The exit is still played by the card.
  if (motion === "system") expect(screen.queryByRole("combobox", { hidden: true })).not.toBeNull();
  await waitFor(() => expect(document.querySelector(".berth-gallery")).toBeNull());
  // The music sample's timer went with it.
  expect(cleared).toHaveBeenCalled();
  cleared.mockRestore();
  act(() => handlers.get(GALLERY_EVENT)?.({ payload: { count: 1 } }));
  expect(title()).toBe("Horloge");
  await waitFor(() => expect(callsTo("gallery_wallpaper")).toHaveLength(2));
});

test("with motion, a closing gallery plays its exit before it goes, and one reopened meanwhile stays", async () => {
  answer({ ...fixture, settings: { ...fixture.settings, motion: "system" } });
  await open();
  act(() => handlers.get("berth://popup-shown")?.({ payload: { x: 0, y: 0 } }));
  act(() => handlers.get(GALLERY_CLOSED_EVENT)?.({ payload: undefined }));
  expect(document.querySelector(".berth-gallery")).not.toBeNull();
  act(() => handlers.get("berth://popup-out")?.({ payload: 7 }));
  act(() => handlers.get(GALLERY_EVENT)?.({ payload: { count: 1 } }));
  await act(async () => new Promise((done) => setTimeout(done, 250)));
  expect(document.querySelector(".berth-gallery")).not.toBeNull();
});

test("« Installer un fichier .zip… » opens the settings to install, then closes the gallery", async () => {
  await open();
  await act(async () => fireEvent.click(screen.getByRole("button", { name: "Installer un fichier .zip…" })));
  const sent = invoke.mock.calls.filter(([name]) => name === "open_settings" || name === "close_gallery");
  expect(sent).toEqual([["open_settings", { page: "widgets", target: "install" }], ["close_gallery"]]);
});

test("adding a widget that needs an agreement opens the question in the settings; a refusal does not", async () => {
  const asking = withCountdown({ access: { program: "jeu.exe", settings: [], version: null }, allowed: false, program: { state: "idle" } });
  answer(asking, noRoom);
  await open();
  fireEvent.click(row("Compte à rebours"));
  await act(async () => fireEvent.click(add()));
  expect(callsTo("open_settings")).toEqual([]);
  answer(asking);
  await act(async () => fireEvent.click(add()));
  expect(callsTo("open_settings")).toEqual([["open_settings", { page: "widgets", target: { allow: "countdown" } }]]);
});
