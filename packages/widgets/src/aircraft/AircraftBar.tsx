import { BarItem, BarText, barCaption } from "../BarItem";
import type { BarWidgetProps } from "../types";
import { retryMinutes, routeLine } from "./format";
import type { AircraftView, Plane } from "./parse";

/** The nearest aircraft, or `undefined` when there is none. */
function nearest(planes: Plane[]): Plane | undefined {
  return planes.reduce<Plane | undefined>((best, plane) => (best === undefined || plane.distanceKm < best.distanceKm ? plane : best), undefined);
}

/** « 1 avion », « 3 avions ». */
const count = (n: number) => `${n} avion${n > 1 ? "s" : ""}`;

/**
 * The aircraft widget in the top bar: the count and the nearest flight with its route,
 * « Aucun avion » when the sky is empty, and one short line for the other states.
 * @param props - The aircraft source's view, `null` until it publishes, and `now`.
 * @returns The bar item.
 */
export function AircraftBar({ data, now }: BarWidgetProps<AircraftView | null>) {
  const plain = (text: string) => (
    <BarItem label="Avions">
      <span aria-hidden="true">✈</span>
      <span style={barCaption}>{text}</span>
    </BarItem>
  );
  if (!data || data.state === "loading") return plain("…");
  if (data.state === "unset") return plain("Position à choisir");
  if (data.state === "unavailable") return plain(`Indisponible, nouvel essai dans ${retryMinutes(data.retryAtMs, now)} min`);
  const plane = nearest(data.aircraft);
  if (!plane) return plain("Aucun avion");
  const route = routeLine(plane);
  const line = route ? `${plane.callsign} · ${route}` : plane.callsign;
  return (
    <BarItem label="Avions" title={line}>
      <span aria-hidden="true">✈</span>
      <span style={barCaption}>{count(data.total)}</span>
      <BarText text={line} maxWidth={240} />
    </BarItem>
  );
}
