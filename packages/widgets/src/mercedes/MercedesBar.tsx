import { BarItem, barCaption } from "../BarItem";
import type { BarWidgetProps } from "../types";
import { endLine } from "./format";
import { Bolt } from "./Mercedes";
import type { MercedesData } from "./parse";
import { HeatIcon } from "./PreheatButton";

/** The line's end: « · pleine à 10:49 » while charging, « · charge terminée » in green once done, else the range. */
function Tail({ d }: { d: MercedesData }) {
  const end = d.charge === "charging" ? endLine(d) : "";
  if (end) return <span style={barCaption}>{`· ${end.charAt(0).toLowerCase()}${end.slice(1)}`}</span>;
  if (d.charge === "done") return <span style={{ color: "var(--success)" }}>· charge terminée</span>;
  return <span style={barCaption}>{`· ${d.rangeKm === null ? "—" : `${d.rangeKm} km`}`}</span>;
}

/**
 * The Mercedes widget in the top bar: the bolt while plugged, the coral heat icon while
 * preheating, « EQA 250+ 72 % », then the end of the charge, « charge terminée » or the
 * range; « Mercedes · pas connecté » without an account.
 * @param props - The Mercedes source's view, `null` until it publishes.
 * @returns The bar item.
 */
export function MercedesBar({ data }: BarWidgetProps<MercedesData | null>) {
  if (!data || data.state === "unset") {
    return (
      <BarItem label="Mercedes">
        <span style={barCaption}>Mercedes · pas connecté</span>
      </BarItem>
    );
  }
  return (
    <BarItem label="Mercedes">
      {data.charge !== null && data.charge !== "unplugged" && <Bolt done={data.charge === "done"} />}
      {data.preheat === "on" && (
        <span data-heat="" style={{ display: "inline-flex", color: "var(--at-coral)" }}>
          <HeatIcon size={14} />
        </span>
      )}
      <span style={{ fontVariantNumeric: "tabular-nums" }}>{`${data.car} ${data.soc === null ? "—" : `${data.soc} %`}`}</span>
      <Tail d={data} />
    </BarItem>
  );
}
