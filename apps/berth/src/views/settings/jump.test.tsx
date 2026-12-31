// @vitest-environment jsdom
import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { HIGHLIGHT_MS, parseSettingsJump, resolvePage, useTargetHighlight } from "./jump";

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

test("parseSettingsJump reads only the payload Rust sends", () => {
  expect(parseSettingsJump({ page: "weather", highlight: true })).toEqual({ page: "weather", highlight: true });
  expect(parseSettingsJump({ page: "lol", highlight: false })).toEqual({ page: "lol", highlight: false });
  expect(parseSettingsJump("widgets")).toBeNull();
  expect(parseSettingsJump({ page: "nowhere", highlight: true })).toBeNull();
  expect(parseSettingsJump({ page: "dock" })).toBeNull();
  expect(parseSettingsJump(null)).toBeNull();
});

test("parseSettingsJump reads the target Rust adds, and drops a malformed one", () => {
  const base = { page: "widgets", highlight: true };
  expect(parseSettingsJump({ ...base, target: { external: "countdown" } })).toEqual({ ...base, target: { external: "countdown" } });
  expect(parseSettingsJump({ ...base, target: "install" })).toEqual({ ...base, target: "install" });
  for (const target of ["other", { external: 'a"b' }, { external: 1 }, { external: "a" }, { external: "a".repeat(33) }, null])
    expect(parseSettingsJump({ ...base, target })).toEqual(base);
});

test("an external target is the page of that widget", () => {
  expect(resolvePage("widgets", { external: "countdown" })).toEqual({ page: "widgets", widget: "external:countdown" });
  expect(resolvePage("widgets", "install")).toEqual({ page: "widgets", widget: undefined });
});

test("a widget's own page id resolves to its page among the widgets; any other page stays", () => {
  expect(resolvePage("weather")).toEqual({ page: "widgets", widget: "weather" });
  expect(resolvePage("aircraft")).toEqual({ page: "widgets", widget: "aircraft" });
  expect(resolvePage("lol")).toEqual({ page: "widgets", widget: "lol" });
  expect(resolvePage("mercedes")).toEqual({ page: "widgets", widget: "mercedes" });
  expect(resolvePage("widgets")).toEqual({ page: "widgets", widget: undefined });
  expect(resolvePage("dock")).toEqual({ page: "dock", widget: undefined });
});

test("a lit highlight goes out after 1.2 s and can be lit again", () => {
  expect(HIGHLIGHT_MS).toBe(1200);
  const { result } = renderHook(() => useTargetHighlight());
  act(() => result.current.light());
  expect(result.current.lit).toBe(true);
  act(() => void vi.advanceTimersByTime(1199));
  expect(result.current.lit).toBe(true);
  act(() => void vi.advanceTimersByTime(1));
  expect(result.current.lit).toBe(false);
  const key = result.current.key;
  act(() => result.current.light());
  expect(result.current.lit).toBe(true);
  expect(result.current.key).toBe(key + 1);
  act(() => void vi.advanceTimersByTime(1200));
  expect(result.current.lit).toBe(false);
});

test("an unlit highlight starts out, and clear puts a lit one out at once", () => {
  const { result } = renderHook(() => useTargetHighlight());
  expect(result.current.lit).toBe(false);
  act(() => result.current.light());
  expect(result.current.lit).toBe(true);
  act(() => result.current.clear());
  expect(result.current.lit).toBe(false);
});
