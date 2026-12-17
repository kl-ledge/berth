import { formatRate, type NetworkData } from "@berth/widgets";
import type { StatusItem } from "../../../lib/ipc";
import type { StatusView } from "../../../lib/snapshot";
import { batteryNote } from "./battery";

/** The lines of the status bubble. */
export interface TipLines {
  /** The first, bold line. */
  title: string;
  /** The second line; `null` when there is none. */
  detail: string | null;
  /** The download and upload rates, each with its arrow; `null` when they are not shown. */
  rates: { down: string; up: string } | null;
  /** Whether the bubble warns of a low charge. */
  low: boolean;
}

/**
 * The lines of the network bubble. The kind comes from the bar's view of the link, the
 * name and the rates from the network widget.
 * @param status - The readouts from the snapshot.
 * @param network - The network widget's data; `null` while it has not published.
 * @returns The lines.
 */
function networkLines(status: StatusView, network: NetworkData | null): TipLines {
  const kind = status.network.kind;
  if (kind === "offline") return { title: "Hors ligne", detail: "Aucune connexion", rates: null, low: false };
  const name = network?.name ?? null;
  let title: string;
  if (kind === "wifi") title = name ? `Wi-Fi · ${name}` : "Wi-Fi";
  else if (kind === "wired") title = name ?? "Par câble";
  else title = "Réseau inconnu";
  if (!network) return { title, detail: "…", rates: null, low: false };
  return { title, detail: null, rates: { down: `↓ ${formatRate(network.down)}`, up: `↑ ${formatRate(network.up)}` }, low: false };
}

/**
 * The lines of the bubble that opens under a status pictogram.
 * @param item - The pictogram hovered.
 * @param status - The readouts from the snapshot.
 * @param network - The network widget's data; `null` while it has not published.
 * @returns The lines, or `null` when the item's hardware is absent.
 */
export function tipLines(item: StatusItem, status: StatusView, network: NetworkData | null): TipLines | null {
  if (item === "volume") {
    if (!status.volume) return null;
    const title = status.volume.muted ? "Son coupé" : `Volume ${status.volume.percent} %`;
    return { title, detail: status.outputs.find((o) => o.current)?.name ?? null, rates: null, low: false };
  }
  if (item === "network") return networkLines(status, network);
  if (!status.battery) return null;
  const note = batteryNote(status.battery);
  return { title: `Batterie ${status.battery.percent} %`, detail: note.text, rates: null, low: note.low };
}
