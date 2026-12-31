import { useCallback, useEffect, useState } from "react";
import type { SettingsPage, SettingsTarget } from "../../lib/ipc";
import { isWidgetId } from "../../lib/manifests";

/** How long the target card stays lit, in milliseconds. */
export const HIGHLIGHT_MS = 1200;

const PAGES: readonly string[] = ["appearance", "topbar", "dock", "widgets", "weather", "aircraft", "lol", "mercedes", "windows", "general", "about"];

/** The settings pages that are the page of one of Berth's own widgets. */
const WIDGET_PAGES: readonly string[] = ["weather", "aircraft", "lol", "mercedes"];

const EXTERNAL = "external:";

/**
 * Names the page of an installed widget. One of Berth's own goes by its kind; a folder may have
 * the same name, so the two are told apart.
 * @param id - The folder's name.
 * @returns The page's name, for {@link resolvePage}'s `widget`.
 */
export function externalPage(id: string): string {
  return EXTERNAL + id;
}

/**
 * The installed widget a page is about.
 * @param widget - A widget page's name.
 * @returns The folder's name, or `undefined` for the page of one of Berth's own widgets.
 */
export function externalId(widget: string): string | undefined {
  return widget.startsWith(EXTERNAL) ? widget.slice(EXTERNAL.length) : undefined;
}

/**
 * Where a settings page really lives. A widget's own page id (kept as input for Rust callers and
 * saved state) is a page under Widgets.
 * @param page - Any settings page id.
 * @param target - What the jump asked for on it, if anything: an installed widget wins over `page`.
 * @returns The part to show, and the widget whose page is open in it (`undefined` for the part's own page).
 */
export function resolvePage(page: SettingsPage, target?: SettingsTarget): { page: SettingsPage; widget: string | undefined } {
  if (typeof target === "object") return { page: "widgets", widget: externalPage("allow" in target ? target.allow : target.external) };
  return WIDGET_PAGES.includes(page) ? { page: "widgets", widget: page } : { page, widget: undefined };
}

/** A jump of the settings window: the page to show, whether its target card is lit, and what is meant on it. */
export interface SettingsJump {
  page: SettingsPage;
  highlight: boolean;
  target?: SettingsTarget;
}

/** Reads a jump's target; anything else, a malformed id included, is no target. */
function parseTarget(value: unknown): SettingsTarget | undefined {
  if (value === "install") return value;
  if (typeof value !== "object" || value === null) return undefined;
  const { external, allow } = value as Record<string, unknown>;
  // The id goes into a selector: only the shape of a widget's id passes.
  if (typeof allow === "string" && isWidgetId(allow)) return { allow };
  return typeof external === "string" && isWidgetId(external) ? { external } : undefined;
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
 * Reads the payload of the settings-page event, `{ page, highlight, target? }`, as Rust sends it.
 * @param payload - Anything.
 * @returns The jump, or `null` when the payload has no page and boolean.
 */
export function parseSettingsJump(payload: unknown): SettingsJump | null {
  if (typeof payload !== "object" || payload === null) return null;
  const { page, highlight, target } = payload as Record<string, unknown>;
  if (!isSettingsPage(page) || typeof highlight !== "boolean") return null;
  const meant = parseTarget(target);
  return meant ? { page, highlight, target: meant } : { page, highlight };
}

/**
 * Whether the target card is lit now: unlit at first, then lit for {@link HIGHLIGHT_MS} from each `light()`.
 * @returns `lit`; `key`, which changes at each lighting so that the ring replays; `light` to light it; `clear` to put it out at once.
 */
export function useTargetHighlight(): { lit: boolean; key: number; light: () => void; clear: () => void } {
  const [lit, setLit] = useState(false);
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
