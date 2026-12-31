// @vitest-environment jsdom
import { manifestFor } from "@berth/widgets";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";
import type { MediaState, SettingsView, Snapshot, TileView } from "../../lib/snapshot";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));

import { ContextMenu } from "./ContextMenu";
import menuCss from "./menu.css?inline";

const BRUXELLES = { name: "Bruxelles", region: "Bruxelles-Capitale", latitude: 50.85, longitude: 4.35 };
const PLAYING: MediaState = { title: "Titre", artist: "Artiste", playing: true, positionMs: 0, durationMs: 1000, artId: null };

/** The fixture with `settings` changes and top-level `changes` applied. */
function snapshotWith(settings: Partial<SettingsView> = {}, changes: Partial<Snapshot> = {}): Snapshot {
  const base = fixture as Snapshot;
  return { ...base, ...changes, settings: { ...base.settings, ...settings } };
}

/** A tile of `kind`, id 7, 1×1 of the three usual sizes, with room to grow to 2×1 only unless `changes` say otherwise. */
const tileOf = (kind: string, changes: Partial<TileView> = {}): TileView => ({
  id: 7,
  kind,
  size: "1x1",
  sizes: ["1x1", "2x1", "2x2"],
  canGrow: ["1x1", "2x1"],
  resizable: true,
  ...changes,
});

/** Draws the menu of `tile` over `snapshot`. */
const draw = (tile: TileView, snapshot: Snapshot = snapshotWith()) => render(<ContextMenu tile={tile} snapshot={snapshot} />);

beforeEach(() => {
  invoke.mockReset();
  invoke.mockResolvedValue(undefined);
});

afterEach(cleanup);

/** Names of the commands sent so far, in order. */
const sent = () => invoke.mock.calls.map((call) => call[0]);

test("the header shows the widget's icon, name and source line", () => {
  const { container } = draw(tileOf("weather"), snapshotWith({ place: BRUXELLES }));
  expect(screen.getByText("Météo")).toBeTruthy();
  expect(screen.getByText("Bruxelles · Open-Meteo")).toBeTruthy();
  expect(container.querySelector(".berth-menu-head path")?.getAttribute("d")).toBe(manifestFor("weather")?.glyph);
});

test("the sizes read 1×1, 2×1, 2×2 and the current one is checked", () => {
  draw(tileOf("clock", { size: "2x1" }));
  const sizes = within(screen.getByRole("group", { name: "Taille" })).getAllByRole("menuitemradio");
  expect(sizes.map((size) => size.textContent)).toEqual(["1×1", "2×1", "2×2"]);
  expect(sizes.map((size) => size.getAttribute("aria-checked"))).toEqual(["false", "true", "false"]);
  // A menu may own only menu items, groups and separators: the segment is a group of menuitemradio.
  expect(screen.queryByRole("radiogroup")).toBeNull();
});

test("a size without room is disabled and says « Pas de place sur cet écran »", () => {
  draw(tileOf("clock"));
  const large = screen.getByRole("menuitemradio", { name: "2×2" });
  expect(large.getAttribute("aria-disabled")).toBe("true");
  expect(large.getAttribute("title")).toBe("Pas de place sur cet écran");
  fireEvent.click(large);
  expect(sent()).toEqual([]);
});

test("the tile's sizes are offered in the order the core gives them", () => {
  draw(tileOf("system", { sizes: ["2x4", "1x1", "1x4"] }));
  expect(screen.getAllByRole("menuitemradio").map((size) => size.textContent)).toEqual(["2×4", "1×1", "1×4"]);
});

test("choosing a size sends widget_resize, then closes", () => {
  draw(tileOf("clock"));
  fireEvent.click(screen.getByRole("menuitemradio", { name: "2×1" }));
  expect(invoke.mock.calls).toEqual([["widget_resize", { id: 7, size: "2x1" }], ["close_menu"]]);
});

test("choosing the current size only closes", () => {
  draw(tileOf("clock"));
  fireEvent.click(screen.getByRole("menuitemradio", { name: "1×1" }));
  expect(sent()).toEqual(["close_menu"]);
});

