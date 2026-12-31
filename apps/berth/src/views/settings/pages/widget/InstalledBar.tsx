import type { ExternalWidget } from "@berth/widgets";
import { useCallback, useRef, useState } from "react";
import { intents } from "../../../../lib/ipc";
import type { ExternalBarLine, Snapshot } from "../../../../lib/snapshot";
import type { HostMessage } from "../../../host/hostMessages";
import { usePreview } from "../../preview/InstalledPreview";
import { BarPreview } from "./BarPreview";
import { readLine } from "./readLine";

/** Props of {@link InstalledBar}. */
export interface InstalledBarProps {
  /** An installed widget that declares a line. */
  widget: ExternalWidget;
  /** The state its strip is drawn from. */
  snapshot: Snapshot;
  /** The current time, refreshed at every exact minute. */
  now: Date;
}

/**
 * The line of an installed widget in the top bar, from a view of its own that `Previews` holds:
 * Rust reads each line as the bar's, and keeps none. As in the bar, a wrong line leaves the last
 * good one, and before the first there are the widget's icon and name.
 * @param props - See {@link InstalledBarProps}.
 * @returns The strip.
 */
export function InstalledBar({ widget, snapshot, now }: InstalledBarProps) {
  const { id, revision } = widget;
  const slot = useRef<HTMLDivElement>(null);
  const [read, setRead] = useState<{ revision: number; line: ExternalBarLine | null }>();
  /** Counts the lines given: Rust may answer in another order. */
  const given = useRef(0);
  const onSaid = useCallback(
    (message: HostMessage) => {
      if (message.type !== "line") return;
      const number = (given.current += 1);
      void intents.externalBarRead(id, message.line).then(
        (line) => {
          if (given.current === number) setRead({ revision, line });
        },
        // Refused, with the field at fault: what is shown stays.
        () => undefined,
      );
    },
    [id, revision],
  );
  usePreview({ widget, size: "bar", now, zoom: 1, slot, onSaid });
  const shown = readLine(widget, read?.revision === revision ? read.line : undefined);
  return (
    <div ref={slot}>
      <BarPreview manifest={shown.manifest} snapshot={shown.snapshot(snapshot)} now={now} />
    </div>
  );
}
