import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { intents, type Hit, type Results, type SearchRefusal } from "../../lib/ipc";

/** Event by which Rust tells the view, before showing it, that the panel opens. */
export const SEARCH_OPEN_EVENT = "berth://search-open";

/** How long the typing must pause before the slower file search is asked for. */
export const FILES_DELAY_MS = 150;

/**
 * The rows of `results` in display order: the best result, then each group's hits.
 * @param results - The results, or `null` before the first answer.
 * @returns The hits, top to bottom.
 */
function rowsOf(results: Results | null): Hit[] {
  if (!results) return [];
  return [...(results.top ? [results.top] : []), ...results.groups.flatMap((group) => group.hits)];
}

/** What {@link useSearch} gives the view. */
export interface SearchState {
  /** The text of the field. */
  text: string;
  /** Replaces the text and asks for its results; the selection goes back to the first row. */
  setText: (text: string) => void;
  /** The latest results, or `null` before the first answer. */
  results: Results | null;
  /** The rows of {@link SearchState.results} in display order: the best result, then each group's hits. */
  rows: Hit[];
  /** The key of the selected row, or `null` when there is none. */
  selected: string | null;
  /** The place of the selected row in {@link SearchState.rows}, or `-1` when there is none. */
  activeIndex: number;
  /** Selects row `key`, as the pointer does. */
  select: (key: string) => void;
  /** Moves the selection one row down (`1`) or up (`-1`), stopping at the ends. */
  move: (delta: 1 | -1) => void;
  /** Opens the selected row; `reveal` opens a file's folder instead, and is ignored for the rest. */
  openSelected: (reveal: boolean) => void;
  /** Opens row `key`; `reveal` as for {@link SearchState.openSelected}. */
  open: (key: string, reveal: boolean) => void;
  /** Closes the panel and gives the foreground back. */
  close: () => void;
  /** Whether Windows could not open the last chosen row; cleared by the next keystroke or opening. */
  failed: boolean;
  /** Counts the openings of the panel, so the view can focus its field at each one. */
  opening: number;
}

/**
 * The state of the search panel. Each keystroke sends `searchQuery` with a new id, then,
 * after {@link FILES_DELAY_MS} without another one, `searchFiles` with the same id; an answer
 * whose id is not the latest is dropped, and an answer without files never replaces one with
 * files for the same id. The selection is a key: each keystroke puts it back on the first
 * row, files arriving put it back there too, unless the user moved it since the keystroke, and then
 * it stays on its row when that row is still there. Each opening of the
 * panel ({@link SEARCH_OPEN_EVENT}), and the mount since the first opening may come before
 * the view listens, empties the field and asks for the empty list.
 * @returns See {@link SearchState}.
 */
export function useSearch(): SearchState {
  const [text, setTextState] = useState("");
  const [results, setResults] = useState<Results | null>(null);
  const [selected, setSelected] = useState<string | null>(null);
  const [failed, setFailed] = useState(false);
  const [opening, setOpening] = useState(0);
  // Ids only grow, across openings too, so an answer from a previous opening is never taken.
  const lastId = useRef(0);
  // What the view shows, read by the callbacks so that they stay the same from one render
  // to the next: the field's text, the answer shown (`null` until the first one of an
  // opening) and whether it holds the files of its query.
  const latest = useRef<{ text: string; results: Results | null; withFiles: boolean }>({
    text: "",
    results: null,
    withFiles: false,
  });
  // Set while a result is being opened, so a double click or a held Enter launches it once;
  // cleared by a refusal and at the next opening (a success hides the panel).
  const launching = useRef(false);
  // Whether the user moved the selection (arrows, pointer) since the last keystroke: the files
  // arriving then keep it where it is, otherwise they put it back on the first row.
  const moved = useRef(false);
  const filesTimer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);

  const accept = useCallback((answer: Results, withFiles: boolean) => {
    if (answer.queryId !== lastId.current) return;
    const shown = latest.current;
    // The first answer of an id, files or not, puts the selection back on the first row.
    const first = shown.results?.queryId !== answer.queryId;
    if (!first && shown.withFiles && !withFiles) return;
    shown.results = answer;
    shown.withFiles = withFiles;
    const rows = rowsOf(answer);
    const keep = !first && (moved.current || !withFiles);
    setResults(answer);
    setSelected((current) => {
      if (keep && current !== null && rows.some((row) => row.key === current)) return current;
      return rows[0]?.key ?? null;
    });
  }, []);

  const run = useCallback(
    (next: string, files: boolean) => {
      lastId.current += 1;
      const id = lastId.current;
      clearTimeout(filesTimer.current);
      moved.current = false;
      latest.current.text = next;
      setTextState(next);
      setFailed(false);
      const send = (ask: typeof intents.searchQuery, command: string, withFiles: boolean) =>
        ask(id, next).then(
          (answer) => accept(answer, withFiles),
          (error: unknown) => console.error(`${command} failed`, error),
        );
      void send(intents.searchQuery, "search_query", false);
      if (!files) return;
      filesTimer.current = setTimeout(() => void send(intents.searchFiles, "search_files", true), FILES_DELAY_MS);
    },
    [accept],
  );

  const setText = useCallback((next: string) => run(next, true), [run]);

  useEffect(() => {
    let live = true;
    const reset = () => {
      if (!live) return;
      // Emptied at once: Rust shows the window right after the event, before any answer.
      latest.current.results = null;
      setResults(null);
      setSelected(null);
      launching.current = false;
      run("", false);
      setOpening((count) => count + 1);
    };
    reset();
    const unlisten = listen<unknown>(SEARCH_OPEN_EVENT, reset);
    return () => {
      live = false;
      clearTimeout(filesTimer.current);
      void unlisten.then((stop) => stop());
    };
  }, [run]);

  const select = useCallback((key: string) => {
    moved.current = true;
    setSelected(key);
  }, []);

  const move = useCallback((delta: 1 | -1) => {
    const rows = rowsOf(latest.current.results);
    if (rows.length === 0) return;
    moved.current = true;
    setSelected((current) => {
      const at = rows.findIndex((row) => row.key === current);
      return rows[at < 0 ? 0 : Math.min(Math.max(at + delta, 0), rows.length - 1)]?.key ?? null;
    });
  }, []);

  const open = useCallback(
    (key: string, reveal: boolean) => {
      const row = rowsOf(latest.current.results).find((candidate) => candidate.key === key);
      if (!row || launching.current) return;
      launching.current = true;
      intents.searchOpen(key, reveal && row.kind === "file").catch((refusal: unknown) => {
        launching.current = false;
        if (refusal === ("unknownResult" satisfies SearchRefusal)) run(latest.current.text, true);
        else setFailed(true);
      });
    },
    [run],
  );

  const openSelected = useCallback(
    (reveal: boolean) => {
      // Until the latest query has its first answer, Enter would act on an older one.
      if (selected !== null && latest.current.results?.queryId === lastId.current) open(selected, reveal);
    },
    [open, selected],
  );

  const close = useCallback(() => {
    void intents.searchClose().catch((error: unknown) => console.error("search_close failed", error));
  }, []);

  const rows = useMemo(() => rowsOf(results), [results]);
  const activeIndex = rows.findIndex((row) => row.key === selected);

  return { text, setText, results, rows, selected, activeIndex, select, move, openSelected, open, close, failed, opening };
}
