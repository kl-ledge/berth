// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { registry } from "@berth/widgets";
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

import { GALLERY_EVENT, GalleryWindow } from "./GalleryWindow";

beforeEach(() => {
  handlers.clear();
  invoke.mockReset();
  invoke.mockImplementation((name: string) => Promise.resolve(name === "get_snapshot" ? fixture : undefined));
});

afterEach(cleanup);

const callsTo = (name: string) => invoke.mock.calls.filter((call) => call[0] === name);
/** Berth's eleven widgets, the installed one that is not in error, then « Un autre widget ». */
const CARDS = 13;
const cards = () => screen.getAllByRole("group");

test("lists one card per widget with its name, description and Ajouter", async () => {
  render(<GalleryWindow count={0} />);
  await waitFor(() => expect(cards()).toHaveLength(CARDS));
  expect(registry).toHaveLength(11);
  const names = [...registry.map((m) => m.name), "Compte à rebours", "Un autre widget"];
  expect(cards().map((card) => within(card).getByRole("heading").textContent)).toEqual(names);
  registry.forEach((manifest, i) => expect(within(cards()[i] as HTMLElement).getByText(manifest.description)).toBeTruthy());
  expect(screen.getAllByRole("button", { name: "Ajouter" })).toHaveLength(12);
  expect(screen.getByText("Ajouter un widget")).toBeTruthy();
  expect(screen.getByText("Il se place sur la première case libre")).toBeTruthy();
  expect(document.querySelector(".berth-panel.berth-gallery")).not.toBeNull();
});

test("shows itself once it listens", async () => {
  render(<GalleryWindow count={0} />);
  await waitFor(() => expect(callsTo("show_gallery")).toHaveLength(1));
  expect(handlers.has(GALLERY_EVENT)).toBe(true);
  expect(handlers.has("berth://popup-shown")).toBe(true);
  expect(callsTo("show_gallery")[0]).toEqual(["show_gallery", { count: 0 }]);
});

test("the first Ajouter takes the focus", async () => {
  render(<GalleryWindow count={0} />);
  const first = (await screen.findAllByRole("button", { name: "Ajouter" }))[0];
  await waitFor(() => expect(document.activeElement).toBe(first));
});

test("Ajouter sends gallery_add with the kind, its smallest size and the card's rectangle", async () => {
  render(<GalleryWindow count={0} />);
  await waitFor(() => expect(cards()).toHaveLength(CARDS));
  const weather = screen.getByRole("group", { name: "Météo" });
  weather.getBoundingClientRect = () => ({ x: 183, y: 50, left: 183, top: 50, width: 147, height: 136, right: 330, bottom: 186, toJSON: () => ({}) });
  fireEvent.click(within(weather).getByRole("button", { name: "Ajouter" }));
  expect(callsTo("gallery_add")).toEqual([["gallery_add", { kind: "weather", size: "1x1", card: { x: 183, y: 50, width: 147, height: 136 } }]]);
});

test("a refusal shows « Pas de place sur cet écran » on that card and keeps the gallery", async () => {
  invoke.mockImplementation((name: string) => {
    if (name === "get_snapshot") return Promise.resolve(fixture);
    return name === "gallery_add" ? Promise.reject("noRoom") : Promise.resolve(undefined);
  });
  render(<GalleryWindow count={0} />);
  await waitFor(() => expect(cards()).toHaveLength(CARDS));
  const weather = screen.getByRole("group", { name: "Météo" });
  await act(async () => fireEvent.click(within(weather).getByRole("button", { name: "Ajouter" })));
  expect(within(weather).getByRole("status").textContent).toBe("Pas de place sur cet écran");
  expect(within(screen.getByRole("group", { name: "Horloge" })).getByRole("status").textContent).toBe("");
  expect(callsTo("close_gallery")).toHaveLength(0);
});

test("Escape closes the gallery", async () => {
  render(<GalleryWindow count={0} />);
  const first = (await screen.findAllByRole("button", { name: "Ajouter" }))[0] as HTMLElement;
  fireEvent.keyDown(first, { key: "Escape" });
  expect(callsTo("close_gallery")).toEqual([["close_gallery"]]);
});

test("a double click on Ajouter adds one tile", async () => {
  render(<GalleryWindow count={0} />);
  await waitFor(() => expect(cards()).toHaveLength(CARDS));
  const add = within(screen.getByRole("group", { name: "Météo" })).getByRole("button", { name: "Ajouter" });
  fireEvent.click(add);
  fireEvent.click(add);
  expect(callsTo("gallery_add")).toHaveLength(1);
});

test("after a refusal for lack of room, Ajouter can be tried again", async () => {
  invoke.mockImplementation((name: string) => {
    if (name === "get_snapshot") return Promise.resolve(fixture);
    return name === "gallery_add" ? Promise.reject("noRoom") : Promise.resolve(undefined);
  });
  render(<GalleryWindow count={0} />);
  await waitFor(() => expect(cards()).toHaveLength(CARDS));
  const weather = screen.getByRole("group", { name: "Météo" });
  await act(async () => fireEvent.click(within(weather).getByRole("button", { name: "Ajouter" })));
  await act(async () => fireEvent.click(within(weather).getByRole("button", { name: "Ajouter" })));
  expect(callsTo("gallery_add")).toHaveLength(2);
});

