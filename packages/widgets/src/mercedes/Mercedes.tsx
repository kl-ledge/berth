import { useContext, type CSSProperties, type ReactNode } from "react";
import { WidgetActionsContext } from "../actions";
import type { WidgetSize } from "../snapshot";
import { Tile } from "../Tile";
import type { WidgetProps } from "../types";
import { ageText, chargeLabel, endLine, isStale, kw, programLabel, seenAt } from "./format";
import type { MercedesData } from "./parse";
import { PreheatButton } from "./PreheatButton";

const BOLT = "M13.5 2 5 13.5h6L10 22l9-12h-6.2z";
const WARN = "var(--warning)";

const column: CSSProperties = {
  display: "flex",
  flexDirection: "column",
  justifyContent: "space-between",
  color: "var(--at-ink)",
  fontVariantNumeric: "tabular-nums",
};
/** The mockup's `.cap`: the header line and the wide tile's bottom line. */
const cap: CSSProperties = {
  fontSize: 12,
  lineHeight: "16px",
  color: "var(--at-ink2)",
  display: "flex",
  justifyContent: "space-between",
  alignItems: "center",
  gap: 6,
  whiteSpace: "nowrap",
  minHeight: 24,
};
/** The mockup's `.ln`: one line of 12 px text cut with an ellipsis. */
const line: CSSProperties = { fontSize: 12, lineHeight: "16px", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" };
const muted: CSSProperties = { ...line, color: "var(--at-ink2)" };

/** The figure's size per tile size, from the mockup; the large one shrinks at 100 %. */
const BIG: Record<WidgetSize, number> = { small: 34, wide: 40, large: 56 };
/** The gauge's height per tile size. */
const GAUGE: Record<WidgetSize, number> = { small: 6, wide: 8, large: 10 };

const plugged = (d: MercedesData) => d.charge !== null && d.charge !== "unplugged";
const charging = (d: MercedesData) => d.charge === "charging";
const percent = (d: MercedesData) => (d.soc === null ? "—" : `${d.soc} %`);
const range = (d: MercedesData) => (d.rangeKm === null ? "—" : `${d.rangeKm} km`);
/** « Pleine à 10:49 » while charging with an end time, else empty. */
const ending = (d: MercedesData) => (charging(d) ? endLine(d) : "");

/** The colour of the state label: coral while charging, green once done, the ink otherwise. */
function tone(d: MercedesData): string | undefined {
  if (d.charge === "charging") return "var(--at-coral)";
  if (d.charge === "done") return "var(--success)";
  return undefined;
}

/** The second line under the state label in the wide and large tiles. */
function detail(d: MercedesData): string {
  if (d.charge === "charging") return d.powerKw === null ? "" : kw(d.powerKw);
  if (d.charge === "done" || d.charge === "paused") return "Branchée";
  return "";
}

/** The gauge's fill: green once done, amber under 20 % out of charge, coral otherwise. */
function fill(d: MercedesData, soc: number): string {
  if (d.charge === "done") return "var(--success)";
  if (soc < 20 && !charging(d)) return WARN;
  return "var(--at-coral)";
}

/**
 * The plug bolt next to the car's name: coral, green once the charge is done.
 * @param props - `done`, whether the charge is done.
 * @returns The icon, hidden from assistive technology.
 */
export function Bolt({ done }: { done: boolean }) {
  return (
    <svg width={14} height={14} viewBox="0 0 24 24" aria-hidden="true" style={{ flex: "none" }}>
      <path d={BOLT} fill={done ? "var(--success)" : "var(--at-coral)"} />
    </svg>
  );
}

/** The battery gauge, with a tick at the charge limit under 100 %. */
function Gauge({ d, height }: { d: MercedesData; height: number }) {
  const soc = Math.min(100, Math.max(0, d.soc ?? 0));
  return (
    <div
      aria-hidden="true"
      className="berth-track"
      style={{ position: "relative", height, borderRadius: 99, background: "var(--at-raise)", overflow: "hidden" }}
    >
      <div data-gauge="" style={{ height: "100%", borderRadius: 99, width: `${soc}%`, background: fill(d, soc) }} />
      {d.limit !== null && d.limit < 100 && (
        <span
          data-limit=""
          style={{ position: "absolute", top: 0, bottom: 0, width: 2, background: "var(--at-ink2)", left: `calc(${d.limit}% - 1px)` }}
        />
      )}
    </div>
  );
}

/** How long ago the car last sent anything (`seenAt`), amber past an hour; « Reconnecte-toi » in amber when the account must sign in again. */
function Age({ d, now }: { d: MercedesData; now: Date }) {
  if (d.state === "reauth") return <span style={{ color: WARN }}>Reconnecte-toi</span>;
  const at = seenAt(d);
  if (at === null) return null;
  const age = ageText(at, now);
  return isStale(at, now) ? <span style={{ color: WARN }}>{`Relevé ${age}`}</span> : <span>{age}</span>;
}

/** The header: the car's name and its bolt, then `right` and the preheat button when it can be used. */
function Header({ d, right }: { d: MercedesData; right?: ReactNode }) {
  return (
    <div style={cap}>
      <span style={{ display: "inline-flex", gap: 4, alignItems: "center", minWidth: 0 }}>
        <span className="berth-ellipsis">{d.car}</span>
        {plugged(d) && <Bolt done={d.charge === "done"} />}
      </span>
      <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
        {right}
        {d.state === "ready" && d.preheatAvailable && <PreheatButton preheat={d.preheat} />}
      </span>
    </div>
  );
}

function Big({ d, size }: { d: MercedesData; size: number }) {
  return (
    <div style={{ fontSize: size, fontWeight: 600, letterSpacing: "-0.02em", lineHeight: 1, whiteSpace: "nowrap", flex: "none" }}>{percent(d)}</div>
  );
}

/** « Se connecter… »: opens the Widgets settings page. */
function SignIn() {
  const { openWidgetSettings } = useContext(WidgetActionsContext);
  return (
    <button
      type="button"
      className="berth-button"
      style={{ height: 24, padding: "0 9px", borderRadius: 8, fontSize: 12, lineHeight: "normal", alignSelf: "flex-start" }}
      onClick={openWidgetSettings}
    >
      Se connecter…
    </button>
  );
}

/** The texts of a waiting view: the first reading on its way, or in amber, Mercedes not answering. */
const WAIT = {
  pending: {
    label: "Relevé en attente…",
    detail: "Premier relevé en cours",
    short: "En attente…",
    shortDetail: "Premier relevé",
    color: "var(--at-ink2)",
  },
  down: { label: "Pas de réponse", detail: "Nouvel essai dans 5 min", short: "Pas de réponse", shortDetail: "Essai dans 5 min", color: WARN },
};

/**
 * Signed in, no reading has given values yet: the car's name, « — % » in grey, an empty gauge,
 * dashes for the values and what the source is waiting for; no preheat button.
 */
function Waiting({ d, size }: { d: MercedesData; size: WidgetSize }) {
  const w = d.unreachable ? WAIT.down : WAIT.pending;
  const large = size === "large";
  const figure = (
    <div
      style={{
        fontSize: BIG[size],
        fontWeight: 600,
        letterSpacing: "-0.02em",
        lineHeight: 1,
        whiteSpace: "nowrap",
        flex: "none",
        color: "var(--at-ink2)",
      }}
    >
      — %
    </div>
  );
  const header = (
    <div style={cap}>
      <span className="berth-ellipsis">{d.car}</span>
    </div>
  );
  if (size === "small") {
    return (
      <>
        {header}
        {figure}
        <Gauge d={d} height={GAUGE.small} />
        <div>
          <div style={{ ...line, color: w.color }}>{w.short}</div>
          <div style={muted}>{w.shortDetail}</div>
        </div>
      </>
    );
  }
  return (
    <>
      {header}
      <div style={{ display: "flex", alignItems: "flex-end", justifyContent: "space-between", gap: 10 }}>
        {figure}
        <div style={{ textAlign: "right", minWidth: 0, paddingBottom: large ? 4 : undefined }}>
          <div
            style={
              large
                ? { fontSize: 14, fontWeight: 600, lineHeight: "18px", color: w.color }
                : { ...line, fontSize: 13, fontWeight: 600, color: w.color }
            }
          >
            {w.label}
          </div>
          <div style={large ? { ...muted, fontSize: 13 } : muted}>{w.detail}</div>
        </div>
      </div>
      <Gauge d={d} height={GAUGE[size]} />
      {large ? (
        <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 14 }}>
          <Pair value="—" caption="Autonomie" muted />
          <Pair value="—" caption="Fin de charge" right muted />
          <Pair value="—" caption="Limite de charge" muted />
          <Pair value="—" caption="Programme" right muted />
        </div>
      ) : (
        <div style={{ ...cap, minHeight: 16 }}>
          <span>— km</span>
        </div>
      )}
    </>
  );
}