test("the weather section changes the city", async () => {
  draw(tileOf("weather"), snapshotWith({ place: BRUXELLES }));
  const city = screen.getByRole("menuitem", { name: /Changer de ville…/ });
  expect(city.textContent).toContain("Bruxelles");
  fireEvent.click(city);
  expect(invoke.mock.calls).toEqual([["open_settings", { page: "weather", highlight: true }]]);
  await vi.waitFor(() => expect(sent()).toEqual(["open_settings", "close_menu"]));
});

test("the music section follows the player", async () => {
  const { container } = draw(tileOf("music"), snapshotWith({}, { media: PLAYING }));
  const own = container.querySelector(".berth-own") as HTMLElement;
  expect(
    within(own)
      .getAllByRole("menuitem")
      .map((row) => row.textContent),
  ).toEqual(["Pause", "Piste suivante", "Piste précédente"]);
  expect(within(own).getByRole("menuitemcheckbox", { name: "Afficher dans la barre" })).toBeTruthy();
  fireEvent.click(screen.getByRole("menuitem", { name: "Pause" }));
  expect(invoke.mock.calls[0]).toEqual(["media_command", { action: "playPause" }]);
  await vi.waitFor(() => expect(sent()).toContain("close_menu"));
  cleanup();
  invoke.mockClear();

  draw(tileOf("music"), snapshotWith({}, { media: { ...PLAYING, playing: false } }));
  expect(screen.getByRole("menuitem", { name: "Lecture" })).toBeTruthy();
  cleanup();

  draw(tileOf("music"), snapshotWith({}, { media: null }));
  const rows = ["Lecture", "Piste suivante", "Piste précédente"].map((name) => screen.getByRole("menuitem", { name }));
  expect(rows.map((row) => row.getAttribute("aria-disabled"))).toEqual(["true", "true", "true"]);
  rows.forEach((row) => fireEvent.click(row));
  expect(sent()).toEqual([]);
});

test("the League section switches the queue in the row", () => {
  draw(tileOf("lol"));
  const queue = screen.getByRole("group", { name: "File" });
  const options = within(queue).getAllByRole("menuitemradio");
  expect(options.map((option) => option.textContent)).toEqual(["Solo", "Flex"]);
  expect(options.map((option) => option.getAttribute("aria-checked"))).toEqual(["true", "false"]);
  fireEvent.click(within(queue).getByRole("menuitemradio", { name: "Flex" }));
  expect(invoke.mock.calls).toEqual([["set_lol_queue", { queue: "flex" }]]);
  expect(sent()).not.toContain("close_menu");
});

test("« Afficher dans la barre » toggles the kind, added last, and the menu stays", () => {
  draw(tileOf("system"), snapshotWith({ barWidgets: ["music"] }));
  const toggle = screen.getByRole("menuitemcheckbox", { name: "Afficher dans la barre" });
  expect(toggle.getAttribute("aria-checked")).toBe("false");
  fireEvent.click(toggle);
  expect(invoke.mock.calls).toEqual([["set_bar_widgets", { kinds: ["music", "system"] }]]);
  expect(sent()).not.toContain("close_menu");
});

test("the accent-washed section appears only for a widget that has one", () => {
  const weather = draw(tileOf("weather"));
  expect(weather.container.querySelector(".berth-own")).not.toBeNull();
  cleanup();
  for (const kind of ["clock", "calendar"]) {
    const { container } = draw(tileOf(kind));
    expect(container.querySelector(".berth-own")).toBeNull();
    expect(screen.getAllByRole("menuitem").filter((row) => row.textContent?.startsWith("Réglages de"))).toEqual([]);
    cleanup();
  }
});

test("« Réglages de Avions… » opens the aircraft page", async () => {
  draw(tileOf("aircraft"));
  fireEvent.click(screen.getByRole("menuitem", { name: "Réglages de Avions…" }));
  expect(invoke.mock.calls).toEqual([["open_settings", { page: "aircraft", highlight: true }]]);
  await vi.waitFor(() => expect(sent()).toEqual(["open_settings", "close_menu"]));
});

