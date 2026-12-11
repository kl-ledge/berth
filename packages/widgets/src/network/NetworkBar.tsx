import { BarItem, barCaption } from "../BarItem";
import type { BarWidgetProps } from "../types";
import { formatRate } from "./format";
import type { NetworkData } from "./parse";

/**
 * The network widget in the top bar: « ↓ 12,4 Mo/s ↑ 310,0 Ko/s », « Hors ligne » when
 * offline, « … » until the first measure.
 * @param props - The network source's data, `null` until it publishes.
 * @returns The bar item.
 */
export function NetworkBar({ data }: BarWidgetProps<NetworkData | null>) {
  if (!data) {
    return (
      <BarItem label="Réseau">
        <span style={barCaption}>…</span>
      </BarItem>
    );
  }
  if (data.link === "offline") {
    return (
      <BarItem label="Réseau">
        <span style={barCaption}>Hors ligne</span>
      </BarItem>
    );
  }
  return (
    <BarItem label="Réseau" title={data.name ?? undefined}>
      <span style={{ fontVariantNumeric: "tabular-nums" }}>{`↓ ${formatRate(data.down)}`}</span>
      <span style={{ ...barCaption, fontVariantNumeric: "tabular-nums" }}>{`↑ ${formatRate(data.up)}`}</span>
    </BarItem>
  );
}
