import { listenHere } from "./listenHere";

/** Event by which Rust gives this window the new data of a widget's program: `{ widget, data }`. */
export const EXTERNAL_DATA_EVENT = "berth://external-data";

/** What {@link followProgram} gives back. */
export interface Followed {
  /** Reads the last data again. */
  read: () => void;
  /** Stops following. */
  stop: () => void;
}

/**
 * Follows the data of the program of one installed widget: the last one, read once the listener
 * is there, then each new one. What concerns another widget is dropped.
 * @param widget - The widget's id.
 * @param last - Reads its last data; `null` when there is none.
 * @param onData - Told each data.
 * @returns How to read again, and how to stop.
 */
export function followProgram(widget: string, last: () => Promise<unknown>, onData: (data: unknown) => void): Followed {
  let open = true;
  /** Counts the events: data that came while the last one was read is newer than it. */
  let heard = 0;
  const read = () => {
    if (!open) return;
    const before = heard;
    last().then(
      (data) => {
        if (open && heard === before && data != null) onData(data);
      },
      (error: unknown) => console.error("external data failed", error),
    );
  };
  const listening = listenHere<unknown>(EXTERNAL_DATA_EVENT, ({ payload }) => {
    if (!open || typeof payload !== "object" || payload === null) return;
    const { widget: from, data } = payload as Record<string, unknown>;
    if (from !== widget) return;
    heard += 1;
    onData(data);
  });
  void listening.then(read);
  return {
    read,
    stop: () => {
      open = false;
      void listening.then((unlisten) => unlisten());
    },
  };
}
