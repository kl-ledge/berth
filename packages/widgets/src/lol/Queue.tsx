import type { CSSProperties } from "react";
import type { WidgetSize } from "../snapshot";
import { clockLabel, hasTier, queueLongLabel, rankLabel, roleLabel } from "./format";
import type { LolQueueState, LolView } from "./parse";
import { caption } from "./parts";

const column: CSSProperties = { display: "flex", flexDirection: "column", justifyContent: "space-between" };
const strong: CSSProperties = { fontWeight: 600, color: "var(--at-ink)", fontVariantNumeric: "tabular-nums", letterSpacing: "-0.02em" };

function Status({ champSelect, wrap }: { champSelect: boolean; wrap?: boolean }) {
  return (
    <div style={{ display: "flex", alignItems: wrap ? "flex-start" : "center", gap: 6, minWidth: 0 }}>
      <span
        aria-hidden="true"
        style={{ flex: "none", width: 6, height: 6, borderRadius: "50%", background: "var(--info)", marginTop: wrap ? 5 : 0 }}
      />
      <span className={wrap ? undefined : "berth-ellipsis"} style={{ ...caption, color: "var(--info)", fontWeight: 500 }}>
        {champSelect ? "Sélection des champions" : "En file"}
      </span>
    </div>
  );
}

function rolesText(roles: string[]): string {
  return roles.map(roleLabel).join(" · ");
}

function QueueSmall({ q }: { q: LolQueueState }) {
  const queueName = queueLongLabel(q.queueId);
  const roles = rolesText(q.roles);
  const meta = !q.champSelect && q.estimatedS !== null ? `Est. ~${clockLabel(q.estimatedS)}` : roles;
  return (
    <div className="berth-fill" style={column}>
      <Status champSelect={q.champSelect} wrap={q.champSelect} />
      <div>
        <div className="berth-ellipsis" style={{ fontSize: 15, lineHeight: "20px", fontWeight: 600, color: "var(--at-ink)" }}>
          {queueName}
        </div>
        {!q.champSelect && q.elapsedS !== null && <div style={{ ...strong, fontSize: 32, lineHeight: "38px" }}>{clockLabel(q.elapsedS)}</div>}
      </div>
      <div className="berth-ellipsis" style={caption}>
        {meta !== "" ? meta : q.champSelect ? "Préparation" : ""}
      </div>
    </div>
  );
}

function QueueWide({ q, player }: { q: LolQueueState; player: string | null }) {
  const queueName = queueLongLabel(q.queueId);
  const roles = rolesText(q.roles);
  if (q.champSelect) {
    return (
      <div className="berth-fill" style={column}>
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8 }}>
          <Status champSelect />
          {player !== null && (
            <div className="berth-ellipsis" style={caption}>
              {player}
            </div>
          )}
        </div>
        <div>
          <div className="berth-ellipsis" style={{ fontSize: 18, lineHeight: "24px", fontWeight: 600, color: "var(--at-ink)" }}>
            {queueName}
          </div>
          {roles !== "" && (
            <div className="berth-ellipsis" style={{ fontSize: 13, lineHeight: "18px", color: "var(--at-ink2)" }}>
              {roles}
            </div>
          )}
        </div>
        <div className="berth-ellipsis" style={{ ...caption, paddingTop: 8, borderTop: "1px solid var(--at-line2)" }}>
          Choix des champions en cours
        </div>
      </div>
    );
  }
  return (
    <div className="berth-fill" style={{ display: "flex", gap: 16 }}>
      <div style={{ ...column, flex: "none", width: 120 }}>
        <Status champSelect={false} />
        <div>
          {q.elapsedS !== null ? (
            <div style={{ ...strong, fontSize: 32, lineHeight: "36px" }}>{clockLabel(q.elapsedS)}</div>
          ) : (
            <div className="berth-ellipsis" style={{ fontSize: 15, lineHeight: "20px", fontWeight: 600, color: "var(--at-ink)" }}>
              {queueName}
            </div>
          )}
        </div>
        <div className="berth-ellipsis" style={caption}>
          {player ?? ""}
        </div>
      </div>
      <div style={{ ...column, flex: 1, minWidth: 0, borderLeft: "1px solid var(--at-line2)", paddingLeft: 16 }}>
        <div className="berth-ellipsis" style={{ fontSize: 15, lineHeight: "20px", fontWeight: 600, color: "var(--at-ink)" }}>
          {queueName}
        </div>
        <div style={{ display: "flex", flexDirection: "column", gap: 4 }}>
          {q.estimatedS !== null && (
            <div className="berth-ellipsis" style={caption}>
              {`Attente est. ~${clockLabel(q.estimatedS)}`}
            </div>
          )}
          {roles !== "" && (
            <div className="berth-ellipsis" style={{ fontSize: 13, lineHeight: "18px", color: "var(--at-ink)" }}>
              {roles}
            </div>
          )}
        </div>
        <div className="berth-ellipsis" style={caption}>
          Recherche en cours
        </div>
      </div>
    </div>
  );
}

