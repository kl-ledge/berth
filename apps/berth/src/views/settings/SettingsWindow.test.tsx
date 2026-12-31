// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { callsTo, invoke, snapshot } from "./testing";

type Handler = (event: { payload: unknown }) => void;
const handlers = new Map<string, Handler>();

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("./testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, h: Handler) => {
    handlers.set(name, h);
    return listening.then(() => () => undefined);
  },
}));
/** Settles when Tauri has the page listener in place; a test may hold it back. */
let listening: Promise<void> = Promise.resolve();

/** The settings window's own event listeners (its glass report), by event name. */
const windowEvents = new Map<string, Handler>();
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({
    listen: (name: string, h: Handler) => {
      windowEvents.set(name, h);
      return Promise.resolve(() => undefined);
    },
  }),
}));

/** The latest value of the window's `useTargetHighlight`, as the hook returned it. */
const lastHighlight: { current?: { lit: boolean; key: number } } = {};
vi.mock("./jump", async (importOriginal) => {
  const original = await importOriginal<typeof import("./jump")>();
  return {
    ...original,
    useTargetHighlight: (initial: boolean) => {
      const result = original.useTargetHighlight(initial);
      lastHighlight.current = result;
      return result;
    },
  };
});

/** The native window: its calls, whether it is maximized, and its resize listeners. */
const { minimize, toggleMaximize, native } = vi.hoisted(() => ({
  minimize: vi.fn(() => Promise.resolve()),
  toggleMaximize: vi.fn(() => Promise.resolve()),
  native: { maximized: false, resized: new Set<() => void>() },
}));
vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    minimize,
    toggleMaximize,
    isMaximized: () => Promise.resolve(native.maximized),
    onResized: (h: () => void) => {
      native.resized.add(h);
      return Promise.resolve(() => native.resized.delete(h));
    },
  }),
}));

import { SETTINGS_PAGE_EVENT, SettingsWindow } from "./SettingsWindow";

const scrollIntoView = vi.fn();

beforeEach(() => {
  // jsdom has no layout, so no scrollIntoView.
  Element.prototype.scrollIntoView = scrollIntoView;
  scrollIntoView.mockClear();
  minimize.mockClear();
  toggleMaximize.mockClear();
  native.maximized = false;
  native.resized.clear();
  handlers.clear();
  windowEvents.clear();
  delete document.documentElement.dataset.surface;
  invoke.mockReset();
  invoke.mockImplementation((name: string) => Promise.resolve(name === "get_snapshot" ? snapshot : undefined));
});

afterEach(cleanup);

const heading = () => screen.getByRole("heading", { level: 1 }).textContent;
/** The label of a part row, read through its `aria-labelledby`. */
const labelOf = (b: HTMLElement) => {
  const id = b.getAttribute("aria-labelledby");
  return id ? document.getElementById(id)?.textContent : b.textContent;
};
const current = () =>
  screen
    .getAllByRole("button")
    .filter((b) => b.getAttribute("aria-current") === "page")
    .map(labelOf);
const parts = () =>
  within(screen.getByRole("navigation", { name: "Parties de Berth" }))
    .queryAllByRole("button")
    .map(labelOf);
const search = () => screen.getByRole("searchbox", { name: "Chercher un réglage" }) as HTMLInputElement;

test("the part list switches pages and marks the current one", async () => {
  render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  expect(current()).toEqual(["Apparence"]);
  for (const [label, title] of [
    ["Barre du haut", "Barre du haut"],
    ["Dock", "Dock"],
    ["Widgets", "Widgets"],
    ["Fenêtres", "Fenêtres"],
    ["Général", "Général"],
    ["À propos", "À propos"],
    ["Apparence", "Apparence"],
  ] as const) {
    fireEvent.click(screen.getByRole("button", { name: label }));
    expect(heading()).toBe(title);
    expect(current()).toEqual([label]);
  }
});

test("a preview zone opens its page", async () => {
  const { container } = render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  fireEvent.click(container.querySelector('[data-part="dock"]') as HTMLElement);
  expect(heading()).toBe("Dock");
});

