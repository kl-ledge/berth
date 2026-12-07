import { intents, type StatusTarget } from "../../lib/ipc";
import type { NetworkView, StatusView } from "../../lib/snapshot";
import { send } from "./send";
import { BatteryIcon, NetworkIcon, VolumeIcon } from "./icons";

/** How the label names each network state; an unknown one is left out. */
const NETWORK: Record<NetworkView["kind"], string | null> = {
  wired: "par câble",
  wifi: "Wi-Fi",
  offline: "hors ligne",
  unknown: null,
};

/** The accessible name of each status button; `null` for absent hardware. */
export interface StatusLabels {
  /** The volume button. */
  sound: string | null;
  /** The network button. */
  network: string;
  /** The battery button. */
  battery: string | null;
}

/**
 * The status buttons' accessible names: the Settings page each opens and what its
 * pictogram says.
 * @param status - The readouts from the snapshot.
 * @returns For example « Son : volume 65 % », « Réseau : par câble », « Batterie : 80 % ».
 */
export function statusLabels(status: StatusView): StatusLabels {
  const network = NETWORK[status.network.kind];
  return {
    sound: status.volume ? `Son : ${status.volume.muted ? "volume coupé" : `volume ${status.volume.percent} %`}` : null,
    network: network ? `Réseau : ${network}` : "Réseau",
    battery: status.battery ? `Batterie : ${status.battery.percent} %` : null,
  };
}

/**
 * The status group: volume, network and battery pictograms, each a button that opens its
 * Windows Settings page (Sound, Network status, Battery saver), the owner's choice until
 * lot 4's control center. Absent hardware has no pictogram.
 * @param props - `status`: the readouts from the snapshot.
 * @returns The status group.
 */
export function Status({ status }: { status: StatusView }) {
  const labels = statusLabels(status);
  const open = (target: StatusTarget) => () => send("open_status_settings", intents.openStatusSettings(target));
  return (
    <div className="berth-bar-status" role="group" aria-label="État du système">
      {status.volume && labels.sound ? (
        <button type="button" className="bb berth-bar-state" aria-label={labels.sound} onClick={open("sound")}>
          <VolumeIcon muted={status.volume.muted} />
        </button>
      ) : null}
      <button type="button" className="bb berth-bar-state" aria-label={labels.network} onClick={open("network")}>
        <NetworkIcon network={status.network} />
      </button>
      {status.battery && labels.battery ? (
        <button type="button" className="bb berth-bar-state" aria-label={labels.battery} onClick={open("battery")}>
          <BatteryIcon percent={status.battery.percent} />
        </button>
      ) : null}
    </div>
  );
}
