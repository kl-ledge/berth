import { BarItem, barCaption } from "../BarItem";
import type { BarWidgetProps } from "../types";
import type { SystemData } from "./parse";
import { isHot } from "./System";

const percent = (used: number, total: number) => (total > 0 ? Math.round((used * 100) / total) : 0);
const hot = (on: boolean) => (on ? { color: "var(--warning)" } : undefined);

/**
 * The system widget in the top bar: « CPU 12 % GPU 8 % RAM 48 % », each turning amber
 * from 90 %, « … » until the first measure.
 * @param props - The system source's data, `null` until it publishes.
 * @returns The bar item.
 */
export function SystemBar({ data }: BarWidgetProps<SystemData | null>) {
  if (!data) {
    return (
      <BarItem label="Système">
        <span style={barCaption}>…</span>
      </BarItem>
    );
  }
  const cpu = data.cpu === null ? null : Math.round(data.cpu);
  const gpu = data.gpu === null ? null : Math.round(data.gpu);
  const mem = percent(data.memUsed, data.memTotal);
  return (
    <BarItem label="Système">
      <span style={barCaption}>CPU</span>
      <span style={{ fontVariantNumeric: "tabular-nums", ...hot(cpu !== null && cpu >= 90) }}>{cpu === null ? "…" : `${cpu} %`}</span>
      <span style={barCaption}>GPU</span>
      <span style={{ fontVariantNumeric: "tabular-nums", ...hot(gpu !== null && gpu >= 90) }}>{gpu === null ? "…" : `${gpu} %`}</span>
      <span style={barCaption}>RAM</span>
      <span style={{ fontVariantNumeric: "tabular-nums", ...hot(isHot(data.memUsed, data.memTotal)) }}>{`${mem} %`}</span>
    </BarItem>
  );
}
