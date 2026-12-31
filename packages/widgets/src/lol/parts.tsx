import type { CSSProperties, ReactNode } from "react";
import { useSourceImage } from "../useSourceImage";
import { tierLabel } from "./format";
import type { LolRank } from "./parse";

/** Muted small text. */
export const caption: CSSProperties = { color: "var(--at-ink2)", fontSize: 12, lineHeight: "16px" };

/** Palette adjusted when text sits over a darkened champion splash backdrop. */
export interface SurfacePalette {
  /** Primary text color (guaranteed at least 4.5:1 contrast over splash in both themes). */
  ink: string;
  /** Secondary text color. */
  ink2: string;
  /** Subtle divider line. */
  line: string;
  /** Subtle pill / badge fill. */
  raise: string;
  /** Whether a splash image is currently behind the content. */
  overSplash: boolean;
}

const DEFAULT_PALETTE: SurfacePalette = {
  ink: "var(--at-ink)",
  ink2: "var(--at-ink2)",
  line: "var(--at-line2)",
  raise: "var(--at-raise)",
  overSplash: false,
};

/** The variables are set only on a tile whose splash is more than half faded, or left out: it gives its own inks back. */
const SPLASH_PALETTE: SurfacePalette = {
  ink: "var(--splash-ink, #f3eee6)",
  ink2: "var(--splash-ink2, rgba(243, 238, 230, 0.78))",
  line: "var(--splash-line, rgba(243, 238, 230, 0.22))",
  raise: "var(--splash-raise, rgba(243, 238, 230, 0.14))",
  overSplash: true,
};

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
export function Champion({ id, name, size, retry }: { id: number | null; name: string; size: number; retry?: string | undefined }) {
  const url = useSourceImage(id === null ? null : `champion:${id}`, retry);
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

/**
 * Full-bleed champion splash art behind a dark scrim so foreground text keeps
 * at least 4.5:1 contrast in both dark and light themes. Without an image,
 * renders children on the standard tile surface.
 */
export function SplashBackdrop({
  championId,
  retry,
  children,
}: {
  championId: number | null;
  retry?: string | undefined;
  children: (palette: SurfacePalette) => ReactNode;
}) {
  const url = useSourceImage(championId === null ? null : `splash:${championId}`, retry);
  const palette = url !== null ? SPLASH_PALETTE : DEFAULT_PALETTE;
  return (
    <>
      {url !== null && (
        <div
          aria-hidden="true"
          className="berth-backdrop"
          data-testid="lol-splash"
          style={{ position: "absolute", inset: 0, pointerEvents: "none", overflow: "hidden" }}
        >
          <img src={url} alt="" style={{ width: "100%", height: "100%", objectFit: "cover", objectPosition: "center 20%", display: "block" }} />
          <div
            style={{
              position: "absolute",
              inset: 0,
              background: "linear-gradient(180deg, rgba(18, 16, 12, 0.72) 0%, rgba(18, 16, 12, 0.9) 100%)",
            }}
          />
        </div>
      )}
      <div className="berth-fill" style={{ position: "relative", zIndex: 1 }}>
        {children(palette)}
      </div>
    </>
  );
}

function ItemIcon({ id, size, retry }: { id: number; size: number; retry?: string | undefined }) {
  const url = useSourceImage(`item:${id}`, retry);
  if (url === null) return null;
  return (
    <img
      src={url}
      alt=""
      data-testid="lol-item"
      width={size}
      height={size}
      style={{ flex: "none", width: size, height: size, borderRadius: 6, objectFit: "cover", display: "block" }}
    />
  );
}

/** Row of up to six item icons; items without an available image render nothing. */
export function ItemsRow({ items, size, retry }: { items: number[]; size: number; retry?: string | undefined }) {
  if (items.length === 0) return null;
  return (
    <div style={{ display: "flex", alignItems: "center", gap: 6, minHeight: size }}>
      {items.slice(0, 6).map((id, i) => (
        <ItemIcon key={`${id}-${i}`} id={id} size={size} retry={retry} />
      ))}
    </div>
  );
}