test("a new opening lets Ajouter add again", async () => {
  invoke.mockImplementation((name: string) => {
    if (name === "get_snapshot") return Promise.resolve(fixture);
    // The add stays pending, as while Rust closes the gallery.
    return name === "gallery_add" ? new Promise(() => undefined) : Promise.resolve(undefined);
  });
  render(<GalleryWindow count={0} />);
  await waitFor(() => expect(callsTo("show_gallery")).toHaveLength(1));
  fireEvent.click(within(screen.getByRole("group", { name: "Météo" })).getByRole("button", { name: "Ajouter" }));
  act(() => handlers.get(GALLERY_EVENT)?.({ payload: { count: 1 } }));
  await waitFor(() => expect(callsTo("show_gallery")).toHaveLength(2));
  fireEvent.click(within(screen.getByRole("group", { name: "Météo" })).getByRole("button", { name: "Ajouter" }));
  expect(callsTo("gallery_add")).toHaveLength(2);
});

test("Escape closes the gallery when the focus is outside the card", async () => {
  render(<GalleryWindow count={0} />);
  await screen.findAllByRole("button", { name: "Ajouter" });
  (document.activeElement as HTMLElement | null)?.blur();
  fireEvent.keyDown(document.body, { key: "Escape" });
  expect(callsTo("close_gallery")).toEqual([["close_gallery"]]);
});

test("a new opening event redraws and shows again with its count", async () => {
  invoke.mockImplementation((name: string) => {
    if (name === "get_snapshot") return Promise.resolve(fixture);
    return name === "gallery_add" ? Promise.reject("noRoom") : Promise.resolve(undefined);
  });
  render(<GalleryWindow count={0} />);
  await waitFor(() => expect(callsTo("show_gallery")).toHaveLength(1));
  const weather = screen.getByRole("group", { name: "Météo" });
  await act(async () => fireEvent.click(within(weather).getByRole("button", { name: "Ajouter" })));
  act(() => handlers.get(GALLERY_EVENT)?.({ payload: { count: 1 } }));
  await waitFor(() => expect(callsTo("show_gallery")).toHaveLength(2));
  expect(callsTo("show_gallery")[1]).toEqual(["show_gallery", { count: 1 }]);
  expect(within(screen.getByRole("group", { name: "Météo" })).getByRole("status").textContent).toBe("");
});

test("an installed widget says who made it, and is added as any other", async () => {
  render(<GalleryWindow count={0} />);
  const card = await screen.findByRole("group", { name: "Compte à rebours" });
  expect(card.querySelector(".berth-gallery-desc")?.innerHTML).toBe("Les jours qui restent avant une date.<br>Par Camille");
  fireEvent.click(within(card).getByRole("button", { name: "Ajouter" }));
  expect(callsTo("gallery_add")[0]?.[1]).toMatchObject({ kind: "countdown" });
});

test("an installed widget is added at its own smallest size", async () => {
  const external = fixture.external.map((widget) => (widget.id === "countdown" ? { ...widget, sizes: ["3x3"] } : widget));
  invoke.mockImplementation((name: string) => Promise.resolve(name === "get_snapshot" ? { ...fixture, external } : undefined));
  render(<GalleryWindow count={0} />);
  const card = await screen.findByRole("group", { name: "Compte à rebours" });
  fireEvent.click(within(card).getByRole("button", { name: "Ajouter" }));
  expect(callsTo("gallery_add")[0]?.[1]).toMatchObject({ kind: "countdown", size: "3x3" });
});

test("a widget without an author has no such line", async () => {
  const external = fixture.external.map((widget) => ({ ...widget, author: null }));
  invoke.mockImplementation((name: string) => Promise.resolve(name === "get_snapshot" ? { ...fixture, external } : undefined));
  render(<GalleryWindow count={0} />);
  const card = await screen.findByRole("group", { name: "Compte à rebours" });
  expect(card.querySelector(".berth-gallery-desc")?.innerHTML).toBe("Les jours qui restent avant une date.");
});

test("« Installer… » opens the settings to install, then closes the gallery", async () => {
  render(<GalleryWindow count={0} />);
  const card = await screen.findByRole("group", { name: "Un autre widget" });
  expect(within(card).getByText("Depuis un fichier .zip")).toBeTruthy();
  await act(async () => fireEvent.click(within(card).getByRole("button", { name: "Installer…" })));
  const sent = invoke.mock.calls.filter(([name]) => name === "open_settings" || name === "close_gallery");
  expect(sent).toEqual([["open_settings", { page: "widgets", target: "install" }], ["close_gallery"]]);
});
