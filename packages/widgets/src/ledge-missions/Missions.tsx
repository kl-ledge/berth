import { useContext, type CSSProperties, type ReactNode } from "react";
import { WidgetActionsContext } from "../actions";
import { ARROW } from "../ledge/LedgeBar";
import { sinceLabel } from "../ledge/parse";
import type { WidgetSize } from "../snapshot";
import { Tile } from "../Tile";
import type { WidgetProps } from "../types";
import {
  mine,
  minePhrase,
  openCount,
  plural,
  secondLine,
  STATE_TITLE,
  type MissionCard,
  type MissionColumn,
  type MissionCounts,
  type MissionsData,
  type MissionsState,
} from "./parse";

const caption: CSSProperties = { color: "var(--at-ink2)", fontSize: 12, lineHeight: "16px" };
const heading: CSSProperties = { fontSize: 15, lineHeight: "20px", fontWeight: 600 };
const column: CSSProperties = { display: "flex", flexDirection: "column" };
const ellipsis: CSSProperties = { whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", minWidth: 0 };
const title: CSSProperties = { ...ellipsis, fontWeight: 600, flex: 1 };
const tail: CSSProperties = { flex: "none", whiteSpace: "nowrap" };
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
  whiteSpace: "nowrap",
};

/** The dot of each column: coral full, grey ring, blue full. */
function Dot({ col }: { col: MissionColumn }) {
  const look: CSSProperties =
    col === "mine" ? { background: "var(--at-coral)" } : col === "running" ? { background: "var(--info)" } : { border: "1.5px solid var(--at-ink2)" };
  return <span aria-hidden data-dot={col} style={{ width: 8, height: 8, borderRadius: "50%", flex: "none", boxSizing: "border-box", ...look }} />;
}

/** The « nouveau » tag of a card with unread news. */
function New() {
  return (
    <span
      style={{
        flex: "none",
        fontSize: 10,
        lineHeight: "14px",
        padding: "0 5px",
        borderRadius: 999,
        border: "1px solid var(--at-coral)",
        color: "var(--at-coral)",
        fontWeight: 500,
      }}
    >
      nouveau
    </span>
  );
}

/** The dots of the small tile: mine, then waiting, then running, from the counts, at most 12. */
export function dots(counts: MissionCounts): MissionColumn[] {
  const all: MissionColumn[] = [];
  for (const col of ["mine", "waiting", "running"] as const) {
    for (let i = 0; i < counts[col] && all.length < 12; i++) all.push(col);
  }
  return all;
}

/** A button that opens one card in Ledge Desktop. */
function Open({ id, style, children, card }: { id: string; style: CSSProperties; children: ReactNode; card?: boolean }) {
  const { send } = useContext(WidgetActionsContext);
  return (
    <button
      type="button"
      className={card ? "berth-inset" : undefined}
      data-card={card ? "" : undefined}
      style={{ ...plain, ...style }}
      onClick={() => void send("open", { id })}
    >
      {children}
    </button>
  );
}

function Small({ data }: { data: MissionsData }) {
  const { counts } = data;
  const open = openCount(counts);
  let middle: ReactNode;
  if (open === 0) {
    middle = <div style={heading}>Aucune mission</div>;
  } else {
    const [count, words, mineLook] =
      counts.mine > 0
        ? [counts.mine, plural(counts.mine, "t’attend", "t’attendent"), true]
        : counts.running > 0
          ? [counts.running, counts.waiting > 0 ? `en cours · ${counts.waiting} en attente` : "en cours", false]
          : [counts.waiting, "en attente", false];
    middle = (
      <div>
        <div style={{ fontSize: 44, lineHeight: "46px", fontWeight: 600, color: mineLook ? "var(--at-coral)" : "var(--at-ink)" }}>
          {String(count)}
        </div>
        <div style={mineLook ? { fontSize: 12, lineHeight: "16px" } : caption}>{words}</div>
      </div>
    );
  }
  return (
    <div className="berth-fill" style={{ ...column, justifyContent: "space-between" }}>
      <div style={{ ...caption, display: "flex", justifyContent: "space-between" }}>
        <span>Missions</span>
        {counts.mine > 0 && <span>{String(open)}</span>}
      </div>
      {middle}
      <div aria-hidden style={{ display: "flex", gap: 5, flexWrap: "wrap" }}>
        {dots(counts).map((col, i) => (
          <Dot key={i} col={col} />
        ))}
      </div>
    </div>
  );
}

