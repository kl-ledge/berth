import { useId } from "react";
import { intents } from "../../../lib/ipc";
import type { StatusView } from "../../../lib/snapshot";
import { NetworkIcon } from "../icons";
import { send } from "../send";
import { Chip, Glyph } from "./Chip";
import type { ClosedBy } from "./ControlCenter";
import { bluetoothLabel, dndLabel, networkLabel } from "./labels";

/** Pictograms from the mockup's `defs`. */
const BLUETOOTH = "M7 7l10 10-5 4V3l5 4L7 17";
const DARK = "M20 14.5A8 8 0 019.5 4a7 7 0 1010.5 10.5z";
const DND = "M12 3a9 9 0 100 18 9 9 0 000-18zM8 12h8";

/** What {@link Connections} needs. */
export interface ConnectionsProps {
  /** The readouts from the snapshot. */
  status: StatusView;
  /** Closes the panel; a Settings page opened from here closes it with `"page"`. */
  onClose: (by: ClosedBy) => void;
}

/**
 * The control center's top row: on the left Réseau and Bluetooth, each with its state
 * line; on the right Mode sombre and Ne pas déranger. Every chip shows the state read
 * from Windows, never a guess. Réseau and Ne pas déranger open their Settings page (the
 * network is not switched from a bar; Windows gives no do-not-disturb write), so they are
 * plain buttons with a state line; Bluetooth and Mode sombre are switches (`aria-pressed`).
 * An unknown or absent setting stays reachable, disabled.
 * @param props - See {@link ConnectionsProps}.
 * @returns The two modules of the row.
 */
export function Connections({ status, onClose }: ConnectionsProps) {
  const dndHint = useId();
  const online = status.network.kind === "wired" || status.network.kind === "wifi";
  const bluetooth = status.bluetooth;
  const openPage = (page: "network" | "notifications") => () => {
    send("open_system_page", intents.openSystemPage(page));
    onClose("page");
  };
  const switchBluetooth = () => {
    if (bluetooth !== "absent") send("set_bluetooth", intents.setBluetooth(bluetooth === "off"));
  };
  const switchDark = () => {
    if (status.darkMode !== null) send("set_dark_mode", intents.setDarkMode(!status.darkMode));
  };

  return (
    <div className="berth-cc-top">
      <div className="berth-cc-module berth-cc-connections">
        <button type="button" className="berth-cc-row" onClick={openPage("network")}>
          <Chip on={online}>
            <NetworkIcon network={status.network} />
          </Chip>
          <span className="berth-cc-text">
            <span className="berth-cc-name">Réseau</span>
            <span className="berth-cc-state">{networkLabel(status.network)}</span>
          </span>
        </button>
        <button
          type="button"
          className="berth-cc-row"
          aria-pressed={bluetooth === "on"}
          aria-disabled={bluetooth === "absent" || undefined}
          onClick={switchBluetooth}
        >
          <Chip on={bluetooth === "on"}>
            <Glyph d={BLUETOOTH} />
          </Chip>
          <span className="berth-cc-text">
            <span className="berth-cc-name">Bluetooth</span>
            <span className="berth-cc-state">{bluetoothLabel(bluetooth)}</span>
          </span>
        </button>
      </div>
      <div className="berth-cc-quick">
        <button
          type="button"
          className="berth-cc-module berth-cc-tile"
          aria-pressed={status.darkMode === true}
          aria-disabled={status.darkMode === null || undefined}
          onClick={switchDark}
        >
          <Chip on={status.darkMode === true}>
            <Glyph d={DARK} />
          </Chip>
          <span className="berth-cc-name">Mode sombre</span>
        </button>
        {/* Not a switch: Windows gives no do-not-disturb write, so it shows the state and opens Settings. */}
        <button type="button" className="berth-cc-module berth-cc-tile" aria-describedby={dndHint} onClick={openPage("notifications")}>
          <Chip on={status.dnd === true}>
            <Glyph d={DND} />
          </Chip>
          <span className="berth-cc-text">
            <span className="berth-cc-name">Ne pas déranger</span>
            <span className="berth-cc-state">{dndLabel(status.dnd)}</span>
          </span>
          <span id={dndHint} hidden>
            Ouvre les Paramètres de notifications
          </span>
        </button>
      </div>
    </div>
  );
}
