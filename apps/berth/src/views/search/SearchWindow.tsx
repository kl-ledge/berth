import { useCallback, useEffect, useId, useLayoutEffect, useRef, type KeyboardEvent } from "react";
import { intents } from "../../lib/ipc";
import { useRootGlass, useRootSurface } from "../../lib/surface";
import { useGlass } from "../../lib/useGlass";
import { useRootMotion } from "../../lib/motion";
import { useRootTheme } from "../../lib/theme";
import { useRootAccent } from "../../lib/accent";
import { useSnapshot } from "../../lib/useSnapshot";
import { Loupe } from "./glyphs";
import { optionId, ResultList } from "./ResultList";
import { useSearch } from "./useSearch";
import "./search.css";

/** Sent by Rust to the search window each time its acrylic goes on or off; the payload is a boolean. */
export const SEARCH_GLASS_EVENT = "search-glass";

/** The placeholder of the field, from the mockup; also its accessible name. */
const PLACEHOLDER = "Rechercher une application, un fichier, un réglage";

/**
 * The view of the `search` window: a 640 px card with the field
 * (a `role="combobox"`) above the results. ↑ and ↓ move the selection, Enter opens it,
 * Ctrl+Enter opens a file's folder, Escape closes; a click opens a row. Rust sizes the
 * window to the card, whose unbounded height the view reports after each change; on a
 * short work area the card stops at its window and the list scrolls inside it. The card
 * wears the snapshot's surface; under glass it is see-through, and fills its window, only
 * while Rust reports the acrylic behind it (`data-glass`), otherwise it sits 24 px inside
 * the window to leave room for its shadow.
 * @returns The search panel.
 */
export function SearchWindow() {
  const { text, setText, results, rows, selected, activeIndex, select, move, openSelected, open, close, failed, opening } = useSearch();
  const field = useRef<HTMLInputElement>(null);
  const card = useRef<HTMLDivElement>(null);
  const listId = useId();
  const snapshot = useSnapshot();
  useRootSurface(snapshot?.settings.surface);
  useRootTheme(snapshot?.settings.theme);
  useRootAccent(snapshot?.appearance.accent);
  useRootGlass(snapshot?.settings.worn.windows);
  useRootMotion(snapshot?.settings.motion);
  const glass = useGlass(SEARCH_GLASS_EVENT, intents.searchGlass);

  useEffect(() => {
    field.current?.focus();
  }, [opening]);

  // Rust fits the window to the card, and the card is bounded by its window (search.css),
  // so the view reports the height the content wants: reporting the bounded one would keep
  // a window that was once small from ever growing again.
  const reported = useRef<number | null>(null);
  const report = useCallback(() => {
    const element = card.current;
    const list = document.getElementById(listId);
    if (!element || !list) return;
    const height = Math.ceil(element.getBoundingClientRect().height - list.clientHeight + list.scrollHeight);
    if (height === reported.current) return;
    reported.current = height;
    void intents.searchResize(height).catch((error: unknown) => console.error("search_resize failed", error));
  }, [listId]);

  // Every render may change the rows; a capped card does not resize when they do.
  useLayoutEffect(report);

  // Late changes outside a render, such as a font that loads.
  useLayoutEffect(() => {
    const element = card.current;
    if (!element || typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(report);
    observer.observe(element);
    return () => observer.disconnect();
  }, [report]);

  const onOpen = useCallback((key: string) => open(key, false), [open]);

  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    // An input method still composing owns Enter and Escape; some report it only by
    // keyCode 229 (https://developer.mozilla.org/docs/Web/API/Element/keydown_event).
    if (event.nativeEvent.isComposing || event.keyCode === 229) return;
    switch (event.key) {
      case "ArrowDown":
      case "ArrowUp":
        move(event.key === "ArrowDown" ? 1 : -1);
        break;
      case "Enter":
        if (!event.repeat) openSelected(event.ctrlKey);
        break;
      case "Escape":
        close();
        break;
      default:
        return;
    }
    event.preventDefault();
  };

  const activeId = activeIndex < 0 ? undefined : optionId(listId, activeIndex);

  // The list scrolls inside the card when it is taller than the card may be.
  useEffect(() => {
    if (activeId) document.getElementById(activeId)?.scrollIntoView?.({ block: "nearest" });
  }, [activeId]);

  return (
    <div ref={card} className="berth-search" data-empty={rows.length === 0} data-glass={glass ? "on" : undefined}>
      <label className="berth-search-field">
        <Loupe />
        <input
          ref={field}
          type="text"
          role="combobox"
          aria-label={PLACEHOLDER}
          aria-autocomplete="list"
          aria-expanded={rows.length > 0}
          aria-controls={listId}
          aria-activedescendant={activeId}
          placeholder={PLACEHOLDER}
          spellCheck={false}
          autoComplete="off"
          value={text}
          onChange={(event) => setText(event.target.value)}
          onKeyDown={onKeyDown}
        />
      </label>
      {failed ? (
        <p className="berth-search-alert" role="alert">
          {"Impossible d'ouvrir cet élément."}
        </p>
      ) : null}
      <ResultList id={listId} results={results} selected={selected} onSelect={select} onOpen={onOpen} />
    </div>
  );
}
