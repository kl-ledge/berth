// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";
import type { Results } from "../../lib/ipc";
import { hit, withFiles, withoutFiles } from "./search.fixtures";

type Handler = (event: { payload: unknown }) => void;
const handlers = new Map<string, Handler>();
const invoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, h: Handler) => {
    handlers.set(name, h);
    return Promise.resolve(() => undefined);
  },
}));

vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({ listen: () => Promise.resolve(() => undefined) }),
}));

import { SearchWindow } from "./SearchWindow";

/** What `search_open` does; a test replaces it to refuse. */
let open: () => Promise<void>;

/**
 * What `search_files` answers. By default it never does: the file search starts 150 ms after
 * a keystroke, and its rows arriving midway through a test (a slow, loaded run) would move
 * the arrows' targets. A test that wants the files gives them.
 */
let files: (queryId: number) => Promise<Results>;

beforeEach(() => {
  handlers.clear();
  open = () => Promise.resolve();
  files = () => new Promise(() => undefined);
  invoke.mockReset();
  invoke.mockImplementation((name: string, args?: { queryId: number }) => {
    if (name === "search_query") return Promise.resolve(withoutFiles(args?.queryId ?? 0));
    if (name === "search_files") return files(args?.queryId ?? 0);
    if (name === "search_open") return open();
    if (name === "get_snapshot") return Promise.resolve(fixture);
    if (name === "search_glass") return Promise.resolve(false);
    return Promise.resolve(null);
  });
});

afterEach(cleanup);

/**
 * Renders the panel and types `text` into it.
 * @returns The search field.
 */
async function typed(text: string) {
  render(<SearchWindow />);
  const field = screen.getByRole("combobox");
  fireEvent.change(field, { target: { value: text } });
  await screen.findByRole("option", { name: "Choix des applications" });
  return field;
}

const opened = () => invoke.mock.calls.filter((call) => call[0] === "search_open").map((call) => call[1]);

// The panel hides after a successful opening; a refusal keeps it, so each test below
// refuses to send several openings in one panel.
test("arrows stop at the edges and Enter opens the selected key", async () => {
  open = () => Promise.reject("failed");
  const field = await typed("ch");
  fireEvent.keyDown(field, { key: "ArrowUp" });
  fireEvent.keyDown(field, { key: "Enter" });
  await screen.findByRole("alert");
  for (let i = 0; i < 5; i += 1) fireEvent.keyDown(field, { key: "ArrowDown" });
  fireEvent.keyDown(field, { key: "ArrowUp" });
  fireEvent.keyDown(field, { key: "Enter" });
  expect(opened()).toEqual([
    { key: "app:Google Chrome", reveal: false },
    { key: "app:Character Map", reveal: false },
  ]);
});

test("Ctrl+Enter reveals a file", async () => {
  open = () => Promise.reject("failed");
  files = (queryId) => Promise.resolve(withFiles(queryId));
  const field = await typed("ch");
  await screen.findByRole("option", { name: "chiffres.xlsx" }, { timeout: 1000 });
  fireEvent.keyDown(field, { key: "Enter", ctrlKey: true });
  await screen.findByRole("alert");
  for (let i = 0; i < 4; i += 1) fireEvent.keyDown(field, { key: "ArrowDown" });
  fireEvent.keyDown(field, { key: "Enter", ctrlKey: true });
  expect(opened()).toEqual([
    { key: "app:Google Chrome", reveal: false },
    { key: "file:chiffres.xlsx", reveal: true },
  ]);
});

test("Escape closes", async () => {
  const field = await typed("ch");
  fireEvent.keyDown(field, { key: "Escape" });
  expect(invoke).toHaveBeenCalledWith("search_close");
});

test("a click on a row opens it", async () => {
  await typed("ch");
  fireEvent.click(screen.getByRole("option", { name: "Chrome Remote Desktop" }));
  expect(opened()).toEqual([{ key: "app:Chrome Remote Desktop", reveal: false }]);
});

test("combobox points at the active option", async () => {
  const field = await typed("ch");
  fireEvent.keyDown(field, { key: "ArrowDown" });
  const active = screen.getByRole("option", { selected: true });
  expect(active.textContent).toContain("Chrome Remote Desktop");
  expect(field.getAttribute("aria-activedescendant")).toBe(active.id);
  expect(field.getAttribute("aria-expanded")).toBe("true");
  expect(field.getAttribute("aria-controls")).toBe(screen.getByRole("listbox").id);
});

test("groups are labelled and the top hit is first", async () => {
  await typed("ch");
  const groups = screen.getAllByRole("group");
  expect(screen.getAllByRole("group").map((group) => within(group).getAllByRole("option").length)).toEqual([1, 2, 1]);
  expect(screen.getByRole("group", { name: "Meilleur résultat" })).toBe(groups[0]);
  expect(screen.getByRole("group", { name: "Applications" })).toBe(groups[1]);
  expect(screen.getByRole("group", { name: "Réglages" })).toBe(groups[2]);
  expect(screen.getAllByRole("option")[0]?.textContent).toContain("Google Chrome");
});

test("a result Windows cannot open is said in the panel, which stays open", async () => {
  open = () => Promise.reject("failed");
  const field = await typed("ch");
  fireEvent.keyDown(field, { key: "Enter" });
  expect((await screen.findByRole("alert")).textContent).toBe("Impossible d'ouvrir cet élément.");
  expect(invoke).not.toHaveBeenCalledWith("search_close");
  fireEvent.change(field, { target: { value: "chr" } });
  expect(screen.queryByRole("alert")).toBeNull();
});

