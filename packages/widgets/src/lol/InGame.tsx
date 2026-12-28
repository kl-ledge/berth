import type { CSSProperties } from "react";
import type { WidgetSize } from "../snapshot";
import { clockLabel, decimal, matchQueueLabel } from "./format";
import type { LolInGame, LolView } from "./parse";
import { Champion, ItemsRow, SplashBackdrop, type SurfacePalette } from "./parts";

const column: CSSProperties = { display: "flex", flexDirection: "column", justifyContent: "space-between" };
const numStyle: CSSProperties = { fontWeight: 600, fontVariantNumeric: "tabular-nums", letterSpacing: "-0.02em" };

function csPerMin(cs: number, seconds: number): string | null {
  if (seconds < 60) return null;
  return decimal((cs * 60) / seconds);
}

function TeamScore({ g, palette }: { g: LolInGame; palette: SurfacePalette }) {
  return (
    <span style={{ display: "inline-flex", alignItems: "baseline", gap: 4, fontVariantNumeric: "tabular-nums", fontWeight: 600 }}>
      <span style={{ color: "var(--info)" }}>{g.allyKills}</span>
      <span style={{ color: palette.ink2, fontWeight: 400 }}>–</span>
      <span style={{ color: "var(--at-coral)" }}>{g.enemyKills}</span>
    </span>
  );
}

function InGameSmall({ g, palette }: { g: LolInGame; palette: SurfacePalette }) {
  const cap: CSSProperties = { color: palette.ink2, fontSize: 12, lineHeight: "16px" };
  return (
    <div className="berth-fill" style={column}>
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 6 }}>
        <span style={{ ...cap, color: "var(--info)", fontWeight: 500 }}>En partie</span>
        <span style={{ ...cap, fontVariantNumeric: "tabular-nums" }}>{clockLabel(g.gameTimeS)}</span>
      </div>
      <div>
        <div className="berth-ellipsis" style={{ fontSize: 15, lineHeight: "20px", fontWeight: 600, color: palette.ink }}>
          {g.champion}
        </div>
        <div style={{ ...numStyle, fontSize: 22, lineHeight: "28px", color: palette.ink }}>{`${g.kills} / ${g.deaths} / ${g.assists}`}</div>
      </div>
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "baseline", fontSize: 12, lineHeight: "16px" }}>
        <TeamScore g={g} palette={palette} />
        <span style={{ color: palette.ink2, fontVariantNumeric: "tabular-nums" }}>{`${g.cs} CS`}</span>
      </div>
    </div>
  );
}

function InGameWide({ g, palette, retry }: { g: LolInGame; palette: SurfacePalette; retry: string }) {
  const cap: CSSProperties = { color: palette.ink2, fontSize: 12, lineHeight: "16px" };
  const label = matchQueueLabel(g.queueId, g.gameMode);
  return (
    <div className="berth-fill" style={column}>
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8 }}>
        <span className="berth-ellipsis" style={cap}>
          <span style={{ color: "var(--info)", fontWeight: 500 }}>En partie</span>
          {` · ${label}`}
        </span>
        <span style={{ ...cap, fontVariantNumeric: "tabular-nums", flex: "none" }}>{clockLabel(g.gameTimeS)}</span>
      </div>
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 10 }}>
        <div style={{ display: "flex", alignItems: "center", gap: 10, minWidth: 0 }}>
          <Champion id={g.championId} name={g.champion} size={36} retry={retry} />
          <div style={{ minWidth: 0 }}>
            <div className="berth-ellipsis" style={{ fontSize: 16, lineHeight: "20px", fontWeight: 600, color: palette.ink }}>
              {g.champion}
            </div>
            <div style={cap}>{`Niv. ${g.level}`}</div>
          </div>
        </div>
        <div style={{ ...numStyle, fontSize: 24, lineHeight: "28px", color: palette.ink, flex: "none" }}>
          {`${g.kills} / ${g.deaths} / ${g.assists}`}
        </div>
      </div>
      <div
        style={{
          display: "flex",
          justifyContent: "space-between",
          alignItems: "center",
          paddingTop: 8,
          borderTop: `1px solid ${palette.line}`,
          fontSize: 12,
          lineHeight: "16px",
        }}
      >
        <div style={{ display: "flex", alignItems: "baseline", gap: 6 }}>
          <span style={cap}>Équipes</span>
          <TeamScore g={g} palette={palette} />
        </div>
        <span style={{ ...cap, fontVariantNumeric: "tabular-nums" }}>{`${g.cs} CS · Vision ${g.vision}`}</span>
      </div>
    </div>
  );
}

