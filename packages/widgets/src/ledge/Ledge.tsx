import { useContext, type CSSProperties, type ReactNode } from "react";
import type { WidgetSize } from "../snapshot";
import { Tile } from "../Tile";
import { WidgetActionsContext } from "../actions";
import type { WidgetProps } from "../types";
import { calmCount, sinceLabel, waiting, type LedgeData, type LedgeSession, type LedgeStatus } from "./parse";

const caption: CSSProperties = { color: "var(--at-ink2)", fontSize: 12, lineHeight: "16px" };
const column: CSSProperties = { display: "flex", flexDirection: "column" };
const plain: CSSProperties = {
  background: "none",
  border: 0,
  padding: 0,
  margin: 0,
  font: "inherit",
  color: "inherit",
  textAlign: "left",
  cursor: "pointer",
};
const pill: CSSProperties = {
  font: "inherit",
  fontSize: 12,
  lineHeight: "16px",
  padding: "4px 10px",
  borderRadius: 8,
  border: "1px solid var(--at-line2)",
  background: "var(--at-raise)",
  color: "var(--at-ink)",
  cursor: "pointer",
};

/** The colour of a status: coral waits, blue works, green rests. */
const COLOR: Record<LedgeStatus, string> = { waiting: "var(--at-coral)", working: "var(--info)", idle: "var(--success)" };

/** The tool's name as the tile writes it (`claude` → « Claude »). */
function toolName(tool: string): string {
  return tool.charAt(0).toUpperCase() + tool.slice(1);
}

function Dot({ status, size = 8 }: { status: LedgeStatus; size?: number }) {
  return <span aria-hidden style={{ width: size, height: size, borderRadius: "50%", flex: "none", background: COLOR[status] }} />;
}

function Ellipsis({ children, style }: { children: ReactNode; style?: CSSProperties }) {
  return (
    <span className="berth-ellipsis" style={{ minWidth: 0, ...style }}>
      {children}
    </span>
  );
}

/** One session on one line: dot, name, project (or question), then `tail`. */
function Row({ s, tail }: { s: LedgeSession; tail: string }) {
  const { send } = useContext(WidgetActionsContext);
  return (
    <button
      type="button"
      style={{ ...plain, display: "flex", alignItems: "center", gap: 8, minWidth: 0 }}
      onClick={() => void send("open", { id: s.id })}
    >
      <Dot status={s.status} />
      <span style={{ fontWeight: 600 }}>{s.name}</span>
      <Ellipsis style={{ ...caption, fontSize: 13, flex: 1 }}>{s.status === "waiting" && s.question ? s.question : s.project}</Ellipsis>
      <span style={caption}>{tail}</span>
    </button>
  );
}

function plural(n: number, one: string, many: string): string {
  return n === 1 ? one : many;
}

function Small({ data }: { data: LedgeData }) {
  const waits = waiting(data);
  const calm = waits.length === 0;
  const rest = calmCount(data);
  const count = calm ? rest.count : waits.length;
  const text = calm ? `${rest.words}, personne n'attend` : plural(count, "t'attend", "t'attendent");
  return (
    <div className="berth-fill" style={{ ...column, justifyContent: "space-between" }}>
      <div style={{ ...caption, display: "flex", justifyContent: "space-between" }}>
        <span>Ledge</span>
        {!calm && <span>{data.sessions.length}</span>}
      </div>
      {data.sessions.length === 0 ? (
        <div style={{ fontSize: 15, fontWeight: 600 }}>Aucune session</div>
      ) : (
        <div>
          <div style={{ fontSize: 44, lineHeight: "46px", fontWeight: 600, color: calm ? "var(--at-ink)" : "var(--at-coral)" }}>{String(count)}</div>
          <div style={calm ? caption : { fontSize: 12, lineHeight: "16px" }}>{text}</div>
        </div>
      )}
      <div aria-hidden style={{ display: "flex", gap: 5, flexWrap: "wrap" }}>
        {data.sessions.slice(0, 12).map((s) => (
          <Dot key={s.id} status={s.status} />
        ))}
      </div>
    </div>
  );
}

