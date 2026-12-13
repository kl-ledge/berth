import type { CSSProperties, ReactNode } from "react";
import type { WidgetSize } from "../snapshot";
import { Tile } from "../Tile";
import type { WidgetProps } from "../types";
import { EndedTile } from "./Ended";
import { decimal, hasTier, queueLabel, rankLabel, seenLabel } from "./format";
import { InGameTile } from "./InGame";
import type { LolData } from "./manifest";
import type { LolGame, LolQueueView, LolRank, LolView } from "./parse";
import { Champion, Dot, Dots, Emblem, caption } from "./parts";
import { QueueTile } from "./Queue";

const column: CSSProperties = { display: "flex", flexDirection: "column", justifyContent: "space-between" };
const strong: CSSProperties = { fontWeight: 600, color: "var(--at-ink)", fontVariantNumeric: "tabular-nums", letterSpacing: "-0.02em" };

/** What a tile shows once the queue is chosen and the unranked fallback applied. */
interface Shown {
  /** « Classé solo » or « Classé flex ». */
  caption: string;
  /** « en solo », « en flex », or « parties » when the data comes from every queue. */
  scope: string;
  data: LolQueueView;
  /** The queue's rank; `null` when it has none (an empty tier included), or when the tile shows every queue. */
  rank: LolRank | null;
  /** Changes when the source may have gained images it lacked: the client opened, a new read. */
  retry: string;
}

function shown(view: LolView, queue: "solo" | "flex"): Shown {
  const v = view[queue];
  const label = queue === "solo" ? "Classé solo" : "Classé flex";
  const rank = hasTier(v.rank) ? v.rank : null;
  const retry = `${view.live}:${view.seenAt ?? ""}`;
  // The fallback to every queue applies only when the queue has neither a rank nor a game.
  const empty = rank === null && v.recent.wins + v.recent.losses === 0;
  return empty
    ? { caption: label, scope: "parties", data: view.all, rank: null, retry }
    : { caption: label, scope: queue === "solo" ? "en solo" : "en flex", data: v, rank, retry };
}

const games = (data: LolQueueView) => data.recent.wins + data.recent.losses;
/** Win rate in whole percent, `null` without a game (never 0 / 0). */
const winRate = (data: LolQueueView) => {
  const n = games(data);
  return n === 0 ? null : Math.round((100 * data.recent.wins) / n);
};
const partie = (n: number) => `${n} ${n > 1 ? "parties" : "partie"}`;

function Points({ s, big, small }: { s: Shown; big: number; small?: boolean }) {
  if (s.rank === null) return null;
  return (
    <span style={{ display: "flex", alignItems: "baseline", gap: 4 }}>
      <span style={{ ...strong, fontSize: big, lineHeight: small ? "36px" : "42px" }}>{s.rank.lp}</span>
      <span style={caption}>LP</span>
    </span>
  );
}

/** The rank's name on one line, cut with an ellipsis (whole in the tooltip) when its column is too narrow. */
function RankName({ s, size }: { s: Shown; size: number }) {
  const label = rankLabel(s.rank);
  return (
    <div className="berth-ellipsis" title={label} style={{ fontSize: size, lineHeight: `${size + 5}px`, fontWeight: 600, color: "var(--at-ink)" }}>
      {label}
    </div>
  );
}

/** The player's name while the client runs, else when the profile was read. */
function who(view: LolView, now: Date): string {
  if (!view.live && view.seenAt !== null) return seenLabel(view.seenAt, now);
  return view.player ?? "";
}

function Small({ s }: { s: Shown }) {
  return (
    <div className="berth-fill" style={column}>
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "flex-start" }}>
        <div className="berth-ellipsis" style={caption}>
          {s.caption}
        </div>
        <Emblem rank={s.rank} size={28} retry={s.retry} />
      </div>
      <div>
        <RankName s={s} size={15} />
        <Points s={s} big={40} />
      </div>
      <Dots results={s.data.recent.results.slice(0, 5)} gap={6} />
    </div>
  );
}

function Summary({ s }: { s: Shown }) {
  const n = games(s.data);
  const rate = winRate(s.data);
  const { kda, csPerMin } = s.data.recent;
  const stats = [kda !== null && `KDA ${decimal(kda)}`, csPerMin !== null && `${decimal(csPerMin)} CS/min`].filter(Boolean).join(" · ");
  return (
    <div style={{ ...column, flex: 1, minWidth: 0, borderLeft: "1px solid var(--at-line2)", paddingLeft: 16 }}>
      <div className="berth-ellipsis" style={caption}>
        {n === 0 ? "Aucune partie récente" : `${n > 1 ? `${n} dernières` : "1 dernière"} ${s.scope}`}
      </div>
      <div style={{ display: "flex", alignItems: "baseline", gap: 8 }}>
        {rate !== null && <span style={{ ...strong, fontSize: 28, lineHeight: "32px" }}>{`${rate} %`}</span>}
        {n > 0 && <span style={caption}>{`${s.data.recent.wins} V · ${s.data.recent.losses} D`}</span>}
      </div>
      <div style={caption}>{stats}</div>
      <Dots results={s.data.recent.results.slice(0, 10)} gap={5} />
    </div>
  );
}

