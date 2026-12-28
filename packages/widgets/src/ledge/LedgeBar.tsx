import { useEffect, useRef, useState } from "react";
import { BarItem, BarText, barCaption } from "../BarItem";
import type { BarMenuEntry, BarWidgetProps } from "../types";
import { calmCount, waiting, type LedgeData } from "./parse";

/** The bar menu's glyph: an arrow leaving the box, « open elsewhere ». */
export const ARROW = "M7 17 17 7M9 7h8v8";

/** How long the bar item flashes for a new wait, in ms. */
export const FLASH_MS = 300;

function Bot({ color }: { color: string }) {
  return (
    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke={color} strokeWidth="2" aria-hidden style={{ flex: "none" }}>
      <path d="M8 6h8a4 4 0 0 1 4 4v4a4 4 0 0 1-4 4H8a4 4 0 0 1-4-4v-4a4 4 0 0 1 4-4zM9 12h.01M15 12h.01" />
    </svg>
  );
}

/**
 * Whether a session newly waits: tracks the waiting ids and answers `true` for 300 ms when one
 * appears that was not there before (never on first render, never under reduced motion). The
 * timer lives in a ref, cleared only by a newer flash or on unmount: a change of the ids within
 * the 300 ms (a wait answered, Ledge going offline) cannot leave the flash on.
 */
export function useFlash(ids: readonly string[]): boolean {
  const [flashing, setFlashing] = useState(false);
  const seen = useRef<ReadonlySet<string> | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const key = ids.join("\n");
  useEffect(() => () => clearTimeout(timer.current), []);
  useEffect(() => {
    const before = seen.current;
    seen.current = new Set(ids);
    if (before === null || !ids.some((id) => !before.has(id))) return;
    if (typeof window.matchMedia === "function" && window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    setFlashing(true);
    clearTimeout(timer.current);
    timer.current = setTimeout(() => setFlashing(false), FLASH_MS);
    // `key` stands for `ids`: a new array with the same ids must not re-run.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key]);
  return flashing;
}

/**
 * The Ledge widget in the top bar: the oldest wait (« Nova  Fusionner feat/lot-4 ?  +1 »),
 * « 2 au travail » (or « 3 au repos » when nobody works) when nobody waits, « Ledge ne répond pas » offline. The item flashes
 * for 300 ms when a new session starts waiting.
 * @param props - The Ledge source's data, `null` until it publishes.
 * @returns The bar item.
 */
export function LedgeBar({ data }: BarWidgetProps<LedgeData | null>) {
  const waits = data ? waiting(data) : [];
  const flashing = useFlash(waits.map((s) => s.id));
  const frame = flashing
    ? { className: "ledge-flash", style: { background: "var(--at-wash)", borderRadius: 8, transition: `background ${FLASH_MS}ms` } }
    : { className: undefined, style: undefined };
  if (!data) {
    return (
      <BarItem label="Ledge">
        <Bot color="var(--at-ink2)" />
        <span style={barCaption}>…</span>
      </BarItem>
    );
  }
  if (data.state !== "ok") {
    return (
      <BarItem label="Ledge">
        <Bot color="var(--at-ink2)" />
        <span style={barCaption}>{data.state === "offline" ? "Ledge ne répond pas" : "Ledge n'est pas installé"}</span>
      </BarItem>
    );
  }
  const first = waits[0];
  if (!first) {
    const calm = calmCount(data);
    return (
      <BarItem label="Ledge" {...frame}>
        <Bot color="var(--at-ink2)" />
        {data.sessions.length === 0 ? (
          <span style={barCaption}>Aucune session</span>
        ) : (
          <>
            <span>{String(calm.count)}</span>
            <span style={barCaption}>{calm.words}</span>
          </>
        )}
      </BarItem>
    );
  }
  return (
    <BarItem label="Ledge" {...frame}>
      <Bot color="var(--at-coral)" />
      <span style={{ fontWeight: 600 }}>{first.name}</span>
      <BarText text={first.question ?? first.project} maxWidth={220} style={barCaption} />
      {waits.length > 1 && (
        <span
          className="berth-filled"
          style={{
            fontSize: 11,
            lineHeight: "16px",
            padding: "0 6px",
            borderRadius: 999,
            background: "var(--at-coral)",
            color: "var(--at-coral-ink)",
            fontWeight: 600,
          }}
        >{`+${waits.length - 1}`}</span>
      )}
    </BarItem>
  );
}

/**
 * The bar menu of the Ledge widget: one entry per waiting session (opens it in Ledge), then
 * « Ouvrir Ledge ». Nothing until Ledge is known, nothing when it is not installed.
 * @param data - The Ledge source's data, `null` until it publishes.
 * @returns The entries.
 */
export function ledgeBarMenu(data: LedgeData | null): BarMenuEntry[] {
  if (!data || data.state === "absent") return [];
  const waits = data.state === "ok" ? waiting(data) : [];
  return [
    ...waits.map((s): BarMenuEntry => ({ label: `${s.name} · ${s.question ?? s.project}`, action: "open", payload: { id: s.id }, glyph: ARROW })),
    { label: "Ouvrir Ledge", action: "open-app" },
  ];
}
