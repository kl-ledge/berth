// @vitest-environment jsdom
import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { Results } from "../../lib/ipc";
import { deferred, hit, withFiles, withoutFiles } from "./search.fixtures";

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

import { useSearch } from "./useSearch";

/** Answers every query at once: `search_query` without files, `search_files` with them. */
function answerAtOnce() {
  invoke.mockImplementation((name: string, args?: { queryId: number }) => {
    if (name === "search_query") return Promise.resolve(withoutFiles(args?.queryId ?? 0));
    if (name === "search_files") return Promise.resolve(withFiles(args?.queryId ?? 0));
    return Promise.resolve(undefined);
  });
}

/** Lets pending answers and effects land. */
const flush = () => act(async () => undefined);

const calls = (name: string) => invoke.mock.calls.filter((call) => call[0] === name).map((call) => call[1]);

beforeEach(() => {
  vi.useFakeTimers();
  handlers.clear();
  invoke.mockReset();
  answerAtOnce();
});

afterEach(() => vi.useRealTimers());

test("typing asks for results, then for files after 150 ms", async () => {
  const { result } = renderHook(() => useSearch());
  await flush();
  // The view asks for the empty list on mount: the first opening may come before it listens.
  expect(calls("search_query")).toEqual([{ queryId: 1, text: "" }]);
  act(() => result.current.setText("c"));
  act(() => vi.advanceTimersByTime(100));
  act(() => result.current.setText("ch"));
  expect(calls("search_query").slice(1)).toEqual([
    { queryId: 2, text: "c" },
    { queryId: 3, text: "ch" },
  ]);
  act(() => vi.advanceTimersByTime(149));
  expect(calls("search_files")).toEqual([]);
  act(() => vi.advanceTimersByTime(1));
  expect(calls("search_files")).toEqual([{ queryId: 3, text: "ch" }]);
  await flush();
  expect(result.current.text).toBe("ch");
});

test("stale_answer_is_dropped", async () => {
  const answers = new Map<number, ReturnType<typeof deferred<Results>>>();
  invoke.mockImplementation((name: string, args?: { queryId: number }) => {
    if (name !== "search_query" && name !== "search_files") return Promise.resolve(undefined);
    const id = args?.queryId ?? 0;
    if (name === "search_query" && id === 1) return Promise.resolve(withoutFiles(1));
    const answer = deferred<Results>();
    answers.set(id, answer);
    return answer.promise;
  });
  const { result } = renderHook(() => useSearch());
  await flush();
  act(() => result.current.setText("c"));
  act(() => result.current.setText("ch"));
  await act(async () => answers.get(3)?.resolve(withoutFiles(3)));
  await act(async () => answers.get(2)?.resolve({ queryId: 2, top: null, groups: [] }));
  expect(result.current.results?.queryId).toBe(3);
  expect(result.current.selected).toBe("app:Google Chrome");
});

test("selection_keeps_its_key_when_files_arrive", async () => {
  const { result } = renderHook(() => useSearch());
  await flush();
  act(() => result.current.setText("ch"));
  await flush();
  expect(result.current.selected).toBe("app:Google Chrome");
  act(() => result.current.move(1));
  expect(result.current.selected).toBe("app:Chrome Remote Desktop");
  act(() => vi.advanceTimersByTime(150));
  await flush();
  expect(result.current.results?.groups.map((group) => group.kind)).toEqual(["app", "setting", "file", "web"]);
  expect(result.current.selected).toBe("app:Chrome Remote Desktop");
});

test("a late answer without files does not hide the files of the same query", async () => {
  const late = deferred<Results>();
  invoke.mockImplementation((name: string, args?: { queryId: number }) => {
    if (name === "search_query") return args?.queryId === 2 ? late.promise : Promise.resolve(withoutFiles(args?.queryId ?? 0));
    if (name === "search_files") return Promise.resolve(withFiles(args?.queryId ?? 0));
    return Promise.resolve(undefined);
  });
  const { result } = renderHook(() => useSearch());
  await flush();
  act(() => result.current.setText("ch"));
  act(() => vi.advanceTimersByTime(150));
  await flush();
  await act(async () => late.resolve(withoutFiles(2)));
  expect(result.current.results?.groups.map((group) => group.kind)).toContain("file");
});