/** No account linked yet: « Pas connecté » and a button to the settings. */
function Unset({ size }: { size: WidgetSize }) {
  return (
    <Tile size={size}>
      <div className="berth-fill" style={column}>
        <div style={cap}>
          <span>Mercedes</span>
        </div>
        <div>
          <div style={{ fontSize: size === "small" ? 15 : 17, fontWeight: 600 }}>Pas connecté</div>
          <div style={{ ...muted, whiteSpace: "normal" }}>Connecte ton compte Mercedes me.</div>
        </div>
        <SignIn />
      </div>
    </Tile>
  );
}

/** The small tile's two bottom lines: the label and the end or the range, else the range and a stale age. */
function SmallLines({ d, now }: { d: MercedesData; now: Date }) {
  if (d.state === "reauth") return <SignIn />;
  const label = chargeLabel(d.charge);
  if (label !== null) {
    return (
      <div>
        <div style={{ ...line, color: tone(d) }}>{label}</div>
        <div style={muted}>{ending(d) || range(d)}</div>
      </div>
    );
  }
  const at = seenAt(d);
  const stale = at !== null && isStale(at, now);
  return (
    <div>
      <div style={line}>{range(d)}</div>
      <div style={line}>{stale ? <Age d={d} now={now} /> : "\u00a0"}</div>
    </div>
  );
}