test("an outdated key asks again for the same text", async () => {
  open = () => Promise.reject("unknownResult");
  const field = await typed("ch");
  const asked = invoke.mock.calls.filter((call) => call[0] === "search_query").length;
  fireEvent.keyDown(field, { key: "Enter" });
  await waitFor(() => expect(invoke.mock.calls.filter((call) => call[0] === "search_query").length).toBe(asked + 1));
  expect(invoke.mock.calls.filter((call) => call[0] === "search_query").at(-1)?.[1]).toMatchObject({ text: "ch" });
  expect(screen.queryByRole("alert")).toBeNull();
});

test("an application icon is asked once, a missing one leaves an empty box", async () => {
  const withIcons = (queryId: number): Results => ({
    queryId,
    top: { ...hit("app", "Terminal"), iconId: "icon-t" },
    groups: [{ kind: "app", hits: [{ ...hit("app", "Teams"), iconId: "icon-none" }] }],
  });
  invoke.mockImplementation((name: string, args?: { queryId: number; id: string }) => {
    if (name === "search_query" || name === "search_files") return Promise.resolve(withIcons(args?.queryId ?? 0));
    if (name === "search_icon") return Promise.resolve(args?.id === "icon-t" ? "data:image/png;base64,AAAA" : null);
    return Promise.resolve(null);
  });
  render(<SearchWindow />);
  fireEvent.change(screen.getByRole("combobox"), { target: { value: "te" } });
  fireEvent.change(screen.getByRole("combobox"), { target: { value: "ter" } });
  const terminal = await screen.findByRole("option", { name: "Terminal" });
  await waitFor(() => expect(terminal.querySelector("img")?.getAttribute("src")).toBe("data:image/png;base64,AAAA"));
  const teams = screen.getByRole("option", { name: "Teams" });
  expect(teams.querySelector("img")).toBeNull();
  expect(teams.querySelector(".berth-search-icon")).not.toBeNull();
  const asked = invoke.mock.calls.filter((call) => call[0] === "search_icon").map((call) => call[1].id);
  expect(asked.sort()).toEqual(["icon-none", "icon-t"]);
});

test("search-open empties the field and focuses it", async () => {
  const field = await typed("ch");
  field.blur();
  act(() => handlers.get("berth://search-open")?.({ payload: null }));
  expect((field as HTMLInputElement).value).toBe("");
  expect(document.activeElement).toBe(field);
});

test("a double click or a held Enter opens once", async () => {
  let settle: () => void = () => undefined;
  open = () => new Promise<void>((done) => (settle = done));
  const field = await typed("ch");
  const row = screen.getByRole("option", { name: "Chrome Remote Desktop" });
  fireEvent.click(row);
  fireEvent.click(row);
  fireEvent.keyDown(field, { key: "Enter" });
  expect(opened()).toEqual([{ key: "app:Chrome Remote Desktop", reveal: false }]);
  await act(async () => settle());
  cleanup();
  invoke.mockClear();
  const again = await typed("ch");
  fireEvent.keyDown(again, { key: "Enter" });
  fireEvent.keyDown(again, { key: "Enter", repeat: true });
  fireEvent.keyDown(again, { key: "Enter", repeat: true });
  expect(opened()).toHaveLength(1);
});

test("a refused opening lets the next one through", async () => {
  open = () => Promise.reject("failed");
  const field = await typed("ch");
  fireEvent.keyDown(field, { key: "Enter" });
  await screen.findByRole("alert");
  fireEvent.keyDown(field, { key: "Enter" });
  expect(opened()).toHaveLength(2);
});

test("keys of an input method still composing are left to it", async () => {
  const field = await typed("ch");
  fireEvent.keyDown(field, { key: "Enter", keyCode: 229 });
  fireEvent.keyDown(field, { key: "Escape", keyCode: 229 });
  expect(opened()).toEqual([]);
  expect(invoke).not.toHaveBeenCalledWith("search_close");
});

test("Enter before the answer to the last keystroke does nothing", async () => {
  const field = await typed("ch");
  invoke.mockImplementation((name: string) => (name === "search_open" ? open() : new Promise(() => undefined)));
  fireEvent.change(field, { target: { value: "chr" } });
  fireEvent.keyDown(field, { key: "Enter" });
  expect(opened()).toEqual([]);
});

test("group headers are presentation, and name their group", async () => {
  await typed("ch");
  for (const group of screen.getAllByRole("group")) {
    const header = document.getElementById(group.getAttribute("aria-labelledby") ?? "");
    expect(header?.getAttribute("role")).toBe("presentation");
    expect(group.firstElementChild).toBe(header);
  }
});

test("the reported height is the content's, not the card's bounded by its window", async () => {
  // A window clamped to a short work area: the card stops at 300, its list shows 238 of 700.
  const box = vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({ height: 300 } as DOMRect);
  const client = vi.spyOn(Element.prototype, "clientHeight", "get").mockReturnValue(238);
  const scroll = vi.spyOn(Element.prototype, "scrollHeight", "get").mockReturnValue(700);
  try {
    await typed("ch");
    const heights = invoke.mock.calls.filter((call) => call[0] === "search_resize").map((call) => call[1]);
    expect(heights.at(-1)).toEqual({ height: 762 });
  } finally {
    box.mockRestore();
    client.mockRestore();
    scroll.mockRestore();
  }
});
