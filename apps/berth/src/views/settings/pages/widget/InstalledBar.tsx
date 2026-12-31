import type { ExternalWidget } from "@berth/widgets";
import { useCallback, useRef, useState } from "react";
import { intents } from "../../../../lib/ipc";
import type { ExternalBarLine, Snapshot } from "../../../../lib/snapshot";
import type { BadLine, HostMessage } from "../../../host/hostMessages";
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

const WHY: Readonly<Record<BadLine, string>> = {
  threw: "La fonction « bar » a échoué.",
  noBar: "« view.js » n’exporte pas « bar ».",
  tooLarge: "Ligne refusée : elle dépasse 16 Kio.",
};

/** Names the field at fault, as Rust does: never what the view gave, which may be private. */
function refusalOf(error: unknown): string {
  const field = typeof error === "object" && error !== null && "field" in error ? error.field : undefined;
  return typeof field === "string" ? `Ligne refusée : « ${field} » n’est pas valide.` : "Ligne refusée.";
}

/** The strip for one revision and one agreement: nothing a former one gave can come in it. */
function Strip({ widget, snapshot, now }: InstalledBarProps) {
  const { id } = widget;
  const slot = useRef<HTMLDivElement>(null);
  /** The last good line; `undefined` before the first. */
  const [line, setLine] = useState<ExternalBarLine | null>();
  const [why, setWhy] = useState("");
  /** Counts what the view gave: Rust may answer in another order. */
  const given = useRef(0);
  const onSaid = useCallback(
    (message: HostMessage) => {
      if (message.type !== "line" && message.type !== "bad") return;
      const number = (given.current += 1);
      if (message.type === "bad") {
        setWhy(WHY[message.why]);
        return;
      }
      void intents.externalBarRead(id, message.line).then(
        (read) => {
          if (given.current !== number) return;
          setLine(read);
          setWhy("");
        },
        (error: unknown) => {
          if (given.current === number) setWhy(refusalOf(error));
        },
      );
    },
    [id],
  );
  usePreview({ widget, size: "bar", now, zoom: 1, slot, onSaid });
  const shown = readLine(widget, line);
  return (
    <div ref={slot} className="berth-wp-line-slot">
      <BarPreview manifest={shown.manifest} snapshot={shown.snapshot(snapshot)} now={now} />
      <p className="berth-wp-why" role="status">
        {why}
      </p>
    </div>
  );
}

/**
 * The line of an installed widget in the top bar, from a view of its own that `Previews` holds:
 * Rust reads each line as the bar's, and keeps none. As in the bar, a wrong line leaves the last
 * good one, and before the first there are the widget's icon and name; here, why is said too.
 * @param props - See {@link InstalledBarProps}.
 * @returns The strip.
 */
export function InstalledBar(props: InstalledBarProps) {
  const { revision, allowed } = props.widget;
  return <Strip key={`${revision}:${String(allowed)}`} {...props} />;
}