function QueueLarge({ q, view, preferredQueue }: { q: LolQueueState; view: LolView; preferredQueue: "solo" | "flex" }) {
  const queueName = queueLongLabel(q.queueId);
  const relevant = q.queueId === 420 ? view.solo : q.queueId === 440 ? view.flex : view[preferredQueue];
  const rank = hasTier(relevant.rank) ? relevant.rank : null;
  return (
    <div className="berth-fill" style={column}>
      <div style={{ display: "flex", flexDirection: "column", gap: 4 }}>
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8 }}>
          <Status champSelect={q.champSelect} />
          {view.player !== null && (
            <div className="berth-ellipsis" style={caption}>
              {view.player}
            </div>
          )}
        </div>
        <div className="berth-ellipsis" style={{ fontSize: 20, lineHeight: "24px", fontWeight: 600, color: "var(--at-ink)" }}>
          {queueName}
        </div>
      </div>

      <div style={{ display: "flex", flexDirection: "column", gap: 10 }}>
        {!q.champSelect && q.elapsedS !== null ? (
          <div>
            <div style={{ ...strong, fontSize: 40, lineHeight: "44px" }}>{clockLabel(q.elapsedS)}</div>
            {q.estimatedS !== null && <div style={caption}>{`Attente estimée ~${clockLabel(q.estimatedS)}`}</div>}
          </div>
        ) : (
          <div style={{ fontSize: 15, lineHeight: "20px", fontWeight: 500, color: "var(--at-ink)" }}>
            {q.champSelect ? "Choix des champions en cours" : "Recherche d'une partie"}
          </div>
        )}
        {q.roles.length > 0 && (
          <div style={{ display: "flex", flexWrap: "wrap", gap: 6 }}>
            {q.roles.map((r) => (
              <span
                key={r}
                className="berth-inset"
                style={{
                  fontSize: 12,
                  lineHeight: "16px",
                  fontWeight: 500,
                  color: "var(--at-ink)",
                  background: "var(--at-raise)",
                  padding: "3px 9px",
                  borderRadius: 999,
                }}
              >
                {roleLabel(r)}
              </span>
            ))}
          </div>
        )}
      </div>

      <div
        style={{ paddingTop: 10, borderTop: "1px solid var(--at-line2)", display: "flex", justifyContent: "space-between", alignItems: "baseline" }}
      >
        <span style={caption}>{rank !== null ? rankLabel(rank) : "Partie en préparation"}</span>
        {rank !== null && <span style={{ ...caption, fontVariantNumeric: "tabular-nums" }}>{`${rank.lp} LP`}</span>}
      </div>
    </div>
  );
}

/** Matchmaking and champion select view across small, wide, and large sizes. */
export function QueueTile({ size, view, queue }: { size: WidgetSize; view: LolView; queue: "solo" | "flex" }) {
  const q = view.queue;
  if (q === undefined) return null;
  if (size === "small") return <QueueSmall q={q} />;
  return size === "wide" ? <QueueWide q={q} player={view.player} /> : <QueueLarge q={q} view={view} preferredQueue={queue} />;
}