test("typing in the search opens the first hit and keeps the focus", async () => {
  render(<SettingsWindow page="dock" />);
  await waitFor(() => expect(heading()).toBe("Dock"));
  search().focus();
  fireEvent.change(search(), { target: { value: "couleur" } });
  expect(heading()).toBe("Apparence");
  fireEvent.change(search(), { target: { value: "demarrage" } });
  expect(heading()).toBe("Général");
  expect(document.activeElement).toBe(search());
});

test("Escape empties the search and keeps the page", async () => {
  render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  fireEvent.change(search(), { target: { value: "dock" } });
  expect(heading()).toBe("Dock");
  fireEvent.keyDown(search(), { key: "Escape" });
  expect(search().value).toBe("");
  expect(heading()).toBe("Dock");
  expect(parts()).toEqual(["Apparence", "Barre du haut", "Dock", "Widgets", "Fenêtres", "Général", "À propos"]);
  expect(callsTo("close_settings")).toEqual([]);
});

test("a search without hit says so and keeps the page", async () => {
  render(<SettingsWindow page="widgets" />);
  await waitFor(() => expect(heading()).toBe("Widgets"));
  fireEvent.change(search(), { target: { value: "xyz" } });
  expect(screen.getByText("Aucun réglage ne correspond.")).toBeTruthy();
  expect(heading()).toBe("Widgets");
});

test("the search sits in the title bar, outside any drag region", async () => {
  render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  expect(search().placeholder).toBe("Chercher un réglage (dock, couleur, démarrage…)");
  for (const control of [
    search(),
    screen.getByRole("button", { name: "Réduire les réglages" }),
    screen.getByRole("button", { name: "Agrandir les réglages" }),
    screen.getByRole("button", { name: "Fermer les réglages" }),
  ]) {
    expect(control.closest("[data-tauri-drag-region]")).toBeNull();
    expect(control.closest(".berth-set-title")).not.toBeNull();
  }
});

test("the help line is under the preview", async () => {
  const { container } = render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  expect(container.querySelector(".berth-pv")?.nextElementSibling?.textContent).toBe(
    "Cliquez une partie de l'écran pour la régler. L'aperçu suit chaque changement.",
  );
});

test("the minimise button minimises the window", async () => {
  render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  fireEvent.click(screen.getByRole("button", { name: "Réduire les réglages" }));
  expect(minimize).toHaveBeenCalledTimes(1);
});

test("the maximise button maximises the window", async () => {
  render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  fireEvent.click(screen.getByRole("button", { name: "Agrandir les réglages" }));
  expect(toggleMaximize).toHaveBeenCalledTimes(1);
});

test("a window maximised or restored elsewhere changes the button and the card", async () => {
  const { container } = render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  const card = container.querySelector<HTMLElement>(".berth-settings");
  expect(card?.dataset.maximized).toBeUndefined();
  const resize = (maximized: boolean) => {
    native.maximized = maximized;
    native.resized.forEach((h) => h());
  };
  resize(true);
  await screen.findByRole("button", { name: "Restaurer les réglages" });
  expect(card?.dataset.maximized).toBe("on");
  resize(false);
  await screen.findByRole("button", { name: "Agrandir les réglages" });
  expect(card?.dataset.maximized).toBeUndefined();
});

test("a page change remounts the pane so it enters again", async () => {
  const { container } = render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  const before = container.querySelector(".berth-set-pane");
  expect(before).not.toBeNull();
  fireEvent.click(screen.getByRole("button", { name: "Dock" }));
  expect(container.querySelector(".berth-set-pane")).not.toBe(before);
});