function Wide({ data, now }: { data: LedgeData; now: Date }) {
  const waits = waiting(data);
  const ordered = [...waits, ...data.sessions.filter((s) => s.status !== "waiting")];
  const rows = ordered.slice(0, 3);
  const more = ordered.length - rows.length;
  return (
    <div className="berth-fill" style={{ ...column, gap: 8 }}>
      <div style={{ ...caption, display: "flex", justifyContent: "space-between" }}>
        <span>{`Ledge · ${data.sessions.length} ${plural(data.sessions.length, "session", "sessions")}`}</span>
        {waits.length > 0 ? (
          <span style={{ color: "var(--at-coral)" }}>{`${waits.length} ${plural(waits.length, "t'attend", "t'attendent")}`}</span>
        ) : (
          <span>personne ne t'attend</span>
        )}
      </div>
      {rows.map((s, i) => (
        <Row
          key={s.id}
          s={s}
          tail={i === rows.length - 1 && more > 0 ? `+${more}` : s.status === "waiting" ? sinceLabel(s.since, now) : toolName(s.tool)}
        />
      ))}
    </div>
  );
}

/*
 * The large tile's vertical budget, in px, from the fixed line heights below: the content box is
 * 314 − 2 × 14 padding − 2 × 1 border; a card is its padding, its head and a question of at most
 * two lines, with its gaps. Only the oldest wait's card carries « Ouvrir », as in the mockup; the
 * other card opens its session when clicked anywhere.
 */
const LARGE_H = 284;
const GAP = 6;
const HEAD_H = 20;
const LABEL_H = 16;
const CARD_H = 8 + 18 + 4 + 2 * 16 + 8;
const OPEN_H = 4 + 24;
const ROW_H = 18;
const ROW_GAP = 2;

/**
 * How many session lines fit under `cards` wait cards in the large tile, cards at their tallest.
 * @param cards - The number of cards (0 to 2).
 * @returns The lines that fit: 12 with no card, 6 with one, 2 with two.
 */
export function largeRows(cards: number): number {
  const top = HEAD_H + (cards > 0 ? GAP + LABEL_H + OPEN_H + cards * (GAP + CARD_H) : 0);
  const free = LARGE_H - top - (GAP + 1 + GAP);
  return Math.max(0, Math.floor((free + ROW_GAP) / (ROW_H + ROW_GAP)));
}

/** A wait card of the large tile: a plain box with « Ouvrir », or else a button that opens it. */
function Card({ id, withOpen, children }: { id: string; withOpen: boolean; children: ReactNode }) {
  const { send } = useContext(WidgetActionsContext);
  const style: CSSProperties = { ...column, flex: "none", gap: 4, padding: "8px 10px", borderRadius: 12, background: "var(--at-raise)" };
  if (withOpen) {
    return (
      <div className="berth-inset" style={style}>
        {children}
      </div>
    );
  }
  return (
    <button
      type="button"
      className="berth-inset"
      data-card=""
      style={{ ...plain, ...style, textAlign: "left", width: "100%" }}
      onClick={() => void send("open", { id })}
    >
      {children}
    </button>
  );
}