/** « Aucune mission » with its line, for the wide tile and the middle of the large one. */
function Nothing() {
  return (
    <>
      <div style={heading}>Aucune mission</div>
      <div style={caption}>Rien d’ouvert dans OpenRig.</div>
    </>
  );
}

function Wide({ data, now }: { data: MissionsData; now: Date }) {
  const { counts } = data;
  const open = openCount(counts);
  if (open === 0 || data.cards.length === 0) {
    return (
      <div className="berth-fill" style={{ ...column, gap: 6, justifyContent: "center" }}>
        <div style={caption}>Missions</div>
        <Nothing />
      </div>
    );
  }
  const rows = data.cards.slice(0, 3);
  const more = open - rows.length;
  return (
    <div className="berth-fill" style={{ ...column, gap: 8 }}>
      <div style={{ ...caption, display: "flex", justifyContent: "space-between", gap: 8 }}>
        <span style={ellipsis}>{data.partial ? "Missions · lu en partie" : `Missions · ${open} ${plural(open, "ouverte", "ouvertes")}`}</span>
        {counts.mine > 0 ? (
          <span style={{ ...tail, color: "var(--at-coral)" }}>{`${counts.mine} ${plural(counts.mine, "t’attend", "t’attendent")}`}</span>
        ) : (
          <span style={tail}>rien ne t’attend</span>
        )}
      </div>
      {rows.map((c, i) => {
        const end = i === rows.length - 1 && more > 0 ? `+${more}` : sinceLabel(c.since, now);
        return (
          <Open key={c.id} id={c.id} style={{ display: "flex", alignItems: "center", gap: 8, minWidth: 0 }}>
            <Dot col={c.column} />
            <span style={title}>{c.title}</span>
            <span style={{ ...caption, ...tail }}>{c.seat === null ? end : `${c.seat} · ${end}`}</span>
          </Open>
        );
      })}
    </div>
  );
}

/*
 * The large tile's vertical budget, in px: the content box is 314 − 2 × 14 padding − 2 × 1
 * border. A card is 70 (its padding, an 18 px head, a 4 px gap, two 16 px lines); a row is 34
 * (an 18 px line and a 16 px line) with 4 between rows; the « Livré » foot (16) is always kept.
 */
const LARGE_H = 284;
const GAP = 6;
const HEAD_H = 20;
const LABEL_H = 16;
const CARD_H = 70;
const ROW_H = 34;
const ROW_GAP = 4;
const FOOT_H = 16;

/**
 * How many rows fit under `cards` « À toi » cards in the large tile.
 * @param cards - The number of cards (0 to 2).
 * @returns The rows that fit: 6 with no card, 3 with one, 1 with two.
 */
export function largeRows(cards: number): number {
  const top = HEAD_H + (cards > 0 ? GAP + LABEL_H + cards * (GAP + CARD_H) + GAP + 1 + GAP : GAP + 2);
  const free = LARGE_H - top - (GAP + FOOT_H);
  return Math.max(0, Math.floor((free + ROW_GAP) / (ROW_H + ROW_GAP)));
}