test("Rust's widget page ids land on Widgets, at that widget's section, with no row of their own in the list", async () => {
  const { container } = render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(handlers.has(SETTINGS_PAGE_EVENT)).toBe(true));
  act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: { page: "weather", highlight: false } }));
  await waitFor(() => expect(heading()).toBe("Widgets"));
  expect(current()).toEqual(["Widgets"]);
  expect(parts()).toEqual(["Apparence", "Barre du haut", "Dock", "Widgets", "Fenêtres", "Général", "À propos"]);
  expect(scrollIntoView).toHaveBeenCalledWith({ block: "start" });
  expect(scrollIntoView.mock.contexts.at(-1)).toBe(container.querySelector('[data-section="weather"]'));
  expect([...container.querySelectorAll("h2")].map((h) => h.textContent)).toEqual([
    "Compte à rebours",
    "Météo",
    "Avions",
    "League of Legends",
    "Mercedes",
  ]);
});

test("the URL's widget page id opens Widgets too", async () => {
  render(<SettingsWindow page="aircraft" />);
  await waitFor(() => expect(heading()).toBe("Widgets"));
  expect(current()).toEqual(["Widgets"]);
});

test("searching a widget's options opens Widgets at its section", async () => {
  const { container } = render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  fireEvent.change(search(), { target: { value: "adsb" } });
  expect(heading()).toBe("Widgets");
  expect(parts()).toEqual(["Widgets"]);
  expect(scrollIntoView.mock.contexts.at(-1)).toBe(container.querySelector('[data-section="aircraft"]'));
});

test("a jump from Rust clears the search, so the page it opens is in the list", async () => {
  render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(handlers.has(SETTINGS_PAGE_EVENT)).toBe(true));
  fireEvent.change(search(), { target: { value: "dock" } });
  expect(heading()).toBe("Dock");
  act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: { page: "about", highlight: false } }));
  await waitFor(() => expect(heading()).toBe("À propos"));
  expect(search().value).toBe("");
  expect(current()).toEqual(["À propos"]);
});

test("starts on the page of its URL", async () => {
  render(<SettingsWindow page="widgets" />);
  await waitFor(() => expect(heading()).toBe("Widgets"));
});

test("an open window switches to the page Rust sends, and ignores anything else", async () => {
  render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(handlers.has(SETTINGS_PAGE_EVENT)).toBe(true));
  act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: { page: "widgets", highlight: false } }));
  await waitFor(() => expect(heading()).toBe("Widgets"));
  act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: "about" }));
  expect(heading()).toBe("Widgets");
  act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: { page: "nowhere", highlight: false } }));
  expect(heading()).toBe("Widgets");
});

test("a window opened lit starts lit, a lit jump relights it and a plain re-open clears it", async () => {
  render(<SettingsWindow page="weather" highlight />);
  await waitFor(() => expect(handlers.has(SETTINGS_PAGE_EVENT)).toBe(true));
  expect(lastHighlight.current?.lit).toBe(true);
  const key = lastHighlight.current?.key ?? 0;
  act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: { page: "aircraft", highlight: true } }));
  expect(lastHighlight.current?.lit).toBe(true);
  expect(lastHighlight.current?.key).toBe(key + 1);
  act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: { page: "dock", highlight: false } }));
  expect(lastHighlight.current?.lit).toBe(false);
  await waitFor(() => expect(heading()).toBe("Dock"));
});

/** The pane, when its target card is lit. */
const litPane = (container: HTMLElement) => container.querySelector('.berth-set-pane[data-highlight="on"]');

test("a jump with a highlight lights the target card for 1.2 s", async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  try {
    const { container } = render(<SettingsWindow page="appearance" />);
    await waitFor(() => expect(handlers.has(SETTINGS_PAGE_EVENT)).toBe(true));
    act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: { page: "weather", highlight: true } }));
    await waitFor(() => expect(heading()).toBe("Widgets"));
    const lit = container.querySelectorAll('.berth-set-pane[data-highlight="on"] [data-target]');
    expect(lit).toHaveLength(1);
    expect(container.querySelector('[data-section="weather"]')?.contains(lit[0] ?? null)).toBe(true);
    await act(async () => void (await vi.advanceTimersByTimeAsync(1200)));
    expect(container.querySelector("[data-highlight]")).toBeNull();
  } finally {
    vi.useRealTimers();
  }
});

