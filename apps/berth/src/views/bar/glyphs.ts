import type { PixelGrid } from "../../lib/pixels";
import type { NetworkView, StatusView } from "../../lib/snapshot";

/**
 * The status pictograms as paths on a device-pixel grid ({@link PixelGrid}): a 16-unit
 * design whose straight lines are moved to where the stroke fills whole pixels, so they
 * stay sharp at any screen and bar scale. Curves (the waves, the Wi-Fi arcs) are smoothed
 * by the webview like any curve. Drawing them is `icons.tsx`'s job.
 */

/** How loud the output is, as the speaker shows it. */
export type VolumeLevel = "muted" | "silent" | "low" | "medium" | "high";

/** One path of a pictogram. */
export interface GlyphPart {
  /** Absolute path commands, in device pixels. */
  d: string;
  /** What the part is, for tests and styles. */
  role: "body" | "wave" | "cross" | "dot" | "arc" | "slash" | "level" | "bolt";
  /** Filled rather than stroked. */
  fill?: boolean;
  /** Drawn faint: a Wi-Fi bar the signal does not reach. */
  dim?: boolean;
}

/** A pictogram: its name (`data-icon`) and its parts. */
export interface Glyph {
  name: string;
  parts: GlyphPart[];
}

/** Coordinates in a path: two decimals at most, no trailing zeros. */
const n = (value: number) => String(Math.round(value * 100) / 100);

/**
 * The speaker's level, by thirds like Windows: no wave at 0, then one, two, three.
 * @param volume - The output's volume from the snapshot.
 * @returns The level to draw.
 */
export function volumeLevel(volume: NonNullable<StatusView["volume"]>): VolumeLevel {
  if (volume.muted) return "muted";
  if (volume.percent <= 0) return "silent";
  if (volume.percent <= 33) return "low";
  if (volume.percent <= 66) return "medium";
  return "high";
}

/** Radii of the three waves, in design units, from the speaker's mouth. */
const WAVE_RADII = [2.5, 5, 7.5];
/** Half the angle a wave spans. */
const WAVE_ANGLE = (50 * Math.PI) / 180;
/** How many waves each level shows. */
const WAVES: Record<VolumeLevel, number> = { muted: 0, silent: 0, low: 1, medium: 2, high: 3 };

/**
 * The speaker: its body, then the level's waves, or a cross when muted.
 * @param level - From {@link volumeLevel}.
 * @param grid - The pictogram's pixel grid.
 * @returns The pictogram.
 */
export function volumeGlyph(level: VolumeLevel, grid: PixelGrid): Glyph {
  const { at } = grid;
  const unit = grid.px / 16;
  const [top, bottom] = [at(6), at(10)];
  const body = `M${n(at(1.5))} ${n(top)}H${n(at(4))}L${n(at(7.5))} ${n(at(3))}V${n(at(13))}L${n(at(4))} ${n(bottom)}H${n(at(1.5))}Z`;
  const parts: GlyphPart[] = [{ d: body, role: "body" }];
  const cx = at(7.5);
  const cy = (top + bottom) / 2;
  for (const radius of WAVE_RADII.slice(0, WAVES[level])) {
    const r = radius * unit;
    const x = cx + r * Math.cos(WAVE_ANGLE);
    const dy = r * Math.sin(WAVE_ANGLE);
    parts.push({ d: `M${n(x)} ${n(cy - dy)}A${n(r)} ${n(r)} 0 0 1 ${n(x)} ${n(cy + dy)}`, role: "wave" });
  }
  if (level === "muted") {
    const [x0, x1] = [at(10.5), at(14.5)];
    parts.push({ d: `M${n(x0)} ${n(top)}L${n(x1)} ${n(bottom)}M${n(x1)} ${n(top)}L${n(x0)} ${n(bottom)}`, role: "cross" });
  }
  return { name: level === "muted" ? "muted" : "volume", parts };
}

/** Radii of the three Wi-Fi arcs, in design units, around the dot. */
const ARC_RADII = [3.5, 7, 10.5];

/**
 * The Wi-Fi fan: a dot and three arcs, lit up to `bars` (0 to 4), the rest faint.
 * @param bars - How many of the four parts the signal lights.
 * @param grid - The pictogram's pixel grid.
 * @returns The parts, dot first.
 */
