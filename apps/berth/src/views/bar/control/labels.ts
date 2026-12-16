import type { NetworkView, StatusView, Toggle } from "../../../lib/snapshot";

/** The network chip's state line, per kind. */
const NETWORK: Record<NetworkView["kind"], string> = {
  wired: "Par câble",
  wifi: "Wi-Fi",
  offline: "Hors ligne",
  unknown: "Inconnu",
};

/** How the status button's name says each network state, inside a sentence. */
const NETWORK_IN_SENTENCE: Record<NetworkView["kind"], string> = {
  wired: "réseau par câble",
  wifi: "réseau Wi-Fi",
  offline: "réseau hors ligne",
  unknown: "réseau inconnu",
};

/** The Bluetooth chip's state line, per state. */
const BLUETOOTH: Record<Toggle, string> = {
  on: "Activé",
  off: "Désactivé",
  absent: "Indisponible",
};

/**
 * The network chip's state line.
 * @param network - The network readout.
 * @returns « Par câble », « Wi-Fi », « Hors ligne » or « Inconnu ».
 */
export function networkLabel(network: NetworkView): string {
  return NETWORK[network.kind];
}

/**
 * The Bluetooth chip's state line.
 * @param toggle - The Bluetooth readout.
 * @returns « Activé », « Désactivé » or « Indisponible » without a usable radio.
 */
export function bluetoothLabel(toggle: Toggle): string {
  return BLUETOOTH[toggle];
}

/**
 * The status button's accessible name: what opens and what its pictograms show. Absent
 * hardware (no output, no battery) is left out, as its pictogram is.
 * @param status - The readouts from the snapshot.
 * @returns For example « Centre de contrôle : volume 65 %, réseau par câble ».
 */
export function statusButtonLabel(status: StatusView): string {
  const parts: string[] = [];
  if (status.volume) parts.push(status.volume.muted ? "volume coupé" : `volume ${status.volume.percent} %`);
  parts.push(NETWORK_IN_SENTENCE[status.network.kind]);
  if (status.battery) parts.push(`batterie ${status.battery.percent} %${status.battery.charging ? ", branchée" : ""}`);
  return `Centre de contrôle : ${parts.join(", ")}`;
}

/**
 * The do-not-disturb chip's state line, read from Windows.
 * @param dnd - Whether do-not-disturb is on; `null` when it could not be read.
 * @returns « Activé », « Désactivé » or « Inconnu ».
 */
export function dndLabel(dnd: boolean | null): string {
  if (dnd === null) return "Inconnu";
  return dnd ? "Activé" : "Désactivé";
}
