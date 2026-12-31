// @vitest-environment jsdom
import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { callsTo, invoke } from "./testing";

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) as unknown }));
type Listener = (event: { payload: unknown }) => void;
const listeners = new Map<string, Set<Listener>>();
const listen = (name: string, handler: Listener) => {
  const all = listeners.get(name) ?? new Set<Listener>();
  listeners.set(name, all.add(handler));
  return Promise.resolve(() => void all.delete(handler));
};
vi.mock("@tauri-apps/api/event", () => ({ listen: (name: string, handler: Listener) => listen(name, handler) }));
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({ listen: (name: string, handler: Listener) => listen(name, handler) }),
}));

import { usePageProgram } from "./usePageProgram";

let last: unknown = null;
const told = (revision: number, data: unknown) =>
  act(() => listeners.get("berth://external-data")?.forEach((handler) => handler({ payload: { widget: "scores", revision, data } })));
const settle = () => act(() => new Promise((resolve) => setTimeout(resolve, 0)));
const open = async () => {
  const page = renderHook(({ revision }) => usePageProgram("scores", revision), { initialProps: { revision: 1 } });
  await settle();
  return page;
};

beforeEach(() => {
  last = null;
  listeners.clear();
  invoke.mockReset();
  invoke.mockImplementation((name: string) => Promise.resolve(name === "external_page_data" ? last : null));
});
afterEach(cleanup);

test("new files get none of the data of the program they replace, and the page stays open", async () => {
  last = { score: 1 };
  const page = await open();
  expect(page.result.current.data).toMatchObject({ widget: "scores", data: { score: 1 } });
  last = null;
  page.rerender({ revision: 2 });
  expect(page.result.current.data).toBeNull();
  await settle();
  told(1, { score: 2 });
  expect(page.result.current.data).toBeNull();
  told(2, { score: 3 });
  expect(page.result.current.data).toMatchObject({ widget: "scores", data: { score: 3 } });
  expect(callsTo("external_page")).toEqual([{ widget: "scores" }]);
});

test("the data of new files that comes before Berth's state says so is read once it does", async () => {
  const page = await open();
  last = { score: 3 };
  told(2, last);
  expect(page.result.current.data).toBeNull();
  page.rerender({ revision: 2 });
  await settle();
  expect(page.result.current.data).toMatchObject({ widget: "scores", data: { score: 3 } });
});