test("asking again replays the ring", async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  try {
    const { container } = render(<SettingsWindow page="appearance" />);
    await waitFor(() => expect(handlers.has(SETTINGS_PAGE_EVENT)).toBe(true));
    act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: { page: "weather", highlight: true } }));
    await waitFor(() => expect(litPane(container)).not.toBeNull());
    const first = container.querySelector(".berth-set-pane");
    await act(async () => void (await vi.advanceTimersByTimeAsync(1200)));
    expect(litPane(container)).toBeNull();
    act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: { page: "weather", highlight: true } }));
    expect(litPane(container)).not.toBeNull();
    expect(container.querySelector(".berth-set-pane")).not.toBe(first);
  } finally {
    vi.useRealTimers();
  }
});

test("a jump without a highlight lights nothing", async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  try {
    const { container } = render(<SettingsWindow page="appearance" />);
    await waitFor(() => expect(handlers.has(SETTINGS_PAGE_EVENT)).toBe(true));
    act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: { page: "lol", highlight: false } }));
    await waitFor(() => expect(heading()).toBe("Widgets"));
    expect(container.querySelector("[data-highlight]")).toBeNull();
    expect(container.querySelector("[data-target]")).not.toBeNull();
  } finally {
    vi.useRealTimers();
  }
});

test("a window opened with a highlight lights at once", async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  try {
    const { container } = render(<SettingsWindow page="lol" highlight />);
    await waitFor(() => expect(heading()).toBe("Widgets"));
    const lit = container.querySelector('.berth-set-pane[data-highlight="on"] [data-target]');
    expect(container.querySelector('[data-section="lol"]')?.contains(lit)).toBe(true);
  } finally {
    vi.useRealTimers();
  }
});

test("choosing a page by hand puts the light out", async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  try {
    const { container } = render(<SettingsWindow page="appearance" />);
    await waitFor(() => expect(handlers.has(SETTINGS_PAGE_EVENT)).toBe(true));
    act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: { page: "weather", highlight: true } }));
    await waitFor(() => expect(litPane(container)).not.toBeNull());
    fireEvent.click(screen.getByRole("button", { name: "Fenêtres" }));
    expect(heading()).toBe("Fenêtres");
    expect(container.querySelector("[data-highlight]")).toBeNull();
    act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: { page: "weather", highlight: true } }));
    await waitFor(() => expect(litPane(container)).not.toBeNull());
    fireEvent.change(search(), { target: { value: "dock" } });
    expect(heading()).toBe("Dock");
    expect(container.querySelector("[data-highlight]")).toBeNull();
  } finally {
    vi.useRealTimers();
  }
});

test("a second lit jump restarts the 1.2 s", async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  try {
    const { container } = render(<SettingsWindow page="appearance" />);
    await waitFor(() => expect(handlers.has(SETTINGS_PAGE_EVENT)).toBe(true));
    act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: { page: "weather", highlight: true } }));
    await waitFor(() => expect(litPane(container)).not.toBeNull());
    await act(async () => void (await vi.advanceTimersByTimeAsync(800)));
    act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: { page: "weather", highlight: true } }));
    await act(async () => void (await vi.advanceTimersByTimeAsync(800)));
    expect(litPane(container)).not.toBeNull();
  } finally {
    vi.useRealTimers();
  }
});

test("opening About again folds the credits", async () => {
  const { container } = render(<SettingsWindow page="about" />);
  const credits = () => container.querySelector("details");
  await waitFor(() => expect(credits()).toBeTruthy());
  await waitFor(() => expect(handlers.has(SETTINGS_PAGE_EVENT)).toBe(true));
  credits()?.setAttribute("open", "");
  expect(credits()?.open).toBe(true);
  act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: { page: "about", highlight: false } }));
  expect(credits()?.open).toBe(false);
});

test("the cross hides the window", async () => {
  render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  fireEvent.click(screen.getByRole("button", { name: "Fermer les réglages" }));
  expect(callsTo("close_settings")).toHaveLength(1);
});

test("the header drags the window", async () => {
  const { container } = render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  expect(container.querySelectorAll("[data-tauri-drag-region]").length).toBeGreaterThan(0);
});

