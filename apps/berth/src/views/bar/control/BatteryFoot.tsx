import { intents } from "../../../lib/ipc";
import type { BatteryView } from "../../../lib/snapshot";
import { BatteryIcon } from "../icons";
import { send } from "../send";
import { batteryNote } from "./battery";
import { Glyph } from "./Chip";
import type { ClosedBy } from "./ControlCenter";

/** The gear of the « Options d'alimentation » button, from the mockup. */
const GEAR =
  "M12 9a3 3 0 100 6 3 3 0 000-6zM19.4 15a1.7 1.7 0 00.3 1.8l.1.1a2 2 0 11-2.8 2.8l-.1-.1a1.7 1.7 0 00-1.8-.3 1.7 1.7 0 00-1 1.5V21a2 2 0 11-4 0v-.1a1.7 1.7 0 00-1.1-1.5 1.7 1.7 0 00-1.8.3l-.1.1a2 2 0 11-2.8-2.8l.1-.1a1.7 1.7 0 00.3-1.8 1.7 1.7 0 00-1.5-1H3a2 2 0 110-4h.1a1.7 1.7 0 001.5-1.1 1.7 1.7 0 00-.3-1.8l-.1-.1a2 2 0 112.8-2.8l.1.1a1.7 1.7 0 001.8.3H9a1.7 1.7 0 001-1.5V3a2 2 0 114 0v.1a1.7 1.7 0 001 1.5 1.7 1.7 0 001.8-.3l.1-.1a2 2 0 112.8 2.8l-.1.1a1.7 1.7 0 00-.3 1.8V9a1.7 1.7 0 001.5 1H21a2 2 0 110 4h-.1a1.7 1.7 0 00-1.5 1z";

/**
 * The CSS zoom of the icon's wrapper, which scales the bar's battery pictogram (16 px box,
 * the glyph 13.5 × 7) to about 17 × 9 px, the height of the charge beside it; the same
 * value goes to the icon, so it snaps its strokes to device pixels.
 */
const ICON_ZOOM = 1.25;

/** What a {@link BatteryFoot} needs. */
export interface BatteryFootProps {
  /** The battery from the snapshot. */
  battery: BatteryView;
  /** Closes the panel; the gear closes it with `"page"`. */
  onClose: (by: ClosedBy) => void;
}

/**
 * The battery's footer (docs/mockups/berth-status-hover.html): one line with the pictogram,
 * the charge, the state, and a gear button that opens Windows' power page and folds the
 * panel. A low charge (`data-low`) fills the pictogram and the state in coral.
 * @param props - See {@link BatteryFootProps}.
 * @returns The footer.
 */
export function BatteryFoot({ battery, onClose }: BatteryFootProps) {
  const note = batteryNote(battery);
  const openPower = () => {
    send("open_system_page", intents.openSystemPage("power"));
    onClose("page");
  };
  return (
    <div className="berth-cc-foot" data-low={note.low}>
      <span className="berth-cc-foot-level">
        <span className="berth-cc-foot-icon" style={{ zoom: ICON_ZOOM }}>
          <BatteryIcon percent={battery.percent} charging={battery.charging} zoom={ICON_ZOOM} />
        </span>
        <span className="berth-cc-foot-percent">{battery.percent} %</span>
        <span className="berth-cc-note" data-low={note.low}>
          {note.text}
        </span>
      </span>
      <button type="button" className="berth-cc-foot-gear" aria-label="Options d'alimentation" onClick={openPower}>
        <Glyph d={GEAR} />
      </button>
    </div>
  );
}