function InGameLarge({ g, palette, retry }: { g: LolInGame; palette: SurfacePalette; retry: string }) {
  const cap: CSSProperties = { color: palette.ink2, fontSize: 12, lineHeight: "16px" };
  const label = matchQueueLabel(g.queueId, g.gameMode);
  const rate = csPerMin(g.cs, g.gameTimeS);
  const total = g.allyKills + g.enemyKills;
  const allyPct = total === 0 ? 50 : Math.round((100 * g.allyKills) / total);
  return (
    <div className="berth-fill" style={column}>
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8 }}>
        <span className="berth-ellipsis" style={cap}>
          <span style={{ color: "var(--info)", fontWeight: 500 }}>En partie</span>
          {` · ${label}`}
        </span>
        <span style={{ ...numStyle, fontSize: 13, lineHeight: "16px", color: palette.ink, flex: "none" }}>{clockLabel(g.gameTimeS)}</span>
      </div>

      <div style={{ display: "flex", alignItems: "center", gap: 12, minWidth: 0 }}>
        <Champion id={g.championId} name={g.champion} size={44} retry={retry} />
        <div style={{ minWidth: 0 }}>
          <div className="berth-ellipsis" style={{ fontSize: 20, lineHeight: "24px", fontWeight: 600, color: palette.ink }}>
            {g.champion}
          </div>
          <div style={cap}>{`Niveau ${g.level}`}</div>
        </div>
      </div>

      <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "baseline", fontSize: 13, lineHeight: "18px" }}>
          <span style={{ color: "var(--info)", fontWeight: 600, fontVariantNumeric: "tabular-nums" }}>{`Alliés ${g.allyKills}`}</span>
          <span style={{ color: "var(--at-coral)", fontWeight: 600, fontVariantNumeric: "tabular-nums" }}>{`${g.enemyKills} Ennemis`}</span>
        </div>
        <div
          aria-hidden="true"
          className="berth-track"
          style={{ display: "flex", height: 4, borderRadius: 999, overflow: "hidden", background: palette.raise, gap: 2 }}
        >
          <div style={{ width: `${allyPct}%`, background: "var(--info)" }} />
          <div style={{ flex: 1, background: "var(--at-coral)" }} />
        </div>
      </div>

      <div
        style={{
          display: "grid",
          gridTemplateColumns: "1.4fr 1fr 0.7fr",
          gap: 8,
          paddingTop: 10,
          borderTop: `1px solid ${palette.line}`,
        }}
      >
        <div>
          <div style={cap}>K / D / A</div>
          <div style={{ ...numStyle, fontSize: 18, lineHeight: "22px", color: palette.ink }}>{`${g.kills} / ${g.deaths} / ${g.assists}`}</div>
        </div>
        <div>
          <div style={cap}>Sbires</div>
          <div style={{ ...numStyle, fontSize: 18, lineHeight: "22px", color: palette.ink }}>{g.cs}</div>
          {rate !== null && <div style={cap}>{`${rate}/min`}</div>}
        </div>
        <div style={{ textAlign: "right" }}>
          <div style={cap}>Vision</div>
          <div style={{ ...numStyle, fontSize: 18, lineHeight: "22px", color: palette.ink }}>{g.vision}</div>
        </div>
      </div>

      <ItemsRow items={g.items} size={28} retry={retry} />
    </div>
  );
}

/** Live in-game score view across small, wide, and large sizes. */
export function InGameTile({ size, view }: { size: WidgetSize; view: LolView }) {
  const g = view.inGame;
  if (g === undefined) return null;
  const retry = `${view.live}:${g.championId ?? ""}`;
  return (
    <SplashBackdrop championId={g.championId} retry={retry}>
      {(palette) => {
        if (size === "small") return <InGameSmall g={g} palette={palette} />;
        return size === "wide" ? <InGameWide g={g} palette={palette} retry={retry} /> : <InGameLarge g={g} palette={palette} retry={retry} />;
      }}
    </SplashBackdrop>
  );
}
