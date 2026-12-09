import { useRef } from "react";
import { pixelGrid } from "../../lib/pixels";
import type { NetworkView } from "../../lib/snapshot";
import { useDevicePixelRatio } from "../../lib/useDevicePixelRatio";
import { usePixelSnap } from "../../lib/usePixelSnap";
import { batteryGlyph, networkGlyph, volumeGlyph, type Glyph, type VolumeLevel } from "./glyphs";

/** The status pictograms' side in CSS pixels, before any scale, as in the mockup. */
const ICON_SIZE = 16;
/** How faint a Wi-Fi bar the signal does not reach is, as Windows draws it. */
const DIM_OPACITY = 0.3;

/** What every status pictogram takes besides its readout. */
interface ScaleProps {
  /**
   * The CSS `zoom` of the surface it is drawn on: the bar scale over 100 inside the bar,
   * 1 in a panel drawn outside the bar's zoom. Default 1.
   */
  zoom?: number | undefined;
}

/**
 * A glyph on a box of whole device pixels: the screen's ratio times `zoom` gives the
 * device pixels per CSS pixel, the box is sized so it covers a whole number of them, the
 * view box counts them one by one, and the content moves by less than a pixel to start on
 * one (`usePixelSnap`).
 * @param props - `glyph`: draws the pictogram on its grid; `zoom`: see {@link ScaleProps};
 * `level`: a `data-level` for the speaker.
 * @returns The decorative pictogram.
 */
function Pictogram({ glyph, zoom = 1, level }: { glyph: (grid: ReturnType<typeof pixelGrid>) => Glyph; level?: string } & ScaleProps) {
  const grid = pixelGrid(ICON_SIZE, useDevicePixelRatio() * zoom);
  const svg = useRef<SVGSVGElement>(null);
  const content = useRef<SVGGElement>(null);
  // The view box counts device pixels, so the shift goes in as is.
  usePixelSnap(svg, (x, y) => content.current?.setAttribute("transform", `translate(${x} ${y})`));
  const { name, parts } = glyph(grid);
  return (
    <svg
      ref={svg}
      aria-hidden="true"
      data-icon={name}
      data-level={level}
      width={grid.css}
      height={grid.css}
      viewBox={`0 0 ${grid.px} ${grid.px}`}
      fill="none"
      stroke="currentColor"
      strokeWidth={grid.stroke}
      strokeLinecap="round"
      strokeLinejoin="round"
      overflow="visible"
      style={{ flex: "none" }}
    >
      <g ref={content}>
        {parts.map((part, i) => (
          <path
            key={i}
            d={part.d}
            data-part={part.role}
            fill={part.fill ? "currentColor" : undefined}
            stroke={part.fill ? "none" : undefined}
            opacity={part.dim ? DIM_OPACITY : undefined}
          />
        ))}
      </g>
    </svg>
  );
}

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
 * The speaker, with one to three waves by level, none at 0, crossed out when muted.
 * @param props - `level`: from `volumeLevel`; `zoom`: see {@link ScaleProps}.
 * @returns The decorative pictogram.
 */
export function VolumeIcon({ level, zoom }: { level: VolumeLevel } & ScaleProps) {
  return <Pictogram glyph={(grid) => volumeGlyph(level, grid)} zoom={zoom} level={level} />;
}

/**
 * The network's pictogram: cable, Wi-Fi by signal strength, or a faint Wi-Fi struck out
 * when offline. An unknown state wears the cable.
 * @param props - `network`: the connectivity to draw; `zoom`: see {@link ScaleProps}.
 * @returns The decorative pictogram.
 */
export function NetworkIcon({ network, zoom }: { network: NetworkView } & ScaleProps) {
  return <Pictogram glyph={(grid) => networkGlyph(network, grid)} zoom={zoom} />;
}

/**
 * The battery, filled to its charge in whole pixels.
 * @param props - `percent`: the charge, 0 to 100; `zoom`: see {@link ScaleProps}.
 * @returns The decorative pictogram.
 */
export function BatteryIcon({ percent, zoom }: { percent: number } & ScaleProps) {
  return <Pictogram glyph={(grid) => batteryGlyph(percent, grid)} zoom={zoom} />;
}