test("every entry that opens a widget page asks settings to light its card", async () => {
  for (const [kind, name, page] of [
    ["weather", /^Réglages de Météo…$/, "weather"],
    ["aircraft", /^Régler le lieu et le rayon…/, "aircraft"],
    ["lol", /^Réglages de League of Legends…$/, "lol"],
  ] as const) {
    draw(tileOf(kind));
    fireEvent.click(screen.getByRole("menuitem", { name }));
    expect(invoke.mock.calls).toEqual([["open_settings", { page, highlight: true }]]);
    await vi.waitFor(() => expect(sent()).toEqual(["open_settings", "close_menu"]));
    cleanup();
    invoke.mockClear();
  }
});

test("Dupliquer sends widget_duplicate with the tile id, then closes", async () => {
  invoke.mockImplementation((name: string) => Promise.resolve(name === "widget_duplicate" ? 8 : undefined));
  draw(tileOf("clock"));
  fireEvent.click(screen.getByRole("menuitem", { name: "Dupliquer" }));
  await vi.waitFor(() => expect(invoke.mock.calls).toEqual([["widget_duplicate", { id: 7 }], ["close_menu"]]));
});

test("a Dupliquer refused for lack of room says so and the menu stays", async () => {
  invoke.mockImplementation((name: string) => (name === "widget_duplicate" ? Promise.reject("noRoom") : Promise.resolve()));
  draw(tileOf("clock"));
  const duplicate = screen.getByRole("menuitem", { name: /Dupliquer/ });
  fireEvent.click(duplicate);
  await vi.waitFor(() => expect(duplicate.textContent).toContain("Pas de place sur cet écran"));
  expect(sent()).toEqual(["widget_duplicate"]);
});

test("a double click on Dupliquer makes one copy", async () => {
  invoke.mockImplementation((name: string) => Promise.resolve(name === "widget_duplicate" ? 8 : undefined));
  draw(tileOf("clock"));
  const duplicate = screen.getByRole("menuitem", { name: "Dupliquer" });
  fireEvent.click(duplicate);
  fireEvent.click(duplicate);
  await vi.waitFor(() => expect(sent()).toEqual(["widget_duplicate", "close_menu"]));
});

test("after a refusal for lack of room, Dupliquer can be tried again", async () => {
  invoke.mockImplementation((name: string) => (name === "widget_duplicate" ? Promise.reject("noRoom") : Promise.resolve()));
  draw(tileOf("clock"));
  const duplicate = screen.getByRole("menuitem", { name: /Dupliquer/ });
  fireEvent.click(duplicate);
  await vi.waitFor(() => expect(duplicate.textContent).toContain("Pas de place sur cet écran"));
  fireEvent.click(duplicate);
  await vi.waitFor(() => expect(sent()).toEqual(["widget_duplicate", "widget_duplicate"]));
});

test("Ajouter un widget… opens the gallery on the tile's screen before closing", async () => {
  draw(tileOf("clock"));
  fireEvent.click(screen.getByRole("menuitem", { name: "Ajouter un widget…" }));
  expect(invoke.mock.calls).toEqual([["open_widget_gallery", { at: { kind: "tile", id: 7 } }]]);
  await vi.waitFor(() => expect(invoke.mock.calls).toEqual([["open_widget_gallery", { at: { kind: "tile", id: 7 } }], ["close_menu"]]));
});

test("the lock is a checkbox with a switch", () => {
  draw(tileOf("clock"));
  const lock = screen.getByRole("menuitemcheckbox", { name: "Verrouiller la disposition" });
  expect(lock.getAttribute("aria-checked")).toBe("false");
  expect(lock.querySelector(".berth-menu-switch")).not.toBeNull();
  fireEvent.click(lock);
  expect(invoke.mock.calls).toEqual([["set_locked", { locked: true }]]);
  cleanup();

  draw(tileOf("clock"), snapshotWith({ locked: true }));
  expect(screen.getByRole("menuitemcheckbox", { name: "Verrouiller la disposition" }).getAttribute("aria-checked")).toBe("true");
  expect(screen.queryByText(/Déverrouiller/)).toBeNull();
  expect(sent()).not.toContain("close_menu");
});

