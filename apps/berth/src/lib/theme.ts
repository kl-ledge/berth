import { useEffect } from "react";
import type { ThemeChoice } from "./snapshot";

/**
 * Puts Berth's theme on the document root, where the tokens key off `data-theme`:
 * light or dark as chosen, or, for Auto or no choice yet, the system's, followed as it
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
 * Keeps the window's root in the theme the setting asks for, the same root across
 * changes, so that no view remounts. The bench's forced theme (the `theme` URL
 * parameter, see `applyBenchTheme`) wins over the setting.
 * @param choice - The Theme setting from the snapshot, or `undefined` until the first one.
 */
export function useRootTheme(choice: ThemeChoice | undefined): void {
  useEffect(() => {
    const forced = new URLSearchParams(window.location.search).get("theme");
    if (forced === "dark" || forced === "light") return;
    return applyTheme(choice);
  }, [choice]);
}
