import type { CSSProperties } from "react";
import type { WidgetSize } from "../snapshot";
import { clockLabel, decimal, hasTier, lpDeltaLabel, matchQueueLabel, rankLabel } from "./format";
import type { LolEnded, LolView } from "./parse";
import { Champion, ItemsRow, SplashBackdrop, type SurfacePalette } from "./parts";

const column: CSSProperties = { display: "flex", flexDirection: "column", justifyContent: "space-between" };
const numStyle: CSSProperties = { fontWeight: 600, fontVariantNumeric: "tabular-nums", letterSpacing: "-0.02em" };

function outcome(win: boolean | null, palette: SurfacePalette): { label: string; color: string } {
  if (win === true) return { label: "Victoire", color: "var(--info)" };
  if (win === false) return { label: "Défaite", color: "var(--at-coral)" };
  return { label: "Fin de partie", color: palette.ink };
}

function durationMinutes(seconds: number): string {
  return `${Math.max(1, Math.round(seconds / 60))} min`;
}

function csPerMin(cs: number, seconds: number): string | null {
  if (seconds < 60) return null;
  return decimal((cs * 60) / seconds);
}

function rankAfterText(e: LolEnded): string | null {
  if (!hasTier(e.rankAfter)) return null;
  return `${rankLabel(e.rankAfter)} · ${e.rankAfter.lp} LP`;
}

function EndedSmall({ e, palette }: { e: LolEnded; palette: SurfacePalette }) {
  const cap: CSSProperties = { color: palette.ink2, fontSize: 12, lineHeight: "16px" };
  const res = outcome(e.win, palette);
  const rankLine = rankAfterText(e);
  return (
    <div className="berth-fill" style={column}>
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 6 }}>
        <span className="berth-ellipsis" style={{ fontSize: 12, lineHeight: "16px", fontWeight: 600, color: res.color }}>
          {res.label}
        </span>
        {e.durationS > 0 && <span style={{ ...cap, flex: "none" }}>{durationMinutes(e.durationS)}</span>}
      </div>
      <div>
        {e.lpDelta !== null ? (
          <div style={{ ...numStyle, fontSize: 28, lineHeight: "32px", color: e.lpDelta >= 0 ? "var(--info)" : "var(--at-coral)" }}>
            {lpDeltaLabel(e.lpDelta)}
          </div>
        ) : (
          <div style={{ ...numStyle, fontSize: 22, lineHeight: "26px", color: palette.ink }}>{`${e.kills} / ${e.deaths} / ${e.assists}`}</div>
        )}
        <div className="berth-ellipsis" style={{ fontSize: 13, lineHeight: "18px", fontWeight: 500, color: palette.ink }}>
          {e.champion}
        </div>
      </div>
      <div className="berth-ellipsis" style={cap}>
        {rankLine ?? matchQueueLabel(e.queueId, e.gameMode)}
      </div>
    </div>
  );
}

function EndedWide({ e, palette, retry }: { e: LolEnded; palette: SurfacePalette; retry: string }) {
  const cap: CSSProperties = { color: palette.ink2, fontSize: 12, lineHeight: "16px" };
  const res = outcome(e.win, palette);
  const label = matchQueueLabel(e.queueId, e.gameMode);
  const rankLine = rankAfterText(e);
  const rate = csPerMin(e.cs, e.durationS);
  const stats = [`${e.cs} CS`, rate !== null && `${rate} CS/min`, e.vision !== null && `Vision ${e.vision}`].filter(Boolean).join(" · ");
  return (
    <div className="berth-fill" style={column}>
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8 }}>
        <span className="berth-ellipsis" style={cap}>
          <span style={{ color: res.color, fontWeight: 600 }}>{res.label}</span>
          {` · ${label}`}
        </span>
        {e.durationS > 0 && <span style={{ ...cap, flex: "none" }}>{durationMinutes(e.durationS)}</span>}
      </div>
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 10 }}>
        <div style={{ display: "flex", alignItems: "center", gap: 10, minWidth: 0 }}>
          <Champion id={e.championId} name={e.champion} size={36} retry={retry} />
          <div style={{ minWidth: 0 }}>
            <div className="berth-ellipsis" style={{ fontSize: 15, lineHeight: "20px", fontWeight: 600, color: palette.ink }}>
              {e.champion}
            </div>
            <div style={{ ...numStyle, fontSize: 15, lineHeight: "20px", color: palette.ink }}>{`${e.kills} / ${e.deaths} / ${e.assists}`}</div>
          </div>
        </div>
        {(e.lpDelta !== null || rankLine !== null) && (
          <div style={{ textAlign: "right", flex: "none" }}>
            {e.lpDelta !== null && (
              <div style={{ ...numStyle, fontSize: 22, lineHeight: "26px", color: e.lpDelta >= 0 ? "var(--info)" : "var(--at-coral)" }}>
                {lpDeltaLabel(e.lpDelta)}
              </div>
            )}
            {rankLine !== null && <div style={cap}>{rankLine}</div>}
          </div>
        )}
      </div>
      <div className="berth-ellipsis" style={{ ...cap, paddingTop: 8, borderTop: `1px solid ${palette.line}`, fontVariantNumeric: "tabular-nums" }}>
        {stats}
      </div>
    </div>
  );
}

