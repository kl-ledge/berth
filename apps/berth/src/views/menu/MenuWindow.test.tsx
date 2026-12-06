// @vitest-environment jsdom
import { act, cleanup, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";

type Handler = (event: { payload: unknown }) => void;
const handlers = new Map<string, Handler>();
/** Resolves when the mocked `listen` of menu openings registers; a test replaces it to hold it back. */
let listenGate: Promise<void> = Promise.resolve();
const invoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, h: Handler) => {
    handlers.set(name, h);
    const stop = () => undefined;
    return name === "berth://menu" ? listenGate.then(() => stop) : Promise.resolve(stop);
  },
}));

import { MenuWindow } from "./MenuWindow";

beforeEach(() => {
  handlers.clear();
  listenGate = Promise.resolve();
  invoke.mockReset();
  invoke.mockImplementation((name: string) => Promise.resolve(name === "get_snapshot" ? fixture : undefined));
});

afterEach(cleanup);

const showCalls = () => invoke.mock.calls.filter((call) => call[0] === "show_menu");
const shows = () => showCalls().length;

test("shows itself once the tile of its URL is drawn", async () => {
  render(<MenuWindow id={3} />);
  await waitFor(() => expect(shows()).toBe(1));
  expect(showCalls()[0]).toEqual(["show_menu", { id: 3 }]);
  expect(screen.getByRole("menuitemradio", { name: "Large" }).getAttribute("aria-checked")).toBe("true");
});

test("asks to be shown only once it listens for openings", async () => {
  let ready: () => void = () => undefined;
  listenGate = new Promise<void>((resolve) => (ready = resolve));
  render(<MenuWindow id={3} />);
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("get_snapshot"));
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(shows()).toBe(0);
  await act(async () => ready());
  await waitFor(() => expect(shows()).toBe(1));
});

test("an opening lost during the first load is answered by Rust's re-emit, then shown", async () => {
  // Rust had a second right-click (tile 1) while the view still loaded tile 3: it answers
  // show_menu(3) by sending the pending id again instead of showing.
  invoke.mockImplementation((name: string, args?: { id: number }) => {
    if (name === "get_snapshot") return Promise.resolve(fixture);
    if (name === "show_menu" && args?.id === 3) setTimeout(() => act(() => handlers.get("berth://menu")?.({ payload: 1 })), 0);
    return Promise.resolve(undefined);
  });
  render(<MenuWindow id={3} />);
  await waitFor(() => expect(showCalls().map((call) => call[1])).toEqual([{ id: 3 }, { id: 1 }]));
  expect(screen.getByRole("menuitemradio", { name: "Petite" }).getAttribute("aria-checked")).toBe("true");
});

test("an opening for another tile redraws before showing again", async () => {
  render(<MenuWindow id={3} />);
  await waitFor(() => expect(shows()).toBe(1));
  invoke.mockClear();
  const checkedWhenShown: (string | null)[] = [];
  invoke.mockImplementation((name: string) => {
    if (name === "show_menu") {
      checkedWhenShown.push(screen.getByRole("menuitemradio", { name: "Petite" }).getAttribute("aria-checked"));
    }
    return Promise.resolve(undefined);
  });
  act(() => handlers.get("berth://menu")?.({ payload: 1 }));
  // Tile 1 is small: the menu already says so when it is shown.
  await waitFor(() => expect(checkedWhenShown).toEqual(["true"]));
});

test("opening the same tile again shows it again", async () => {
  render(<MenuWindow id={3} />);
  await waitFor(() => expect(shows()).toBe(1));
  act(() => handlers.get("berth://menu")?.({ payload: 3 }));
  await waitFor(() => expect(shows()).toBe(2));
});