test("arrows stop at the edges", async () => {
  const { result } = renderHook(() => useSearch());
  await flush();
  act(() => result.current.setText("ch"));
  await flush();
  act(() => result.current.move(-1));
  expect(result.current.selected).toBe("app:Google Chrome");
  for (let i = 0; i < 6; i += 1) act(() => result.current.move(1));
  expect(result.current.selected).toBe("setting:Choix des applications");
});

test("search-open clears the field and asks for the empty list", async () => {
  const { result } = renderHook(() => useSearch());
  await flush();
  act(() => result.current.setText("ch"));
  await flush();
  act(() => result.current.move(1));
  const opening = result.current.opening;
  act(() => handlers.get("berth://search-open")?.({ payload: null }));
  expect(result.current.text).toBe("");
  expect(result.current.opening).toBe(opening + 1);
  expect(calls("search_query").at(-1)).toEqual({ queryId: 3, text: "" });
  // The files of the text typed before must not come after the field was cleared.
  act(() => vi.advanceTimersByTime(500));
  expect(calls("search_files")).toEqual([]);
  await flush();
  expect(result.current.selected).toBe("app:Google Chrome");
});

test("files answered before their query still put the selection on the first row", async () => {
  const late = deferred<Results>();
  invoke.mockImplementation((name: string, args?: { queryId: number }) => {
    if (name === "search_query") return args?.queryId === 3 ? late.promise : Promise.resolve(withoutFiles(args?.queryId ?? 0));
    if (name === "search_files") return Promise.resolve(withFiles(args?.queryId ?? 0));
    return Promise.resolve(undefined);
  });
  const { result } = renderHook(() => useSearch());
  await flush();
  act(() => result.current.setText("c"));
  await flush();
  act(() => result.current.move(1));
  expect(result.current.selected).toBe("app:Chrome Remote Desktop");
  act(() => result.current.setText("ch"));
  act(() => vi.advanceTimersByTime(150));
  await flush();
  expect(result.current.selected).toBe("app:Google Chrome");
  act(() => result.current.move(1));
  await act(async () => late.resolve(withoutFiles(3)));
  expect(result.current.selected).toBe("app:Chrome Remote Desktop");
});

test("an opening empties the list at once, before any answer", async () => {
  const { result } = renderHook(() => useSearch());
  await flush();
  act(() => result.current.setText("ch"));
  await flush();
  invoke.mockImplementation(() => new Promise(() => undefined));
  act(() => handlers.get("berth://search-open")?.({ payload: null }));
  expect(result.current.results).toBeNull();
  expect(result.current.selected).toBeNull();
});

/** The answer to a text that matches no app and no setting: only the web row, then a file once the files came. */
const webOnly = (queryId: number): Results => ({ queryId, top: null, groups: [{ kind: "web", hits: [hit("web", "chiffres")] }] });
const webAndFile = (queryId: number): Results => ({
  queryId,
  top: null,
  groups: [
    { kind: "file", hits: [hit("file", "chiffres.xlsx")] },
    { kind: "web", hits: [hit("web", "chiffres")] },
  ],
});

function answerWebOnly() {
  invoke.mockImplementation((name: string, args?: { queryId: number }) => {
    if (name === "search_query") return Promise.resolve(webOnly(args?.queryId ?? 0));
    if (name === "search_files") return Promise.resolve(webAndFile(args?.queryId ?? 0));
    return Promise.resolve(undefined);
  });
}

test("the selection goes to the first file when files arrive and the user did not move it", async () => {
  answerWebOnly();
  const { result } = renderHook(() => useSearch());
  await flush();
  act(() => result.current.setText("chiffres"));
  await act(async () => undefined);
  expect(result.current.selected).toBe("web:chiffres");
  act(() => vi.advanceTimersByTime(150));
  await flush();
  expect(result.current.selected).toBe("file:chiffres.xlsx");
  act(() => result.current.openSelected(false));
  expect(calls("search_open")).toEqual([{ key: "file:chiffres.xlsx", reveal: false }]);
});

test("the selection the user moved before the files arrive stays on its row", async () => {
  answerWebOnly();
  const { result } = renderHook(() => useSearch());
  await flush();
  act(() => result.current.setText("chiffres"));
  await flush();
  act(() => result.current.move(-1));
  act(() => result.current.move(1));
  expect(result.current.selected).toBe("web:chiffres");
  act(() => vi.advanceTimersByTime(150));
  await flush();
  expect(result.current.selected).toBe("web:chiffres");
});