function EndedLarge({ e, palette, retry }: { e: LolEnded; palette: SurfacePalette; retry: string }) {
  const cap: CSSProperties = { color: palette.ink2, fontSize: 12, lineHeight: "16px" };
  const res = outcome(e.win, palette);
  const label = matchQueueLabel(e.queueId, e.gameMode);
  const rankLine = rankAfterText(e);
  const rate = csPerMin(e.cs, e.durationS);
  return (
    <div className="berth-fill" style={column}>
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "flex-start", gap: 8 }}>
        <div style={{ minWidth: 0 }}>
          <div style={{ display: "flex", alignItems: "baseline", gap: 8 }}>
            <span style={{ fontSize: 22, lineHeight: "26px", fontWeight: 600, color: res.color }}>{res.label}</span>
            {e.lpDelta !== null && (
              <span style={{ ...numStyle, fontSize: 18, lineHeight: "22px", color: e.lpDelta >= 0 ? "var(--info)" : "var(--at-coral)" }}>
                {lpDeltaLabel(e.lpDelta)}
              </span>
            )}
          </div>
          {rankLine !== null && <div style={cap}>{rankLine}</div>}
        </div>
        <div style={{ textAlign: "right", flex: "none" }}>
          <div style={cap}>{label}</div>
          {e.durationS > 0 && <div style={{ ...cap, fontVariantNumeric: "tabular-nums" }}>{clockLabel(e.durationS)}</div>}
        </div>
      </div>

      <div style={{ display: "flex", alignItems: "center", gap: 12, minWidth: 0 }}>
        <Champion id={e.championId} name={e.champion} size={44} retry={retry} />
        <div style={{ minWidth: 0 }}>
          <div className="berth-ellipsis" style={{ fontSize: 18, lineHeight: "22px", fontWeight: 600, color: palette.ink }}>
            {e.champion}
          </div>
          <div style={{ ...numStyle, fontSize: 20, lineHeight: "24px", color: palette.ink }}>{`${e.kills} / ${e.deaths} / ${e.assists}`}</div>
        </div>
      </div>

      <div
        style={{
          display: "grid",
          gridTemplateColumns: e.vision !== null ? "1fr 1fr 1fr" : "1fr 1fr",
          gap: 8,
          paddingTop: 10,
          borderTop: `1px solid ${palette.line}`,
        }}
      >
        <div>
          <div style={cap}>Sbires</div>
          <div style={{ ...numStyle, fontSize: 16, lineHeight: "20px", color: palette.ink }}>{e.cs}</div>
          {rate !== null && <div style={cap}>{`${rate}/min`}</div>}
        </div>
        {e.vision !== null && (
          <div>
            <div style={cap}>Vision</div>
            <div style={{ ...numStyle, fontSize: 16, lineHeight: "20px", color: palette.ink }}>{e.vision}</div>
          </div>
        )}
        <div style={{ textAlign: "right" }}>
          <div style={cap}>Durée</div>
          <div style={{ ...numStyle, fontSize: 16, lineHeight: "20px", color: palette.ink }}>
            {e.durationS > 0 ? durationMinutes(e.durationS) : "—"}
          </div>
        </div>
      </div>

      <ItemsRow items={e.items} size={32} retry={retry} />
    </div>
  );
}

/** Post-game summary view across small, wide, and large sizes. */
export function EndedTile({ size, view }: { size: WidgetSize; view: LolView }) {
  const e = view.ended;
  if (e === undefined) return null;
  const retry = `${view.live}:${e.championId ?? ""}`;
  return (
    <SplashBackdrop championId={e.championId} retry={retry}>
      {(palette) => {
        if (size === "small") return <EndedSmall e={e} palette={palette} />;
        return size === "wide" ? <EndedWide e={e} palette={palette} retry={retry} /> : <EndedLarge e={e} palette={palette} retry={retry} />;
      }}
    </SplashBackdrop>
  );
}
