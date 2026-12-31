import { useEffect, useRef, useState } from "react";
import { followProgram } from "./programData";

/**
 * Follows the data of the program of an installed widget. That of other files, or of an agreement
 * withdrawn since, is never given again.
 * @param widget - The widget's id.
 * @param revision - The revision of its files, or `null` while its program may not run.
 * @param last - Reads its last data; `null` when there is none.
 * @returns The last data, or `null` before any.
 */
export function useProgramData(widget: string, revision: number | null, last: () => Promise<unknown>): unknown {
  const [given, setGiven] = useState<{ widget: string; revision: number; data: unknown } | null>(null);
  const read = useRef(last);
  useEffect(() => {
    read.current = last;
  });
  useEffect(() => {
    if (revision === null) return;
    const { stop } = followProgram(
      widget,
      revision,
      () => read.current(),
      (data) => setGiven({ widget, revision, data }),
    );
    return () => {
      stop();
      setGiven(null);
    };
  }, [widget, revision]);
  return given !== null && given.widget === widget && given.revision === revision ? given.data : null;
}