/** A « À toi » card: title, « nouveau », age and arrow, then its phrase on two lines at most. */
function Card({ card, now }: { card: MissionCard; now: Date }) {
  const p = minePhrase(card);
  return (
    <Open
      id={card.id}
      card
      style={{
        ...column,
        flex: "none",
        boxSizing: "border-box",
        gap: 4,
        padding: "8px 10px",
        borderRadius: 12,
        background: "var(--at-raise)",
        width: "100%",
      }}
    >
      <div style={{ display: "flex", alignItems: "center", gap: 6, lineHeight: "18px", minWidth: 0 }}>
        <span style={title}>{card.title}</span>
        {card.news && <New />}
        <span style={{ ...caption, ...tail }}>{sinceLabel(card.since, now)}</span>
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="var(--at-ink2)" strokeWidth="2" aria-hidden style={{ flex: "none" }}>
          <path d={ARROW} />
        </svg>
      </div>
      <div
        style={{
          fontSize: 12,
          lineHeight: "16px",
          height: 32,
          display: "-webkit-box",
          WebkitBoxOrient: "vertical",
          WebkitLineClamp: 2,
          overflow: "hidden",
          overflowWrap: "anywhere",
        }}
      >
        <span style={{ color: "var(--at-ink)", fontWeight: 600 }}>{p.kind}</span>
        {p.seat !== null && (
          <>
            {" "}
            <span style={{ color: "var(--at-ink2)" }}>{p.seat}</span>
          </>
        )}
        {p.text !== null && ` : ${p.text}`}
      </div>
    </Open>
  );
}

/** A row of the large tile: dot, title, « nouveau », age (or « +N »), then its second line. */
function Row({ card, end }: { card: MissionCard; end: string }) {
  return (
    <Open id={card.id} style={{ ...column, minWidth: 0 }}>
      <span style={{ display: "flex", alignItems: "center", gap: 8, minWidth: 0, lineHeight: "18px" }}>
        <Dot col={card.column} />
        <span style={title}>{card.title}</span>
        {card.news && <New />}
        <span style={{ ...tail, color: "var(--at-ink2)" }}>{end}</span>
      </span>
      <span style={{ ...ellipsis, ...caption, display: "block", height: 16, paddingLeft: 16 }}>{secondLine(card) ?? ""}</span>
    </Open>
  );
}

function Foot({ delivered, auto }: { delivered: number; auto: boolean }) {
  if (delivered === 0) return null;
  return (
    <div style={{ ...caption, marginTop: auto ? "auto" : 0, display: "flex", alignItems: "center", gap: 6 }}>
      <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="var(--success)" strokeWidth="2.5" aria-hidden>
        <path d="M5 12l5 5 9-10" />
      </svg>
      {`Livré · ${delivered}`}
    </div>
  );
}

/**
 * The large tile's header summary: « 4 en cours · 2 en attente », a zero part left out with its
 * « · », after « lu en partie » when the board was read in part.
 * @param data - The parsed data.
 * @returns The line, possibly empty.
 */
export function largeSummary(data: MissionsData): string {
  const { running, waiting } = data.counts;
  return [data.partial ? "lu en partie" : "", running > 0 ? `${running} en cours` : "", waiting > 0 ? `${waiting} en attente` : ""]
    .filter(Boolean)
    .join(" · ");
}

function Large({ data, now }: { data: MissionsData; now: Date }) {
  const { send } = useContext(WidgetActionsContext);
  const { counts } = data;
  const open = openCount(counts);
  const head = (
    <div style={{ display: "flex", justifyContent: "space-between", alignItems: "baseline", gap: 8, lineHeight: `${HEAD_H}px`, flex: "none" }}>
      <span style={heading}>Missions</span>
      <span style={{ ...caption, ...ellipsis }}>{largeSummary(data)}</span>
    </div>
  );
  if (open === 0 || data.cards.length === 0) {
    return (
      <div className="berth-fill" style={{ ...column, gap: GAP }}>
        {head}
        <div style={{ margin: "auto 0" }}>
          <Nothing />
          <div style={{ marginTop: 10 }}>
            <button type="button" style={pill} onClick={() => void send("open-board")}>
              Ouvrir les missions
            </button>
          </div>
        </div>
        <Foot delivered={counts.delivered} auto={false} />
      </div>
    );
  }
  const cards = mine(data).slice(0, 2);
  const others = data.cards.filter((c) => !cards.includes(c));
  const rows = others.slice(0, largeRows(cards.length));
  const more = open - cards.length - rows.length;
  return (
    <div className="berth-fill" style={{ ...column, gap: GAP }}>
      {head}
      {counts.mine > 0 && (
        <div style={{ fontSize: 12, lineHeight: `${LABEL_H}px`, color: "var(--at-coral)", fontWeight: 500 }}>{`À toi · ${counts.mine}`}</div>
      )}
      {cards.map((c) => (
        <Card key={c.id} card={c} now={now} />
      ))}
      {rows.length > 0 && cards.length > 0 && <div style={{ height: 1, flex: "none", background: "var(--at-line)" }} />}
      {rows.length > 0 && (
        <div style={{ ...column, gap: ROW_GAP, fontSize: 12, marginTop: cards.length > 0 ? 0 : 2 }}>
          {rows.map((c, i) => (
            <Row key={c.id} card={c} end={i === rows.length - 1 && more > 0 ? `+${more}` : sinceLabel(c.since, now)} />
          ))}
        </div>
      )}
      <Foot delivered={counts.delivered} auto />
    </div>
  );
}

