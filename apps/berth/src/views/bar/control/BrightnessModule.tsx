import { useId } from "react";
import { intents } from "../../../lib/ipc";
import type { Brightness } from "../../../lib/snapshot";
import { send } from "../send";
import { Glyph } from "./Chip";
import { ThickSlider } from "./ThickSlider";

/** The sun of the mockup's brightness slider. */
const SUN = "M12 8a4 4 0 100 8 4 4 0 000-8zM12 2v2M12 20v2M2 12h2M20 12h2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4";

/** The line under the title while the slider cannot be used. */
const NOTE: Partial<Record<Brightness["kind"], string>> = {
  reading: "Lecture…",
  unsupported: "Indisponible sur cet écran",
};

/**
 * The Luminosité module, for the screen of the bar that opened the panel: a slider while
 * its level is known; disabled at 0 with « Lecture… » while it is read, disabled with
 * « Indisponible sur cet écran » when the screen does not answer DDC/CI.
 * @param props - `brightness`: what is known of this screen's brightness.
 * @returns The module.
 */
export function BrightnessModule({ brightness }: { brightness: Brightness }) {
  const titleId = useId();
  const noteId = useId();
  const note = NOTE[brightness.kind];
  return (
    <div className="berth-cc-module berth-cc-brightness">
      <div className="berth-cc-head">
        <span id={titleId} className="berth-cc-title">
          Luminosité
        </span>
        {note ? (
          <span id={noteId} className="berth-cc-note">
            {note}
          </span>
        ) : null}
      </div>
      <ThickSlider
        labelId={titleId}
        describedBy={note ? noteId : undefined}
        value={brightness.kind === "level" ? brightness.percent : 0}
        disabled={brightness.kind !== "level"}
        icon={<Glyph d={SUN} />}
        onInput={(percent) => send("set_brightness", intents.setBrightness(percent))}
      />
    </div>
  );
}