test("Retirer ce widget is a danger row, disabled while locked", () => {
  draw(tileOf("clock"));
  const remove = screen.getByRole("menuitem", { name: "Retirer ce widget" });
  expect(remove.getAttribute("data-tone")).toBe("danger");
  fireEvent.click(remove);
  expect(invoke.mock.calls).toEqual([["widget_remove", { id: 7 }], ["close_menu"]]);
  cleanup();
  invoke.mockClear();

  draw(tileOf("clock"), snapshotWith({ locked: true }));
  const locked = screen.getByRole("menuitem", { name: "Retirer ce widget" });
  expect(locked.getAttribute("aria-disabled")).toBe("true");
  fireEvent.click(locked);
  expect(sent()).not.toContain("widget_remove");
});

test("no « Quitter Berth » and no « Réglages… »", () => {
  draw(tileOf("weather"));
  expect(screen.queryByText("Quitter Berth")).toBeNull();
  expect(screen.queryByText("Réglages…")).toBeNull();
});

test("↑ ↓ walk the rows, ← → stay inside a segment, Escape closes", () => {
  draw(tileOf("lol", { canGrow: ["1x1", "2x1", "2x2"] }));
  const small = screen.getByRole("menuitemradio", { name: "1×1" });
  expect(document.activeElement).toBe(small);
  fireEvent.keyDown(small, { key: "ArrowDown" });
  const solo = screen.getByRole("menuitemradio", { name: "Solo" });
  expect(document.activeElement).toBe(solo);
  fireEvent.keyDown(solo, { key: "ArrowRight" });
  expect(document.activeElement).toBe(screen.getByRole("menuitemradio", { name: "Flex" }));
  fireEvent.keyDown(document.activeElement as Element, { key: "ArrowDown" });
  expect(document.activeElement).toBe(screen.getByRole("menuitem", { name: "Réglages de League of Legends…" }));
  fireEvent.keyDown(document.activeElement as Element, { key: "ArrowUp" });
  fireEvent.keyDown(document.activeElement as Element, { key: "ArrowUp" });
  expect(document.activeElement).toBe(small);
  // ← and → wrap inside « Taille »: → on the last size stays in the segment.
  const large = screen.getByRole("menuitemradio", { name: "2×2" });
  fireEvent.keyDown(small, { key: "ArrowLeft" });
  expect(document.activeElement).toBe(large);
  fireEvent.keyDown(large, { key: "ArrowRight" });
  expect(screen.getByRole("group", { name: "Taille" }).contains(document.activeElement)).toBe(true);
  // ↑ from the first stop wraps to the last row.
  fireEvent.keyDown(document.activeElement as Element, { key: "ArrowUp" });
  expect(document.activeElement).toBe(screen.getByRole("menuitem", { name: "Retirer ce widget" }));
  expect(sent()).toEqual([]);
  fireEvent.keyDown(document.activeElement as Element, { key: "Escape" });
  expect(sent()).toEqual(["close_menu"]);
});

test("Enter in the segment chooses the focused size", () => {
  draw(tileOf("clock"));
  fireEvent.keyDown(screen.getByRole("menuitemradio", { name: "1×1" }), { key: "ArrowRight" });
  fireEvent.keyDown(screen.getByRole("menuitemradio", { name: "2×1" }), { key: "Enter" });
  expect(sent()).toEqual(["widget_resize", "close_menu"]);
});

test("an unknown kind shows its kind and only its current size", () => {
  draw(tileOf("notes", { size: "2x1", sizes: ["2x1"], canGrow: ["2x1"], resizable: false }));
  expect(screen.getByText("notes")).toBeTruthy();
  expect(screen.getByText("Widget indisponible")).toBeTruthy();
  expect(screen.getAllByRole("menuitemradio").map((size) => size.textContent)).toEqual(["2×1"]);
});

test("a tile at a size it is not offered checks none and keeps its focus stop on the first", () => {
  draw(tileOf("countdown", { size: "3x3" }));
  const sizes = within(screen.getByRole("group", { name: "Taille" })).getAllByRole("menuitemradio");
  expect(sizes.map((size) => size.getAttribute("aria-checked"))).toEqual(["false", "false", "false"]);
  expect(sizes.filter((size) => size.tabIndex === 0).map((size) => size.textContent)).toEqual(["1×1"]);
});

