// @vitest-environment jsdom
import { act, cleanup, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";

type Handler = (event: { payload: unknown }) => void;
const handlers = new Map<string, Handler>();
/** The search window's own event listeners, by event name. */
const windowEvents = new Map<string, Handler>();
const invoke = vi.fn();
/** What `search_glass` answers: whether Rust put the acrylic behind the window. */
let glass = false;

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, h: Handler) => {
    handlers.set(name, h);
    return Promise.resolve(() => undefined);
  },
}));
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({
    listen: (name: string, h: Handler) => {
      windowEvents.set(name, h);
      return Promise.resolve(() => undefined);
    },
  }),
}));

import { SearchWindow } from "./SearchWindow";

const snapshotUnder = (surface: string) => ({ ...fixture, settings: { ...fixture.settings, surface } });

beforeEach(() => {
  handlers.clear();
  windowEvents.clear();
  glass = false;
  delete document.documentElement.dataset.surface;
  invoke.mockReset();
  invoke.mockImplementation((name: string) => {
    if (name === "get_snapshot") return Promise.resolve(snapshotUnder("opaque"));
    if (name === "search_glass") return Promise.resolve(glass);
    if (name === "search_query") return Promise.resolve({ queryId: 0, top: null, groups: [] });
    return Promise.resolve(null);
  });
});

afterEach(cleanup);

const cardOf = (container: HTMLElement) => container.querySelector(".berth-search") as HTMLElement;

test("the panel takes its surface from the snapshot and follows a change", async () => {
  render(<SearchWindow />);
  await waitFor(() => expect(document.documentElement.dataset.surface).toBe("opaque"));
  act(() => handlers.get("berth://snapshot")?.({ payload: snapshotUnder("translucent") }));
  await waitFor(() => expect(document.documentElement.dataset.surface).toBe("translucent"));
});

test("the card is see-through only once Rust says the acrylic is behind it", async () => {
  glass = true;
  const { container } = render(<SearchWindow />);
  await waitFor(() => expect(cardOf(container).dataset.glass).toBe("on"));
  act(() => windowEvents.get("search-glass")?.({ payload: false }));
  expect(cardOf(container).dataset.glass).toBeUndefined();
});

test("until Rust reports the acrylic, the card is not marked as glass", async () => {
  const { container } = render(<SearchWindow />);
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("search_glass"));
  expect(cardOf(container).dataset.glass).toBeUndefined();
});
