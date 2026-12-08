import type { CSSProperties, ReactNode } from "react";
import type { WidgetSize } from "../snapshot";
import { Tile } from "../Tile";
import type { WidgetProps } from "../types";
import { formatAltitude, formatDistance, formatSpeed, radarPoint, retryMinutes, routeLine } from "./format";
import type { AircraftView, Plane } from "./parse";

const LOADING = "…";
/** The plane glyph, nose up, in a 24 × 24 box. */
const PLANE =
  "M12 2c.8 0 1.3.9 1.3 2v5l7.7 4.6v2l-7.7-2.3v4.9l2.3 1.7v1.6L12 20.6l-3.6.9v-1.6l2.3-1.7v-4.9L3 15.6v-2l7.7-4.6V4c0-1.1.5-2 1.3-2z";
const RADAR = 168;

const caption: CSSProperties = { color: "var(--at-ink2)", fontSize: 12, lineHeight: "16px" };
const column: CSSProperties = { display: "flex", flexDirection: "column", justifyContent: "space-between" };
const header: CSSProperties = { ...caption, display: "flex", justifyContent: "space-between", gap: 8 };

const colorOf = (nearest: boolean) => (nearest ? "var(--at-coral)" : "var(--at-ink)");

/** The plane glyph turned to its course; a plane without one points north. */
function Glyph({ track, size, color }: { track: number | null; size: number; color: string }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true" style={{ flex: "none" }}>
      <path d={PLANE} fill={color} transform={`rotate(${track ?? 0} 12 12)`} />
    </svg>
  );
}

const count = (n: number) => `${n} avion${n > 1 ? "s" : ""}`;

/** « 11 300 m · 880 km/h · British Airways »: the airline only when the route took its place above. */
function detail(plane: Plane): string {
  const parts = [formatAltitude(plane.altitudeM)];
  if (plane.speedKmh !== null) parts.push(formatSpeed(plane.speedKmh));
  const routed = plane.origin !== null && plane.destination !== null;
  if (routed && plane.airline !== null) parts.push(plane.airline);
  return parts.join(" · ");
}

/** One line of the wide and large lists: glyph, callsign and route, details, distance. */
function Row({ plane, nearest }: { plane: Plane; nearest: boolean }) {
  return (
    <div style={{ display: "flex", alignItems: "center", gap: 10, height: 32 }}>
      <Glyph track={plane.track} size={18} color={colorOf(nearest)} />
      <div style={{ flex: 1, minWidth: 0 }}>
        <div className="berth-ellipsis" style={{ fontSize: 13, lineHeight: "16px", color: "var(--at-ink)" }}>
          <span style={{ fontWeight: 600 }}>{plane.callsign}</span> <span>{routeLine(plane)}</span>
        </div>
        <div className="berth-ellipsis" style={caption}>
          {detail(plane)}
        </div>
      </div>
      <div style={{ fontSize: 13, fontWeight: 600, color: "var(--at-ink)", fontVariantNumeric: "tabular-nums" }}>
        {formatDistance(plane.distanceKm)}
      </div>
    </div>
  );
}

function List({ planes }: { planes: Plane[] }) {
  return (
    <div>
      {planes.slice(0, 3).map((plane, i) => (
        <Row key={plane.callsign} plane={plane} nearest={i === 0} />
      ))}
    </div>
  );
}

function Header({ total, radiusKm }: { total: number; radiusKm: number }) {
  return (
    <div style={header}>
      <span>{`Au-dessus · ${count(total)}`}</span>
      <span>{`rayon ${radiusKm} km`}</span>
    </div>
  );
}

/** The sky around the house: rings at half and full radius, north up, the house in the middle. */
function Radar({ planes, radiusKm, total }: { planes: Plane[]; radiusKm: number; total: number }) {
  const c = RADAR / 2;
  const edge = c - 10;
  const label = { fontSize: 9, fill: "var(--at-ink2)" };
  return (
    <svg width={RADAR} height={RADAR} viewBox={`0 0 ${RADAR} ${RADAR}`} role="img" aria-label={`Radar : ${count(total)} à moins de ${radiusKm} km`}>
      <circle cx={c} cy={c} r={edge / 2} fill="none" stroke="var(--at-line2)" />
      <circle cx={c} cy={c} r={edge} fill="none" stroke="var(--at-line2)" />
      <path d={`M${c} ${c - edge}V${c + edge}M${c - edge} ${c}H${c + edge}`} stroke="var(--at-line)" />
      <text x={c} y={9} textAnchor="middle" style={{ ...label, fontSize: 10 }}>
        N
      </text>
      <text x={c + 3} y={c + edge / 2 - 3} style={label}>
        {radiusKm / 2}
      </text>
      <text x={c + 3} y={c + edge - 3} style={label}>
        {`${radiusKm} km`}
      </text>
      <path d={`M${c - 5} ${c + 1}l5-5 5 5v5h-10z`} fill="var(--at-ink2)" />
      {planes.map((plane, i) => {
        const { x, y } = radarPoint(plane.bearing, plane.distanceKm, radiusKm, edge);
        const color = colorOf(i === 0);
        return (
          <g key={plane.callsign} data-plane="">
            <g transform={`translate(${c + x - 8} ${c + y - 8}) scale(0.667)`}>
              <path d={PLANE} fill={color} transform={`rotate(${plane.track ?? 0} 12 12)`} />
            </g>
            {i === 0 && (
              <text x={c + x + 11} y={c + y + 4} style={{ fontSize: 11, fontWeight: 600, fill: color }}>
                {plane.callsign}
              </text>
            )}
          </g>
        );
      })}
    </svg>
  );
}