test("every control is reachable by keyboard and labelled", async () => {
  render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  for (const label of ["Apparence", "Widgets", "Général", "À propos"]) {
    fireEvent.click(screen.getByRole("button", { name: label }));
    for (const role of ["button", "switch", "slider", "textbox", "searchbox"] as const) {
      const all = screen.queryAllByRole(role);
      // Testing Library only matches an element by name when it has an accessible name.
      expect(screen.queryAllByRole(role, { name: /\S/ }), `${label} ${role}`).toEqual(all);
      for (const control of all) {
        if ((control as HTMLButtonElement).disabled) continue;
        expect(control.tabIndex, `${label}: ${control.outerHTML.slice(0, 80)}`).toBeGreaterThanOrEqual(0);
      }
    }
  }
});

test("the window wears the snapshot's surface on its root, like the other windows", async () => {
  invoke.mockImplementation((name: string) =>
    Promise.resolve(name === "get_snapshot" ? { ...snapshot, settings: { ...snapshot.settings, surface: "translucent", glassPct: 60 } } : undefined),
  );
  render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(document.documentElement.dataset.surface).toBe("translucent"));
  expect(document.documentElement.style.getPropertyValue("--glass-k")).toBe("0.4");
});

test("the card is see-through only once Rust says the window's glass is on", async () => {
  invoke.mockImplementation((name: string) => Promise.resolve(name === "get_snapshot" ? snapshot : name === "popup_glass" ? false : undefined));
  const { container } = render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("popup_glass"));
  const card = () => container.querySelector(".berth-settings");
  expect(card()?.getAttribute("data-glass")).toBeNull();
  act(() => windowEvents.get("popup-glass")?.({ payload: true }));
  expect(card()?.getAttribute("data-glass")).toBe("on");
  act(() => windowEvents.get("popup-glass")?.({ payload: false }));
  expect(card()?.getAttribute("data-glass")).toBeNull();
});

test("a page change puts the pane back at the top, and a lit jump brings its target card into view", async () => {
  const { container } = render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  const main = container.querySelector(".berth-set-main") as HTMLElement;
  main.scrollTop = 300;
  fireEvent.click(screen.getByRole("button", { name: "Fenêtres" }));
  await waitFor(() => expect(heading()).toBe("Fenêtres"));
  expect(main.scrollTop).toBe(0);
  expect(scrollIntoView).not.toHaveBeenCalled();
  main.scrollTop = 300;
  await waitFor(() => expect(handlers.has(SETTINGS_PAGE_EVENT)).toBe(true));
  act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: { page: "weather", highlight: true } }));
  await waitFor(() => expect(heading()).toBe("Widgets"));
  expect(main.scrollTop).toBe(0);
  expect(scrollIntoView).toHaveBeenCalledWith({ block: "nearest" });
  expect(scrollIntoView.mock.contexts[0]).toBe(container.querySelector('[data-section="weather"]'));
  expect(container.querySelector('[data-section="weather"] [data-target]')).not.toBeNull();
});

test("a window opened lit before its snapshot scrolls the target in once the snapshot is there", async () => {
  let publish: (value: unknown) => void = () => undefined;
  invoke.mockImplementation((name: string) => (name === "get_snapshot" ? new Promise((resolve) => (publish = resolve)) : Promise.resolve(undefined)));
  render(<SettingsWindow page="weather" highlight />);
  await waitFor(() => expect(callsTo("get_snapshot").length).toBeGreaterThan(0));
  expect(scrollIntoView).not.toHaveBeenCalled();
  await act(async () => publish(snapshot));
  await waitFor(() => expect(scrollIntoView).toHaveBeenCalledWith({ block: "nearest" }));
});

const section = () => document.querySelector('[data-section="external:countdown"]');
const lit = () => document.querySelector('[data-highlight="on"] [data-target]');
const jumpTo = (payload: unknown) => act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload }));

test("a jump to an external widget scrolls to its section and lights it", async () => {
  render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  jumpTo({ page: "widgets", highlight: true, target: { external: "countdown" } });
  expect(heading()).toBe("Widgets");
  expect(scrollIntoView.mock.instances.at(-1)).toBe(section());
  expect(section()?.contains(lit())).toBe(true);
});

