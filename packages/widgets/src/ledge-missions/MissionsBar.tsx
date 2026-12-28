import { BarItem, BarText, barCaption } from "../BarItem";
import { ARROW, FLASH_MS, useFlash } from "../ledge/LedgeBar";
import type { BarMenuEntry, BarWidgetProps } from "../types";
import { calmLine, KIND_WORD, mine, STATE_TITLE, type MissionsData } from "./parse";

/** The widget's glyph: a flag on its pole. */
export const FLAG = "M5 21V4M5 4h12l-2.5 4L17 12H5";

const LABEL = "Missions OpenRig";

function Flag({ color }: { color: string }) {
  return (
    <svg
      width="16"
      height="16"
      viewBox="0 0 24 24"
      fill="none"
      stroke={color}
      strokeWidth="2"
      strokeLinejoin="round"
      aria-hidden
      style={{ flex: "none" }}
    >
      <path d={FLAG} />
    </svg>
  );
}

/**
 * The missions widget in the top bar: the oldest « À toi » card (« Bug de veille du panneau
 * Autorisation +2 »), else « 4 missions en cours », « 2 missions en attente » or « Aucune
 * mission », and a state's title when the board cannot be read. The item flashes for 300 ms
 * when a new « À toi » card appears.
 * @param props - The source's data, `null` until it publishes.
 * @returns The bar item.
 */
export function MissionsBar({ data }: BarWidgetProps<MissionsData | null>) {
  const mines = data?.state === "ok" ? mine(data) : [];
  const flashing = useFlash(mines.map((c) => c.id));
  const frame = flashing
    ? { className: "missions-flash", style: { background: "var(--at-wash)", borderRadius: 8, transition: `background ${FLASH_MS}ms` } }
    : { className: undefined, style: undefined };
  if (!data || data.state !== "ok") {
    return (
      <BarItem label={LABEL}>
        <Flag color="var(--at-ink2)" />
        <span style={barCaption}>{data ? STATE_TITLE[data.state as Exclude<MissionsData["state"], "ok">] : "…"}</span>
      </BarItem>
    );
  }
  const first = mines[0];
  if (!first) {
    const calm = calmLine(data.counts);
    return (
      <BarItem label={LABEL} {...frame}>
        <Flag color="var(--at-ink2)" />
        {calm.count !== null && <span>{String(calm.count)}</span>}
        <span style={barCaption}>{calm.words}</span>
      </BarItem>
    );
  }
  const more = data.counts.mine - 1;
  return (
    <BarItem label={LABEL} {...frame}>
      <Flag color="var(--at-coral)" />
      <BarText text={first.title} maxWidth={220} style={{ fontWeight: 600 }} />
      <span style={barCaption}>{KIND_WORD[first.kind]}</span>
      {more > 0 && (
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
        >{`+${more}`}</span>
      )}
    </BarItem>
  );
}

/**
 * The bar menu of the missions widget: one entry per published « À toi » card (opens it in
 * Ledge), then « Ouvrir les missions »; only « Ouvrir les missions » when OpenRig is stopped or
 * unreachable, only « Ouvrir Ledge » when Ledge is offline or outdated, nothing when absent.
 * @param data - The source's data, `null` until it publishes.
 * @returns The entries.
 */
export function missionsBarMenu(data: MissionsData | null): BarMenuEntry[] {
  if (!data || data.state === "absent") return [];
  if (data.state === "offline" || data.state === "outdated") return [{ label: "Ouvrir Ledge", action: "open-app" }];
  const cards = data.state === "ok" ? mine(data).slice(0, 8) : [];
  return [
    ...cards.map((c): BarMenuEntry => ({ label: `${c.title} · ${KIND_WORD[c.kind]}`, action: "open", payload: { id: c.id }, glyph: ARROW })),
    { label: "Ouvrir les missions", action: "open-board" },
  ];
}
