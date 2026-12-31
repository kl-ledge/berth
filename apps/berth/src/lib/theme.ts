import { useLayoutEffect, useSyncExternalStore } from "react";
import type { ThemeChoice } from "./snapshot";

/**
 * Puts Berth's theme on the document root, where the tokens key off `data-theme`:
 * light or dark as chosen, or, for Auto or no choice yet, the one the URL's `themeset` forces, else the system's, followed as it
 * changes. Only Berth's windows change; Windows' own theme is never touched.
 * @param choice - The Theme setting from the snapshot, or `undefined` until the first one.
 * @returns A function that stops following the system (a no-op for a forced theme).
 */
export function applyTheme(choice: ThemeChoice | undefined): () => void {
  const root = document.documentElement;
  if (choice === "light" || choice === "dark") {
    root.dataset.theme = choice;
    return () => {};
  }
  const query = window.matchMedia("(prefers-color-scheme: light)");
  const apply = () => {
    root.dataset.theme = query.matches ? "light" : "dark";
  };
  apply();
  query.addEventListener("change", apply);
  return () => query.removeEventListener("change", apply);
}

/**
 * A theme the window's URL forces.
 * @param key - `theme` (the bench's) or `themeset` (the Theme setting as Rust read it when it
 * created the window, so that the first paint is right before any snapshot).
 * @returns `"light"` or `"dark"`, else `undefined`.
 */
function forcedBy(key: "theme" | "themeset"): "light" | "dark" | undefined {
  const value = new URLSearchParams(window.location.search).get(key);
  return value === "dark" || value === "light" ? value : undefined;
}

/**
 * The theme the window's URL says the Theme setting forced when Rust created it.
 * @returns `"light"` or `"dark"`, else `undefined` (Auto: follow the system).
 */
export function initialTheme(): "light" | "dark" | undefined {
  return forcedBy("themeset");
}

/**
 * Puts the theme on the root at boot, before React mounts. A theme the URL forces is
 * written as is; under Auto the system's theme of the moment is written once, without
 * following it: the root's `useRootTheme` subscribes before the first paint, and only
 * that subscription ends when the setting changes.
 */
export function bootTheme(): void {
  applyTheme(initialTheme())();
}

/**
 * Keeps the window's root in the theme the setting asks for, the same root across
 * changes, so that no view remounts. The bench's forced theme (the `theme` URL
 * parameter, see `applyBenchTheme`) wins over the setting.
 * @param choice - The Theme setting from the snapshot, or `undefined` until the first one.
 */
export function useRootTheme(choice: ThemeChoice | undefined): void {
  // Before the paint: a window whose theme differs from Windows' never shows one frame in it.
  useLayoutEffect(() => {
    if (forcedBy("theme")) return;
    return applyTheme(choice ?? initialTheme());
  }, [choice]);
}

/** Calls `onChange` each time the root's `data-theme` is written. */
function watchTheme(onChange: () => void): () => void {
  const observer = new MutationObserver(onChange);
  observer.observe(document.documentElement, { attributeFilter: ["data-theme"] });
  return () => observer.disconnect();
}

/**
 * The theme the window's root wears now, followed as it changes: for an element that carries
 * `data-theme` itself, such as the preview of a tile (`fade.css`).
 * @returns `"light"` or `"dark"`, never Auto.
 */
export function useWornTheme(): "light" | "dark" {
  return useSyncExternalStore(watchTheme, () => (document.documentElement.dataset.theme === "light" ? "light" : "dark"));
}
