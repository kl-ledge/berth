import { useId } from "react";
import { intents } from "../../../lib/ipc";
import type { BatteryView } from "../../../lib/snapshot";
import { send } from "../send";
import { batteryNote } from "./battery";
import { Glyph } from "./Chip";
import type { ClosedBy } from "./ControlCenter";

/** The gear of the « Options d'alimentation » link, from the mockup. */
const GEAR =
  "M12 9a3 3 0 100 6 3 3 0 000-6zM19.4 15a1.7 1.7 0 00.3 1.8l.1.1a2 2 0 11-2.8 2.8l-.1-.1a1.7 1.7 0 00-1.8-.3 1.7 1.7 0 00-1 1.5V21a2 2 0 11-4 0v-.1a1.7 1.7 0 00-1.1-1.5 1.7 1.7 0 00-1.8.3l-.1.1a2 2 0 11-2.8-2.8l.1-.1a1.7 1.7 0 00.3-1.8 1.7 1.7 0 00-1.5-1H3a2 2 0 110-4h.1a1.7 1.7 0 001.5-1.1 1.7 1.7 0 00-.3-1.8l-.1-.1a2 2 0 112.8-2.8l.1.1a1.7 1.7 0 001.8.3H9a1.7 1.7 0 001-1.5V3a2 2 0 114 0v.1a1.7 1.7 0 001 1.5 1.7 1.7 0 001.8-.3l.1-.1a2 2 0 112.8 2.8l-.1.1a1.7 1.7 0 00-.3 1.8V9a1.7 1.7 0 001.5 1H21a2 2 0 110 4h-.1a1.7 1.7 0 00-1.5 1z";

/** What a {@link BatteryModule} needs. */
export interface BatteryModuleProps {
  /** The battery from the snapshot. */
  battery: BatteryView;
  /** Closes the panel; the link closes it with `"page"`. */
  onClose: (by: ClosedBy) => void;
}

/**
 * The Batterie module (docs/mockups/berth-battery-panel.html, variant A): the title and
 * the state line, the charge in large type, a gauge that only shows (a `meter`, not a
 * slider), and « Options d'alimentation », which opens Windows' power page and folds the
 * panel.
 * @param props - See {@link BatteryModuleProps}.
 * @returns The module.
 */
export function BatteryModule({ battery, onClose }: BatteryModuleProps) {
  const titleId = useId();
  const note = batteryNote(battery);
  const percent = `${battery.percent} %`;
  const openPower = () => {
    send("open_system_page", intents.openSystemPage("power"));
    onClose("page");
  };
  return (
    <div className="berth-cc-module berth-cc-battery">
      <div className="berth-cc-head">
        <span id={titleId} className="berth-cc-title">
          Batterie
        </span>
        <span className="berth-cc-note" data-low={note.low}>
          {note.text}
        </span>
      </div>
      <span className="berth-cc-percent" aria-hidden="true">
        {percent}
      </span>
      <div
        className="berth-cc-gauge"
        role="meter"
        aria-labelledby={titleId}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={battery.percent}
        aria-valuetext={percent}
      >
        <span className="berth-cc-gauge-fill" style={{ width: `${battery.percent}%` }} />
      </div>
      <button type="button" className="berth-cc-link" onClick={openPower}>
        <Glyph d={GEAR} />
        Options d&apos;alimentation
      </button>
    </div>
  );
}