function wifiParts(bars: number, grid: PixelGrid): GlyphPart[] {
  const unit = grid.px / 16;
  const cx = grid.px / 2;
  const cy = 13 * unit;
  const dot = Math.max(1, grid.stroke);
  const parts: GlyphPart[] = [
    {
      d: `M${n(cx - dot)} ${n(cy)}A${n(dot)} ${n(dot)} 0 1 0 ${n(cx + dot)} ${n(cy)}A${n(dot)} ${n(dot)} 0 1 0 ${n(cx - dot)} ${n(cy)}Z`,
      role: "dot",
      fill: true,
    },
  ];
  for (const radius of ARC_RADII) {
    const r = radius * unit;
    const d = r * Math.SQRT1_2;
    parts.push({ d: `M${n(cx - d)} ${n(cy - d)}A${n(r)} ${n(r)} 0 0 1 ${n(cx + d)} ${n(cy - d)}`, role: "arc" });
  }
  return parts.map((part, i) => (i < bars ? part : { ...part, dim: true }));
}

/**
 * The network: a cable for a wired or unknown link, the Wi-Fi fan by signal strength,
 * or a faint fan struck out when offline.
 * @param network - The connectivity from the snapshot.
 * @param grid - The pictogram's pixel grid.
 * @returns The pictogram.
 */
export function networkGlyph(network: NetworkView, grid: PixelGrid): Glyph {
  const { at } = grid;
  if (network.kind === "wifi") return { name: "wifi", parts: wifiParts(network.bars, grid) };
  if (network.kind === "offline") {
    const slash = { d: `M${n(at(2))} ${n(at(2))}L${n(at(14))} ${n(at(14))}`, role: "slash" as const };
    return { name: "offline", parts: [...wifiParts(0, grid), slash] };
  }
  const box = (x0: number, y0: number, x1: number, y1: number) => `M${n(at(x0))} ${n(at(y0))}H${n(at(x1))}V${n(at(y1))}H${n(at(x0))}Z`;
  const d =
    box(6, 1.5, 10, 5) +
    box(1.5, 10.5, 5.5, 14.5) +
    box(10.5, 10.5, 14.5, 14.5) +
    `M${n(at(8))} ${n(at(5))}V${n(at(8))}` +
    `M${n(at(3.5))} ${n(at(10.5))}V${n(at(8))}H${n(at(12.5))}V${n(at(10.5))}`;
  return { name: "wired", parts: [{ d, role: "body" }] };
}

/** The charger's bolt, in design units: a filled outline that passes the case above and below. */
const BOLT: [number, number][] = [
  [8.5, 1],
  [4.9, 8.8],
  [7, 8.8],
  [6, 15],
  [9.6, 7.2],
  [7.5, 7.2],
];

/**
 * The battery: its case and tip, a charge bar of whole pixels inside it, and a bolt over
 * them while the charger is plugged in. `icons.tsx` cuts the bolt's outline out of the rest.
 * @param percent - The charge, 0 to 100 (outside values are clamped).
 * @param charging - Whether the charger is plugged in.
 * @param grid - The pictogram's pixel grid.
 * @returns The pictogram.
 */
export function batteryGlyph(percent: number, charging: boolean, grid: PixelGrid): Glyph {
  const { at, stroke } = grid;
  const [left, right, top, bottom] = [at(1.5), at(13), at(4.5), at(11.5)];
  const parts: GlyphPart[] = [
    {
      d: `M${n(left)} ${n(top)}H${n(right)}V${n(bottom)}H${n(left)}ZM${n(at(15))} ${n(at(6.5))}V${n(at(9.5))}`,
      role: "body",
    },
  ];
  // Half the stroke to its inner edge, then a gap of one pixel (two from a 3 px stroke).
  const inset = stroke / 2 + Math.ceil(stroke / 2);
  const [x0, x1, y0, y1] = [left + inset, right - inset, top + inset, bottom - inset];
  const share = Math.min(100, Math.max(0, percent)) / 100;
  const width = share > 0 ? Math.max(1, Math.round((x1 - x0) * share)) : 0;
  if (width > 0) {
    parts.push({ d: `M${n(x0)} ${n(y0)}H${n(x0 + width)}V${n(y1)}H${n(x0)}Z`, role: "level", fill: true });
  }
  if (charging) {
    const unit = grid.px / 16;
    parts.push({ d: `M${BOLT.map(([x, y]) => `${n(x * unit)} ${n(y * unit)}`).join("L")}Z`, role: "bolt", fill: true });
  }
  return { name: "battery", parts };
}
