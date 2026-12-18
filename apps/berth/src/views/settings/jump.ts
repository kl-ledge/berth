import { useCallback, useEffect, useState } from "react";
import type { SettingsPage } from "../../lib/ipc";

/** How long the target card stays lit, in milliseconds. */
export const HIGHLIGHT_MS = 1200;

const PAGES: readonly string[] = ["appearance", "topbar", "dock", "widgets", "weather", "aircraft", "lol", "mercedes", "windows", "general", "about"];

/** The widgets whose own options are a section of the Widgets page. */
export type WidgetSection = "weather" | "aircraft" | "lol" | "mercedes";

const SECTIONS: readonly string[] = ["weather", "aircraft", "lol", "mercedes"];

/**
 * Where a settings page really lives. A widget's own page id (kept as input for Rust callers and saved
 * state) is a section of the Widgets page.
 * @param page - Any settings page id.
 * @returns The page to show, and the widget section to bring into view on it (`undefined` for a plain page).
 */
export function resolvePage(page: SettingsPage): { page: SettingsPage; section: WidgetSection | undefined } {
  return SECTIONS.includes(page) ? { page: "widgets", section: page as WidgetSection } : { page, section: undefined };
}

/** A jump of the settings window: the page to show and whether its target card is lit. */
export interface SettingsJump {
  page: SettingsPage;
  highlight: boolean;
}

/**
 * Whether `value` names a settings page.
 * @param value - Anything, such as a URL parameter or an event payload.
 * @returns Whether it is a {@link SettingsPage}.
 */
export function isSettingsPage(value: unknown): value is SettingsPage {
  return typeof value === "string" && PAGES.includes(value);
}

/**
 * Reads the payload of the settings-page event, `{ page, highlight }`, as Rust sends it.
 * @param payload - Anything.
 * @returns The jump, or `null` when the payload is not exactly a page and a boolean.
 */
export function parseSettingsJump(payload: unknown): SettingsJump | null {
  if (typeof payload !== "object" || payload === null) return null;
  const { page, highlight } = payload as Record<string, unknown>;
  if (!isSettingsPage(page) || typeof highlight !== "boolean") return null;
  return { page, highlight };
}

/**
 * Whether the target card is lit now: lit for {@link HIGHLIGHT_MS} from `initial` or from each `light()`.
 * @param initial - Whether it starts lit.
 * @returns `lit`; `key`, which changes at each lighting so that the ring replays; `light` to light it; `clear` to put it out at once.
 */
export function useTargetHighlight(initial: boolean): { lit: boolean; key: number; light: () => void; clear: () => void } {
  const [lit, setLit] = useState(initial);
  const [key, setKey] = useState(0);
  const light = useCallback(() => {
    setLit(true);
    setKey((n) => n + 1);
  }, []);
  const clear = useCallback(() => setLit(false), []);
  useEffect(() => {
    if (!lit) return;
    const timer = setTimeout(() => setLit(false), HIGHLIGHT_MS);
    return () => clearTimeout(timer);
  }, [key, lit]);
  return { lit, key, light, clear };
}
