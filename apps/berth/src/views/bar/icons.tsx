import type { NetworkView } from "../../lib/snapshot";

/** Stroke attributes shared by the status pictograms: 16 px, 1.8 stroke, as in the mockup. */
const STROKE = {
  width: 16,
  height: 16,
  viewBox: "0 0 24 24",
  fill: "none",
  stroke: "currentColor",
  strokeWidth: 1.8,
  strokeLinecap: "round",
  strokeLinejoin: "round",
  "aria-hidden": true,
} as const;

/**
 * Berth's logo: three coral blocks, 16 px.
 * @returns The decorative logo.
 */
export function BerthLogo() {
  return (
    <svg aria-hidden="true" width="16" height="16" viewBox="0 0 16 16" fill="var(--at-coral)">
      <rect x="2" y="2" width="12" height="5" rx="1.5" />
      <rect x="2" y="9" width="5" height="5" rx="1.5" />
      <rect x="9" y="9" width="5" height="5" rx="1.5" />
    </svg>
  );
}

/**
 * The speaker, crossed out when muted.
 * @param props - `muted`: whether the sound is off.
 * @returns The decorative pictogram.
 */
export function VolumeIcon({ muted }: { muted: boolean }) {
  return (
    <svg {...STROKE} data-icon={muted ? "muted" : "volume"}>
      <path d="M4 10v4h4l5 4V6l-5 4z" />
      <path d={muted ? "M17 10l4 4M21 10l-4 4" : "M17 9a4 4 0 010 6"} />
    </svg>
  );
}

/** The path of each network pictogram; an unknown state wears the wired one. */
const NETWORK_PATHS: Record<NetworkView["kind"], string> = {
  wired: "M9 3h6v5H9zM4 16h5v5H4zM15 16h5v5h-5zM12 8v4M6.5 16v-4h11v4",
  wifi: "M2.5 9a14 14 0 0119 0M5.5 12.5a9.5 9.5 0 0113 0M8.5 16a5 5 0 017 0M12 19.5h.01",
  offline: "M2.5 9a14 14 0 0119 0M5.5 12.5a9.5 9.5 0 0113 0M8.5 16a5 5 0 017 0M12 19.5h.01M3 3l18 18",
  unknown: "M9 3h6v5H9zM4 16h5v5H4zM15 16h5v5h-5zM12 8v4M6.5 16v-4h11v4",
};

/**
 * The network's pictogram: cable, Wi-Fi, or Wi-Fi struck out when offline.
 * @param props - `network`: the connectivity to draw.
 * @returns The decorative pictogram.
 */
export function NetworkIcon({ network }: { network: NetworkView }) {
  const kind = network.kind === "unknown" ? "wired" : network.kind;
  return (
    <svg {...STROKE} data-icon={kind}>
      <path d={NETWORK_PATHS[network.kind]} />
    </svg>
  );
}

/**
 * The battery, filled to its charge.
 * @param props - `percent`: the charge, 0 to 100.
 * @returns The decorative pictogram.
 */
export function BatteryIcon({ percent }: { percent: number }) {
  const fill = (Math.min(100, Math.max(0, percent)) / 100) * 11;
  return (
    <svg {...STROKE} data-icon="battery">
      <path d="M3 8h15v8H3zM21 11v2" />
      {fill > 0 ? <rect x="5" y="10" width={fill} height="4" rx="0.5" fill="currentColor" stroke="none" /> : null}
    </svg>
  );
}
