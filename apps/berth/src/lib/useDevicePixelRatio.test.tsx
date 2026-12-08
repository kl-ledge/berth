// @vitest-environment jsdom
import { act, renderHook } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { useDevicePixelRatio } from "./useDevicePixelRatio";

/** The `change` listeners of each media query asked for, by query. */
const listeners = new Map<string, () => void>();

function setRatio(ratio: number) {
  Object.defineProperty(window, "devicePixelRatio", { configurable: true, value: ratio });
}

window.matchMedia = vi.fn((query: string) => ({
  media: query,
  addEventListener: (_: string, listener: () => void) => listeners.set(query, listener),
  removeEventListener: () => listeners.delete(query),
})) as unknown as typeof window.matchMedia;

afterEach(() => {
  listeners.clear();
  setRatio(1);
});

test("reads the screen's ratio", () => {
  setRatio(1.25);
  const { result } = renderHook(() => useDevicePixelRatio());
  expect(result.current).toBe(1.25);
});

test("follows the window to a screen at another scale", () => {
  setRatio(1);
  const { result } = renderHook(() => useDevicePixelRatio());
  expect([...listeners.keys()]).toEqual(["(resolution: 1dppx)"]);

  setRatio(1.5);
  act(() => listeners.get("(resolution: 1dppx)")?.());
  expect(result.current).toBe(1.5);
  expect([...listeners.keys()]).toEqual(["(resolution: 1.5dppx)"]);
});