test("when the focus stop's size is no longer offered, the first one takes it", () => {
  const tile = tileOf("countdown", { size: "2x2" });
  const { rerender } = draw(tile);
  rerender(<ContextMenu tile={{ ...tile, size: "1x1", sizes: ["1x1", "2x1"] }} snapshot={snapshotWith()} />);
  const stops = within(screen.getByRole("group", { name: "Taille" }))
    .getAllByRole("menuitemradio")
    .filter((size) => size.tabIndex === 0);
  expect(stops.map((size) => size.textContent)).toEqual(["1×1"]);
});

/** The body of the first rule whose selector is exactly `selector`. */
const rule = (selector: string) => {
  const at = menuCss.indexOf(`${selector} {`);
  return at < 0 ? "" : menuCss.slice(at, menuCss.indexOf("}", at));
};

test("the card, the own section and the danger row wear the mockup's styles", () => {
  const card = rule(".berth-menu.berth-tile-menu");
  expect(card).toMatch(/min-width:\s*268px/);
  expect(card).toMatch(/max-width:\s*280px/);
  expect(card).toMatch(/width:\s*max-content/);
  const own = rule(".berth-own");
  expect(own).toContain("color-mix(in oklab, var(--at-coral) 8%, transparent)");
  expect(own).toContain("color-mix(in oklab, var(--at-coral) 20%, transparent)");
  expect(menuCss).toMatch(/\.berth-mi\[data-tone="danger"\][^{]*\{[^}]*var\(--danger-text\)/);
  expect(menuCss).not.toContain("272px");
  // Lot D draws the header in the bar's panel: it is never scoped to the tile menu.
  expect(menuCss).not.toMatch(/\.berth-tile-menu[^{]*\.berth-menu-head/);
});

test("six sizes fit the card: their buttons drop the padding the settings' segments have", () => {
  // `.berth-seg button` of controls.css is in the same bundle, loaded later: only a stronger selector wins.
  expect(rule(".berth-menu .berth-seg-size button")).toMatch(/padding:\s*0;/);
});

/** The fixture whose countdown offers its unit in the menu, set to weeks. */
function withUnitInMenu(): Snapshot {
  const base = snapshotWith();
  const external = base.external.map((widget) => ({
    ...widget,
    settings: widget.settings.map((setting) => (setting.id === "unit" ? { ...setting, menu: true } : setting)),
    values: { ...widget.values, unit: "weeks" },
  }));
  return { ...base, external };
}

test("an external widget's choice is in its menu, checked on its value, and sets it", () => {
  draw(tileOf("countdown"), withUnitInMenu());
  expect(screen.getByText("Compte à rebours")).toBeTruthy();
  const units = within(screen.getByRole("group", { name: "Unité" })).getAllByRole("menuitemradio");
  expect(units.map((unit) => [unit.textContent, unit.getAttribute("aria-checked")])).toEqual([
    ["Jours", "false"],
    ["Semaines", "true"],
  ]);
  fireEvent.click(screen.getByRole("menuitemradio", { name: "Jours" }));
  expect(invoke.mock.calls).toEqual([["external_set", { widget: "countdown", key: "unit", value: "days" }]]);
});

test("an external widget with settings opens them from its tile menu", async () => {
  draw(tileOf("countdown"));
  fireEvent.click(screen.getByRole("menuitem", { name: "Réglages de Compte à rebours…" }));
  expect(invoke.mock.calls).toEqual([["open_settings", { page: "widgets", highlight: true, target: { external: "countdown" } }]]);
  await vi.waitFor(() => expect(sent()).toEqual(["open_settings", "close_menu"]));
});

test("an external widget without settings has no such row", () => {
  const base = snapshotWith();
  draw(tileOf("countdown"), { ...base, external: base.external.map((widget) => ({ ...widget, settings: [] })) });
  expect(screen.queryByRole("menuitem", { name: /^Réglages de/ })).toBeNull();
});
