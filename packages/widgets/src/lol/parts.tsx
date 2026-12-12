import type { CSSProperties } from "react";
import { useSourceImage } from "../useSourceImage";
import { tierLabel } from "./format";
import type { LolRank } from "./parse";

/** Muted small text. */
export const caption: CSSProperties = { color: "var(--at-ink2)", fontSize: 12, lineHeight: "16px" };

const dot: CSSProperties = { flex: "none", width: 8, height: 8, boxSizing: "border-box", borderRadius: "50%" };

/** One result: a filled dot for a win, a ring for a loss. */
export function Dot({ win }: { win: boolean }) {
  return <span aria-hidden="true" style={win ? { ...dot, background: "var(--info)" } : { ...dot, border: "2px solid var(--at-coral)" }} />;
}

function plural(n: number, one: string, many: string): string {
  return `${n} ${n > 1 ? many : one}`;
}

const COUNT_WORDS: Record<number, string> = { 5: "cinq", 10: "dix" };

/**
 * The results as dots, newest first, in one labelled image.
 * @param props - The results to show (already cut to the wanted length) and the gap between dots.
 */
export function Dots({ results, gap }: { results: boolean[]; gap: number }) {
  const n = results.length;
  if (n === 0) return null;
  const wins = results.filter(Boolean).length;
  const head = n === 1 ? "La dernière" : `Les ${COUNT_WORDS[n] ?? n} dernières`;
  const label = `${head} : ${plural(wins, "victoire", "victoires")}, ${plural(n - wins, "défaite", "défaites")}`;
  return (
    <div role="img" aria-label={label} style={{ display: "flex", alignItems: "center", gap }}>
      {results.map((win, i) => (
        <Dot key={i} win={win} />
      ))}
    </div>
  );
}

/** The tier's emblem, or nothing while the source has none to give; asked again when `retry` changes. */
export function Emblem({ rank, size, retry }: { rank: LolRank | null; size: number; retry?: string | undefined }) {
  const url = useSourceImage(rank === null ? null : `emblem:${rank.tier}`, retry);
  if (rank === null || url === null) return null;
  return <img src={url} alt={tierLabel(rank.tier)} width={size} height={size} style={{ flex: "none", objectFit: "contain" }} />;
}

/** A champion's portrait, or a disc with its first two letters while there is none; asked again when `retry` changes. */
export function Champion({ id, name, size, retry }: { id: number; name: string; size: number; retry?: string | undefined }) {
  const url = useSourceImage(`champion:${id}`, retry);
  const box: CSSProperties = { flex: "none", width: size, height: size, borderRadius: 8 };
  if (url !== null) return <img src={url} alt={name} width={size} height={size} style={{ ...box, objectFit: "cover" }} />;
  return (
    <div
      data-testid="champion-initials"
      aria-hidden="true"
      style={{
        ...box,
        background: "var(--at-raise)",
        color: "var(--at-ink2)",
        fontSize: 12,
        fontWeight: 600,
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
      }}
    >
      {Array.from(name).slice(0, 2).join("")}
    </div>
  );
}