/** The phrase and button of each state but `ok`. */
const NOTICE: Record<Exclude<MissionsState, "ok">, { line: string; button?: { label: string; action: string } }> = {
  offline: {
    line: "Le daemon ne tourne pas dans WSL. La tuile réessaie toutes les 30 s.",
    button: { label: "Démarrer Ledge", action: "open-app" },
  },
  stopped: { line: "Le tableau revient dès qu’OpenRig redémarre.", button: { label: "Ouvrir les missions", action: "open-board" } },
  unreachable: {
    line: "Ledge n’arrive pas à lire OpenRig. Il réessaie de lui-même.",
    button: { label: "Ouvrir les missions", action: "open-board" },
  },
  outdated: { line: "Ce Ledge ne connaît pas encore le tableau des missions.", button: { label: "Ouvrir Ledge", action: "open-app" } },
  absent: { line: "Les missions OpenRig se lisent par Ledge Desktop." },
};

function Notice({ size, state }: { size: WidgetSize; state: Exclude<MissionsState, "ok"> }) {
  const { send } = useContext(WidgetActionsContext);
  const small = size === "small";
  const { line, button } = NOTICE[state];
  const showButton = button && (!small || state === "offline" || state === "outdated");
  return (
    <div className="berth-fill" style={{ ...column, gap: 6, justifyContent: "center" }}>
      <div style={caption}>Missions</div>
      <div style={small ? { fontWeight: 600 } : heading}>{STATE_TITLE[state]}</div>
      {!small && <div style={caption}>{line}</div>}
      {showButton && (
        <div>
          <button type="button" style={pill} onClick={() => void send(button.action)}>
            {button.label}
          </button>
        </div>
      )}
    </div>
  );
}

/**
 * The OpenRig missions widget: how many missions wait for you (small), the first open missions
 * with yours first (wide), and a card per mission waiting for you, then the others (large).
 * Nothing is answered from here: a card or a row opens it in Ledge Desktop. A state other than
 * `ok` gets a notice.
 * @param props - Tile size, the source's data (`null` until it publishes) and the time.
 */
export function Missions({ size, data, now }: WidgetProps<MissionsData | null>) {
  if (data === null) {
    return (
      <Tile size={size}>
        <div className="berth-fill" style={{ ...column, justifyContent: "space-between" }}>
          <div style={caption}>Missions</div>
          <div style={{ color: "var(--at-ink2)", fontSize: 28, lineHeight: "32px", margin: size === "small" ? undefined : "auto 0" }}>…</div>
          {size === "small" && <div />}
        </div>
      </Tile>
    );
  }
  let body: ReactNode;
  if (data.state !== "ok") body = <Notice size={size} state={data.state} />;
  else if (size === "small") body = <Small data={data} />;
  else if (size === "wide") body = <Wide data={data} now={now} />;
  else body = <Large data={data} now={now} />;
  return <Tile size={size}>{body}</Tile>;
}
