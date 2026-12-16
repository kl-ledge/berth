// @vitest-environment jsdom
import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { useNow } from "./useNow";

beforeEach(() => {
  vi.useFakeTimers({ now: new Date(2026, 11, 14, 14, 32, 10, 250) });
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

test("by default, changes on the exact minute and not before", () => {
  const { result } = renderHook(() => useNow());
  act(() => vi.advanceTimersByTime(49_749));
  expect(result.current.getMinutes()).toBe(32);
  act(() => vi.advanceTimersByTime(1));
  expect(result.current.getMinutes()).toBe(33);
  expect(result.current.getSeconds()).toBe(0);
});

test("per second, changes on each exact second", () => {
  const { result } = renderHook(() => useNow("second"));
  act(() => vi.advanceTimersByTime(750));
  expect(result.current.getSeconds()).toBe(11);
  act(() => vi.advanceTimersByTime(1000));
  expect(result.current.getSeconds()).toBe(12);
});

test("unmounting leaves no timer behind", () => {
  const { unmount } = renderHook(() => useNow("second"));
  unmount();
  expect(vi.getTimerCount()).toBe(0);
});
