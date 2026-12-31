/**
 * Vitest setup: every window root asks `matchMedia` for the system theme and motion. A
 * dark system, never changing, stands in, even where jsdom has its own (31.1 and later),
 * so that no test depends on what jsdom's queries answer; a test that needs another
 * stubs its own.
 */
if (typeof window !== "undefined") {
  window.matchMedia = (query: string) =>
    ({
      matches: false,
      media: query,
      addEventListener: () => {},
      removeEventListener: () => {},
      addListener: () => {},
      removeListener: () => {},
      dispatchEvent: () => false,
      onchange: null,
    }) as MediaQueryList;
}

/**
 * `listenHere` asks Tauri for the current window's label; outside Tauri there is none.
 * Every test window is one window, labelled "test".
 */
if (typeof window !== "undefined") {
  const tauri = window as unknown as { __TAURI_INTERNALS__?: { metadata?: unknown } };
  tauri.__TAURI_INTERNALS__ ??= {};
  tauri.__TAURI_INTERNALS__.metadata ??= { currentWindow: { label: "test" }, currentWebview: { label: "test" } };
}

/** jsdom has no `document.fonts`: every font loads at once, unless a test says otherwise. */
if (typeof document !== "undefined") {
  Object.defineProperty(document, "fonts", { configurable: true, value: { load: () => Promise.resolve([]) } });
}
