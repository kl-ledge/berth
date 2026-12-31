import { useLayoutEffect, useSyncExternalStore } from "react";
import type { AccentPair, AccentView } from "./snapshot";

/** The `#rrggbb` shape of a colour the window URL carries. */
const HEX = /^[0-9a-f]{6}$/i;

/**
 * The accent the window's URL carries (`accentset`, the six `rrggbb` values Rust wrote when it
 * created the window: light accent, ink, hover, then dark's), so that the first paint is already
 * in the chosen accent before any snapshot.
 * @returns The accent, or `undefined` without a well-formed `accentset`.
 */
export function initialAccent(): AccentView | undefined {
  const raw = new URLSearchParams(window.location.search).get("accentset");
  const values = raw?.split(",") ?? [];
  if (values.length !== 6 || !values.every((v) => HEX.test(v))) return undefined;
  const pair = ([accent, ink, hover]: string[]): AccentPair => ({
    accent: `#${accent}`,
    ink: `#${ink}`,
    hover: `#${hover}`,
    adjusted: false,
  });
  return { light: pair(values.slice(0, 3)), dark: pair(values.slice(3)) };
}

/** Every custom property the accent drives on the document root, with the part of the pair that feeds it. */
const TOKENS: readonly (readonly [string, keyof AccentPair])[] = [
  ["--at-coral", "accent"],
  ["--at-coral-ink", "ink"],
  ["--primary", "accent"],
  ["--primary-foreground", "ink"],
  ["--primary-hover", "hover"],
  ["--sidebar-primary", "accent"],
  ["--sidebar-primary-foreground", "ink"],
  ["--ide-tab-front", "accent"],
  ["--ring", "accent"],
  ["--sidebar-ring", "accent"],
];

/** The names of those custom properties. */
export const ACCENT_TOKENS: readonly string[] = TOKENS.map(([name]) => name);

/**
 * Puts the accent on the document root for the theme the root wears now, and again when
 * `data-theme` changes. With no `view`, the window URL's `accentset` stands in; with neither,
 * the stylesheet's coral stays.
 * @param view - The accent of the snapshot, or `undefined` until the first one.
 * @returns A function that stops following the theme.
 */
export function applyAccent(view: AccentView | undefined): () => void {
  const accent = view ?? initialAccent();
  if (!accent) return () => {};
  const root = document.documentElement;
  const apply = () => {
    const pair = root.dataset.theme === "dark" ? accent.dark : accent.light;
    for (const [name, part] of TOKENS) root.style.setProperty(name, String(pair[part]));
  };
  apply();
  const observer = new MutationObserver(apply);
  observer.observe(root, { attributes: true, attributeFilter: ["data-theme"] });
  return () => observer.disconnect();
}

/**
 * Keeps the window's root in the accent the setting asks for, the same root across changes, so
 * that no view remounts. Call it after `useRootTheme`: both run before the paint, theme first,
 * so a window never shows a frame in the wrong theme's pair or in coral.
 * @param view - The `appearance.accent` of the snapshot, or `undefined` until the first one.
 */
export function useRootAccent(view: AccentView | undefined): void {
  useLayoutEffect(() => applyAccent(view), [view]);
}

/** Calls `notify` whenever the root's `data-theme` changes. */
function watchTheme(notify: () => void): () => void {
  const observer = new MutationObserver(notify);
  observer.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
  return () => observer.disconnect();
}

/**
 * The theme this window wears now, read from the root's `data-theme`, and followed as it changes.
 * @returns `"dark"` or `"light"` (the stylesheet's default while the attribute is unset).
 */
export function useWornTheme(): "light" | "dark" {
  return useSyncExternalStore(watchTheme, () => (document.documentElement.dataset.theme === "dark" ? "dark" : "light"));
}