function SmallSky({ planes, total }: { planes: Plane[]; total: number }) {
  const nearest = planes[0]!;
  const routed = nearest.origin !== null && nearest.destination !== null;
  return (
    <div className="berth-fill" style={column}>
      <div style={header}>
        <span>Au-dessus</span>
        {total > 1 && <span>{`+${total - 1}`}</span>}
      </div>
      <div>
        <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
          <Glyph track={nearest.track} size={20} color={colorOf(true)} />
          <span className="berth-ellipsis" style={{ fontSize: 20, lineHeight: "24px", fontWeight: 600, color: "var(--at-ink)", minWidth: 0 }}>
            {nearest.callsign}
          </span>
        </div>
        <div className="berth-ellipsis" style={{ ...caption, marginTop: 4 }}>
          {routed ? `de ${nearest.origin}` : (nearest.airline ?? "")}
        </div>
        {routed && (
          <div className="berth-ellipsis" style={caption}>
            {`vers ${nearest.destination}`}
          </div>
        )}
      </div>
      <div style={{ display: "flex", justifyContent: "space-between", fontSize: 12, lineHeight: "16px", color: "var(--at-ink)" }}>
        <span>{formatAltitude(nearest.altitudeM)}</span>
        <span style={{ fontWeight: 600 }}>{formatDistance(nearest.distanceKm)}</span>
      </div>
    </div>
  );
}

const ICON_STROKE = { fill: "none", stroke: "var(--at-ink2)", strokeWidth: 2, strokeLinecap: "round" } as const;

/** The empty, unset and error cards: a pictogram, a title and one line. */
function Notice({ icon, title, line }: { icon: ReactNode; title: string; line: string }) {
  return (
    <div className="berth-fill" style={column}>
      <div style={caption}>Avions</div>
      <div>
        {icon}
        <div style={{ fontSize: 15, lineHeight: "20px", fontWeight: 600, marginTop: 6, color: "var(--at-ink)" }}>{title}</div>
        <div style={caption}>{line}</div>
      </div>
    </div>
  );
}

function Sky({ size, view }: { size: WidgetSize; view: Extract<AircraftView, { state: "ready" }> }) {
  const { aircraft, total, radiusKm } = view;
  if (aircraft.length === 0) {
    return <Notice icon={<Glyph track={45} size={28} color="var(--at-ink2)" />} title="Ciel dégagé" line={`Aucun avion à moins de ${radiusKm} km`} />;
  }
  if (size === "small") return <SmallSky planes={aircraft} total={total} />;
  if (size === "wide") {
    return (
      <div className="berth-fill" style={column}>
        <Header total={total} radiusKm={radiusKm} />
        <List planes={aircraft} />
      </div>
    );
  }
  return (
    <div className="berth-fill" style={{ display: "flex", flexDirection: "column", gap: 6 }}>
      <Header total={total} radiusKm={radiusKm} />
      <div style={{ display: "flex", justifyContent: "center" }}>
        <Radar planes={aircraft} radiusKm={radiusKm} total={total} />
      </div>
      <List planes={aircraft} />
    </div>
  );
}

function Body({ size, data, now }: WidgetProps<AircraftView | null>) {
  switch (data?.state) {
    case "ready":
      return <Sky size={size} view={data} />;
    case "unset":
      return (
        <Notice
          icon={
            <svg width={28} height={28} viewBox="0 0 24 24" aria-hidden="true" {...ICON_STROKE}>
              <path d="M12 21s-7-6.2-7-11.5a7 7 0 0 1 14 0C19 14.8 12 21 12 21z" />
              <circle cx="12" cy="9.5" r="2.5" />
            </svg>
          }
          title="Position non réglée"
          line="Lieu Météo ou aircraft.json"
        />
      );
    case "unavailable":
      return (
        <Notice
          icon={
            <svg width={28} height={28} viewBox="0 0 24 24" aria-hidden="true" {...ICON_STROKE}>
              <circle cx="12" cy="12" r="9" />
              <path d="M12 7.5v5.5M12 16.5v.01" />
            </svg>
          }
          title="Widget indisponible"
          line={`Nouvel essai dans ${retryMinutes(data.retryAtMs, now)}\u00a0min`}
        />
      );
    default:
      return (
        <div className="berth-fill" style={column}>
          <div style={caption}>Avions</div>
          <div style={{ ...caption, fontSize: 28, lineHeight: "32px" }}>{LOADING}</div>
        </div>
      );
  }
}

/**
 * The aircraft widget: the aircraft over the house, nearest first, in coral.
 * Small: the nearest, its route and how many others. Wide: the three nearest.
 * Large: a radar around the house and the three nearest. « Ciel dégagé » when
 * none is within the radius, « … » before the first answer.
 * @param props - Tile size, the latest view (`null` before the first one) and the time.
 */
export function Aircraft(props: WidgetProps<AircraftView | null>) {
  return (
    <Tile size={props.size}>
      <Body {...props} />
    </Tile>
  );
}
