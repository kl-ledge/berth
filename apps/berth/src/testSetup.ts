/**
 * Vitest setup: jsdom has no `matchMedia`, which every window root now asks for to follow
 * the system theme. A dark system, never changing, stands in; a test that needs another
 * stubs its own.
 */
if (typeof window !== "undefined" && typeof window.matchMedia !== "function") {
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