test("a new window on an external widget does the same", async () => {
  render(<SettingsWindow page="widgets" highlight target={{ external: "countdown" }} />);
  await waitFor(() => expect(heading()).toBe("Widgets"));
  expect(scrollIntoView.mock.instances.at(-1)).toBe(section());
  expect(section()?.contains(lit())).toBe(true);
});

test("a jump to a widget that is gone opens Widgets, nothing lit", async () => {
  render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  jumpTo({ page: "widgets", highlight: true, target: { external: "gone" } });
  expect(heading()).toBe("Widgets");
  expect(lit()).toBeNull();
  expect(scrollIntoView).not.toHaveBeenCalled();
});

test("the search finds an external widget's section by its name", async () => {
  render(<SettingsWindow page="dock" />);
  await waitFor(() => expect(heading()).toBe("Dock"));
  fireEvent.change(search(), { target: { value: "rebours" } });
  expect(heading()).toBe("Widgets");
  expect(scrollIntoView.mock.instances.at(-1)).toBe(section());
  expect(parts()).toEqual(["Widgets"]);
  expect(screen.queryByText("Aucun réglage ne correspond.")).toBeNull();
});

test("a jump to install asks for a file, and coming back to the page does not", async () => {
  invoke.mockImplementation((name: string) => Promise.resolve(name === "get_snapshot" ? snapshot : { state: "cancelled" }));
  render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  const install = { page: "widgets", highlight: false, target: "install" };
  await act(async () => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: install }));
  expect(heading()).toBe("Widgets");
  expect(callsTo("external_pick")).toHaveLength(1);
  await act(async () => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: install }));
  expect(callsTo("external_pick")).toHaveLength(2);
  // Another part of the page, which draws it again, then the page itself.
  fireEvent.change(search(), { target: { value: "rebours" } });
  jumpTo({ page: "dock", highlight: false });
  jumpTo({ page: "widgets", highlight: false });
  expect(callsTo("external_pick")).toHaveLength(2);
});

test("a new window asked to install does the same", async () => {
  invoke.mockImplementation((name: string) => Promise.resolve(name === "get_snapshot" ? snapshot : { state: "cancelled" }));
  render(<SettingsWindow page="widgets" target="install" />);
  await waitFor(() => expect(callsTo("external_pick")).toHaveLength(1));
});

/** Answers the commands named in `answers`, `get_snapshot` with the fixture unless it is named, and the others with nothing. */
function answer(answers: Record<string, Promise<unknown>>) {
  invoke.mockImplementation((name: string) => answers[name] ?? Promise.resolve(name === "get_snapshot" ? snapshot : undefined));
}
const settle = () => act(async () => void (await new Promise((done) => setTimeout(done, 0))));

test.each([
  ["the snapshot", "get_snapshot", snapshot],
  ["the answer about the glass", "popup_glass", true],
])("the window is not ready before %s", async (_, command, value) => {
  let give: (value: unknown) => void = () => {};
  answer({ [command]: new Promise((done) => (give = done)) });
  render(<SettingsWindow page="appearance" />);
  await settle();
  expect(callsTo("window_ready")).toHaveLength(0);
  give(value);
  await settle();
  expect(callsTo("window_ready")).toHaveLength(1);
});

test("the window is not ready before it listens to the page asked for", async () => {
  let ready = () => {};
  listening = new Promise((done) => (ready = done));
  answer({});
  render(<SettingsWindow page="appearance" />);
  await settle();
  expect(callsTo("window_ready")).toHaveLength(0);
  ready();
  await settle();
  expect(callsTo("window_ready")).toHaveLength(1);
  listening = Promise.resolve();
});

test("a failed question about the glass does not hold the window back", async () => {
  vi.spyOn(console, "error").mockImplementation(() => undefined);
  answer({ popup_glass: Promise.reject(new Error("no answer")) });
  render(<SettingsWindow page="appearance" />);
  await settle();
  expect(callsTo("window_ready")).toHaveLength(1);
});
