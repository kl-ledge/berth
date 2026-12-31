import { isExternalLive } from "@berth/widgets";
import { listenHere } from "./listenHere";
import type { ExternalLive } from "./snapshot";

/** Event by which Rust gives this window the new data of a widget's program: `{ widget, revision, data }`. */
export const EXTERNAL_DATA_EVENT = "berth://external-data";

/** Event by which Rust gives the settings the lists and lines of a program: `{ widget, options, info }`, whole each time. */
export const EXTERNAL_LIVE_EVENT = "berth://external-live";

/** What {@link followProgram} gives back. */
export interface Followed {
  /** Reads the last data again. */
  read: () => void;
  /** Stops following. */
  stop: () => void;
}

/**
 * Follows the data of the program of one installed widget: the last one, read once the listener
 * is there, then each new one. What concerns another widget is dropped, and so is what a program
 * of other files gives: it may still speak once they changed. Data of newer files may also come
 * before the state that tells their revision: follow again then, and it is read.
 * @param widget - The widget's id.
 * @param revision - The revision of its files.
 * @param last - Reads its last data; `null` when there is none.
 * @param onData - Told each data.
 * @returns How to read again, and how to stop.
 */
export function followProgram(widget: string, revision: number, last: () => Promise<unknown>, onData: (data: unknown) => void): Followed {
  return follow(
    EXTERNAL_DATA_EVENT,
    (said) => said["widget"] === widget && said["revision"] === revision,
    last,
    (said) => said["data"],
    onData,
  );
}

/**
 * Follows the lists and lines that the program of one installed widget gives its page, as
 * {@link followProgram} its data. Those of another shape are dropped.
 * @param widget - The widget's id.
 * @param last - Reads the last ones.
 * @param onLive - Told them all each time.
 * @returns How to read again, and how to stop.
 */
export function followLive(widget: string, last: () => Promise<unknown>, onLive: (live: ExternalLive) => void): Followed {
  return follow(
    EXTERNAL_LIVE_EVENT,
    (said) => said["widget"] === widget,
    last,
    (payload) => payload,
    (live) => isExternalLive(live) && onLive(live),
  );
}

/** Follows what the event `name` says, when it `concerns` what is followed; `pick` takes from it what `last` reads. */
function follow(
  name: string,
  concerns: (payload: Record<string, unknown>) => boolean,
  last: () => Promise<unknown>,
  pick: (payload: Record<string, unknown>) => unknown,
  onData: (data: unknown) => void,
): Followed {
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
  const listening = listenHere<unknown>(name, ({ payload }) => {
    if (!open || typeof payload !== "object" || payload === null) return;
    const said = payload as Record<string, unknown>;
    if (!concerns(said)) return;
    heard += 1;
    onData(pick(said));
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