function Large({ data, now }: { data: LedgeData; now: Date }) {
  const { send } = useContext(WidgetActionsContext);
  const waits = waiting(data);
  const cards = waits.slice(0, 2);
  const others = data.sessions.filter((s) => !cards.includes(s));
  const rest = others.slice(0, largeRows(cards.length));
  const more = others.length - rest.length;
  const working = data.sessions.filter((s) => s.status === "working").length;
  const idle = data.sessions.filter((s) => s.status === "idle").length;
  const summary = [working > 0 ? `${working} ${plural(working, "travaille", "travaillent")}` : "", idle > 0 ? `${idle} au repos` : ""]
    .filter(Boolean)
    .join(" · ");
  return (
    <div className="berth-fill" style={{ ...column, gap: GAP }}>
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "baseline", lineHeight: `${HEAD_H}px` }}>
        <span style={{ fontSize: 15, fontWeight: 600 }}>Ledge</span>
        <span style={caption}>{summary}</span>
      </div>
      {waits.length > 0 && (
        <div style={{ fontSize: 12, lineHeight: `${LABEL_H}px`, color: "var(--at-coral)", fontWeight: 500 }}>{`À toi · ${waits.length}`}</div>
      )}
      {cards.map((s, i) => (
        <Card key={s.id} id={s.id} withOpen={i === 0}>
          <div style={{ display: "flex", gap: 6, alignItems: "baseline", lineHeight: "18px" }}>
            <span style={{ fontWeight: 600 }}>{s.name}</span>
            <Ellipsis style={{ ...caption, fontSize: 13, flex: 1 }}>{`${s.project} · ${toolName(s.tool)}`}</Ellipsis>
            <span style={caption}>{sinceLabel(s.since, now)}</span>
          </div>
          <div
            style={{
              fontSize: 12,
              lineHeight: "16px",
              display: "-webkit-box",
              WebkitBoxOrient: "vertical",
              WebkitLineClamp: 2,
              overflow: "hidden",
              overflowWrap: "anywhere",
            }}
          >
            {s.question ?? s.project}
          </div>
          {i === 0 && (
            <div style={{ display: "flex" }}>
              <button
                type="button"
                className="berth-filled"
                style={{
                  ...pill,
                  padding: "3px 10px",
                  background: "var(--at-coral)",
                  borderColor: "var(--at-coral)",
                  color: "var(--at-coral-ink)",
                  fontWeight: 600,
                }}
                onClick={() => void send("open", { id: s.id })}
              >
                Ouvrir
              </button>
            </div>
          )}
        </Card>
      ))}
      {rest.length > 0 && (
        <>
          <div style={{ height: 1, flex: "none", background: "var(--at-line)" }} />
          <div style={{ ...column, gap: ROW_GAP, fontSize: 12, lineHeight: `${ROW_H}px` }}>
            {rest.map((s, i) => (
              <Row key={s.id} s={s} tail={i === rest.length - 1 && more > 0 ? `+${more}` : toolName(s.tool)} />
            ))}
          </div>
        </>
      )}
    </div>
  );
}

function Notice({ size, offline }: { size: WidgetSize; offline: boolean }) {
  const { send } = useContext(WidgetActionsContext);
  return (
    <div className="berth-fill" style={{ ...column, gap: 6, justifyContent: "center" }}>
      <div style={caption}>Ledge</div>
      <div style={{ fontSize: size === "small" ? 13 : 15, fontWeight: 600 }}>{offline ? "Ledge ne répond pas" : "Ledge n'est pas installé"}</div>
      {offline && size !== "small" && (
        <div style={{ ...caption, color: "var(--at-ink2)" }}>Le daemon ne tourne pas dans WSL. La tuile réessaie toutes les 30 s.</div>
      )}
      {offline && (
        <div>
          <button type="button" style={pill} onClick={() => void send("open-app")}>
            Démarrer Ledge
          </button>
        </div>
      )}
    </div>
  );
}

/**
 * The Ledge widget: how many agent sessions wait for you (small), the first sessions with the
 * waiting ones first (wide), and a card per wait with its question (large). Nothing is answered
 * from here: a row or « Ouvrir » opens the session in Ledge. Offline and absent get a notice.
 * @param props - Tile size, the Ledge source's data (`null` until it publishes) and the time.
 */
export function Ledge({ size, data, now }: WidgetProps<LedgeData | null>) {
  if (data === null) {
    return (
      <Tile size={size}>
        <div className="berth-fill" style={{ ...column, justifyContent: "space-between" }}>
          <div style={caption}>Ledge</div>
          <div style={{ ...caption, fontSize: 28 }}>…</div>
        </div>
      </Tile>
    );
  }
  let body: ReactNode;
  if (data.state !== "ok") body = <Notice size={size} offline={data.state === "offline"} />;
  else if (size === "small") body = <Small data={data} />;
  else if (size === "wide") body = <Wide data={data} now={now} />;
  else body = <Large data={data} now={now} />;
  return <Tile size={size}>{body}</Tile>;
}