function Small({ d, now }: { d: MercedesData; now: Date }) {
  return (
    <>
      <Header d={d} />
      <Big d={d} size={BIG.small} />
      <Gauge d={d} height={GAUGE.small} />
      <SmallLines d={d} now={now} />
    </>
  );
}

/** The figure, with the state label and its detail on the right. */
function Figure({ d, size }: { d: MercedesData; size: "wide" | "large" }) {
  const large = size === "large";
  const big = large && d.soc !== null && d.soc > 99 ? 50 : BIG[size];
  return (
    <div style={{ display: "flex", alignItems: "flex-end", justifyContent: "space-between", gap: 10 }}>
      <Big d={d} size={big} />
      <div style={{ textAlign: "right", minWidth: 0, paddingBottom: large ? 4 : undefined }}>
        <div
          style={
            large ? { fontSize: 14, fontWeight: 600, lineHeight: "18px", color: tone(d) } : { ...line, fontSize: 13, fontWeight: 600, color: tone(d) }
          }
        >
          {chargeLabel(d.charge) ?? ""}
        </div>
        <div style={large ? { ...muted, fontSize: 13 } : muted}>{detail(d)}</div>
      </div>
    </div>
  );
}

function Wide({ d, now }: { d: MercedesData; now: Date }) {
  return (
    <>
      <Header d={d} right={<Age d={d} now={now} />} />
      <Figure d={d} size="wide" />
      <Gauge d={d} height={GAUGE.wide} />
      <div style={{ ...cap, color: "var(--at-ink)", minHeight: 16 }}>
        <span>{range(d)}</span>
        <span>{ending(d)}</span>
      </div>
    </>
  );
}

/** One value and its caption in the large tile's two-column bottom; `muted` greys the value. */
function Pair({ value, caption, right, muted: grey }: { value: string; caption: string; right?: boolean; muted?: boolean }) {
  return (
    <div style={right ? { textAlign: "right" } : undefined}>
      <b style={{ display: "block", fontSize: 18, lineHeight: "22px", fontWeight: 600, color: grey ? "var(--at-ink2)" : undefined }}>{value}</b>
      <span style={{ fontSize: 12, lineHeight: "16px", color: "var(--at-ink2)" }}>{caption}</span>
    </div>
  );
}

function Large({ d, now }: { d: MercedesData; now: Date }) {
  const end = charging(d) ? d.endTime : null;
  return (
    <>
      <Header d={d} right={<Age d={d} now={now} />} />
      <Figure d={d} size="large" />
      <Gauge d={d} height={GAUGE.large} />
      <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 14 }}>
        <Pair value={range(d)} caption="Autonomie" />
        <Pair value={end ?? "—"} caption={end === null ? "Fin de charge" : d.endDay ? "Pleine demain à" : "Pleine à"} right />
        <Pair value={d.limit === null ? "—" : `${d.limit} %`} caption="Limite de charge" />
        <Pair value={programLabel(d.program)} caption="Programme" right />
      </div>
    </>
  );
}

/**
 * The Mercedes widget: the car's battery, its charge and its range. Small: the figure, the
 * gauge, the state label and the end of the charge (or the range). Wide: the age of the
 * reading, the charging power and the range under the gauge. Large: the same composition
 * with range, end of charge, charge limit and program in two columns. The preheat button
 * sits in the header while preheating can be used. Without an account, « Pas connecté » and
 * « Se connecter… »; signed in before any reading gave values, « Relevé en attente… » (« Pas de
 * réponse » in amber once a reading failed); when the account must sign in again, the last values with
 * « Reconnecte-toi » (« Se connecter… » in the small tile).
 * @param props - Tile size, the source's view (`null` until it publishes) and `now`.
 * @returns The tile.
 */
export function Mercedes({ size, data, now }: WidgetProps<MercedesData | null>) {
  if (!data || data.state === "unset") return <Unset size={size} />;
  if (data.state === "waiting") {
    return (
      <Tile size={size}>
        <div className="berth-fill" style={column}>
          <Waiting d={data} size={size} />
        </div>
      </Tile>
    );
  }
  const Body = size === "small" ? Small : size === "wide" ? Wide : Large;
  return (
    <Tile size={size}>
      <div className="berth-fill" style={column}>
        <Body d={data} now={now} />
      </div>
    </Tile>
  );
}