function Wide({ view, s, now }: { view: LolView; s: Shown; now: Date }) {
  return (
    <div className="berth-fill" style={{ display: "flex", gap: 16 }}>
      <div style={{ ...column, flex: "none", width: 96 }}>
        <div className="berth-ellipsis" style={caption}>
          {s.caption}
        </div>
        <div>
          <RankName s={s} size={15} />
          <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between" }}>
            <Points s={s} big={32} small />
            <Emblem rank={s.rank} size={32} retry={s.retry} />
          </div>
        </div>
        <div className="berth-ellipsis" style={caption}>
          {who(view, now)}
        </div>
      </div>
      <Summary s={s} />
    </div>
  );
}

function Row({ game, retry }: { game: LolGame; retry: string }) {
  const minutes = `${Math.round(game.durationS / 60)} min`;
  return (
    <div data-game="" style={{ display: "grid", gridTemplateColumns: "28px minmax(0, 1fr) auto 8px", gap: 10, alignItems: "center" }}>
      <Champion id={game.championId} name={game.champion} size={28} retry={retry} />
      <div style={{ minWidth: 0 }}>
        <div className="berth-ellipsis" style={{ lineHeight: "18px", fontWeight: 500, color: "var(--at-ink)" }}>
          {game.champion}
        </div>
        <div className="berth-ellipsis" style={caption}>
          {`${queueLabel(game.queueId)} · ${minutes}`}
        </div>
      </div>
      <div style={{ textAlign: "right" }}>
        <div
          style={{ lineHeight: "18px", color: "var(--at-ink)", fontVariantNumeric: "tabular-nums" }}
        >{`${game.kills} / ${game.deaths} / ${game.assists}`}</div>
        <div style={caption}>{`${decimal(game.csPerMin)} CS/min`}</div>
      </div>
      <div role="img" aria-label={game.win ? "Victoire" : "Défaite"} style={{ display: "flex" }}>
        <Dot win={game.win} />
      </div>
    </div>
  );
}

function Large({ view, s, now }: { view: LolView; s: Shown; now: Date }) {
  const n = games(s.data);
  const rate = winRate(s.data);
  const name = who(view, now);
  return (
    <div className="berth-fill" style={{ display: "flex", flexDirection: "column", gap: 12 }}>
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "flex-end", gap: 8 }}>
        <div style={{ display: "flex", alignItems: "center", gap: 10, minWidth: 0 }}>
          <Emblem rank={s.rank} size={40} retry={s.retry} />
          <div style={{ minWidth: 0 }}>
            <div className="berth-ellipsis" style={caption}>
              {name === "" ? s.caption : `${s.caption} · ${name}`}
            </div>
            <div style={{ display: "flex", alignItems: "baseline", gap: 6 }}>
              <span
                className="berth-ellipsis"
                title={rankLabel(s.rank)}
                style={{ fontSize: 20, lineHeight: "24px", fontWeight: 600, color: "var(--at-ink)", minWidth: 0 }}
              >
                {rankLabel(s.rank)}
              </span>
              {s.rank !== null && (
                <span style={{ ...caption, flex: "none" }}>
                  <span>{s.rank.lp}</span> <span>LP</span>
                </span>
              )}
            </div>
          </div>
        </div>
        <div style={{ textAlign: "right", flex: "none" }}>
          {rate !== null && <div style={{ ...strong, fontSize: 20, lineHeight: "24px" }}>{`${rate} %`}</div>}
          <div style={caption}>{n === 0 ? "Aucune partie récente" : `sur ${partie(n)}`}</div>
        </div>
      </div>
      <div style={{ display: "flex", flexDirection: "column", gap: 6, paddingTop: 10, borderTop: "1px solid var(--at-line2)" }}>
        {s.data.games.map((game, i) => (
          <Row key={i} game={game} retry={s.retry} />
        ))}
      </div>
    </div>
  );
}

function Notice() {
  return (
    <div className="berth-fill" style={column}>
      <div style={caption}>League of Legends</div>
      <div style={{ fontSize: 13, lineHeight: "18px", color: "var(--at-ink)" }}>Ouvrir le client League of Legends une fois pour lier le profil.</div>
    </div>
  );
}

function Body({ size, data, now }: { size: WidgetSize; data: LolData; now: Date }): ReactNode {
  const { view, queue } = data;
  if (view === null || view.state === "unset") return <Notice />;
  if (view.state === "queue") return <QueueTile size={size} view={view} queue={queue} />;
  if (view.state === "inGame") return <InGameTile size={size} view={view} />;
  if (view.state === "ended") return <EndedTile size={size} view={view} />;
  const s = shown(view, queue);
  if (size === "small") return <Small s={s} />;
  return size === "wide" ? <Wide view={view} s={s} now={now} /> : <Large view={view} s={s} now={now} />;
}

/**
 * The League of Legends tile: the rank and league points of the chosen queue.
 * Small: rank, points and the last five results. Wide: adds the win rate, KDA,
 * CS per minute and the last ten results. Large: the rank, the win rate and
 * the five newest games. An unranked queue without games shows « Non classé »
 * with the games of every queue; the closed client shows when the profile was
 * read instead of the player's name.
 * @param props - Tile size, the view with the chosen queue, and the time.
 */
export function Lol(props: WidgetProps<LolData>) {
  const padding = props.size === "large" ? "16px" : props.size === "wide" ? "14px 16px" : "14px";
  return (
    <Tile size={props.size} padding={padding}>
      <Body size={props.size} data={props.data} now={props.now} />
    </Tile>
  );
}
