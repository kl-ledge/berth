// @vitest-environment jsdom
import { act, renderHook, waitFor } from "@testing-library/react";
import { beforeEach, expect, test, vi } from "vitest";
import fixture from "../../../../crates/berth-core/tests/fixtures/snapshot.json";
import type { Snapshot } from "./snapshot";

type Handler = (event: { payload: unknown }) => void;
let handler: Handler | undefined;
const invoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (_name: string, h: Handler) => {
    handler = h;
    return Promise.resolve(() => undefined);
  },
}));

import { useSnapshot } from "./useSnapshot";

beforeEach(() => {
  handler = undefined;
  invoke.mockReset();
});

test("returns the initial snapshot", async () => {
  invoke.mockResolvedValue(fixture);
  const { result } = renderHook(() => useSnapshot());
  await waitFor(() => expect(result.current).not.toBeNull());
  expect(result.current?.tiles).toHaveLength(5);
});

test("an event that arrived first wins over the slower get_snapshot", async () => {
  const newer = { ...fixture, appVersion: "9.9.9" } as Snapshot;
  let resolve: (value: unknown) => void = () => undefined;
  invoke.mockReturnValue(new Promise((r) => (resolve = r)));
  const { result } = renderHook(() => useSnapshot());
  await waitFor(() => expect(handler).toBeDefined());
  act(() => handler?.({ payload: newer }));
  await act(async () => resolve(fixture));
  expect(result.current?.appVersion).toBe("9.9.9");
});

test("a rejected get_snapshot is logged and leaves null", async () => {
  const log = vi.spyOn(console, "error").mockImplementation(() => undefined);
  invoke.mockRejectedValue(new Error("boom"));
  const { result } = renderHook(() => useSnapshot());
  await waitFor(() => expect(log).toHaveBeenCalled());
  expect(result.current).toBeNull();
  log.mockRestore();
});

test("an invalid event payload is logged, not dropped silently", async () => {
  const log = vi.spyOn(console, "error").mockImplementation(() => undefined);
  invoke.mockReturnValue(new Promise(() => undefined));
  const { result } = renderHook(() => useSnapshot());
  await waitFor(() => expect(handler).toBeDefined());
  act(() => handler?.({ payload: { bogus: true } }));
  expect(log).toHaveBeenCalledWith("invalid snapshot rejected", { bogus: true });
  expect(result.current).toBeNull();
  log.mockRestore();
});

test("an invalid get_snapshot reply is logged, not dropped silently", async () => {
  const log = vi.spyOn(console, "error").mockImplementation(() => undefined);
  invoke.mockResolvedValue({ bogus: 1 });
  const { result } = renderHook(() => useSnapshot());
  await waitFor(() => expect(log).toHaveBeenCalledWith("invalid snapshot rejected", { bogus: 1 }));
  expect(result.current).toBeNull();
  log.mockRestore();
});
