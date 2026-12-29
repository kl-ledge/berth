import { useId, useRef } from "react";
import { pixelGrid } from "../../lib/pixels";
import type { NetworkView } from "../../lib/snapshot";
import { useDevicePixelRatio } from "../../lib/useDevicePixelRatio";
import { usePixelSnap } from "../../lib/usePixelSnap";
import { batteryGlyph, networkGlyph, volumeGlyph, type Glyph, type GlyphPart, type VolumeLevel } from "./glyphs";

/** The status pictograms' side in CSS pixels, before any scale, as in the mockup. */
const ICON_SIZE = 16;
/** How faint a Wi-Fi bar the signal does not reach is, as Windows draws it. */
const DIM_OPACITY = 0.3;

/** One path of a pictogram, in the bar's text colour; the bolt wears the accent. */
function Part({ part }: { part: GlyphPart }) {
  return (
    <path
      d={part.d}
      data-part={part.role}
      fill={part.role === "bolt" ? "var(--at-coral)" : part.fill ? "currentColor" : undefined}
      stroke={part.fill ? "none" : undefined}
      opacity={part.dim ? DIM_OPACITY : undefined}
    />
  );
}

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
 * one (`usePixelSnap`). A bolt is drawn over the other parts, which a mask cuts one stroke
 * away from it: the bar may be see-through, so no colour could stand for that gap.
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
  const maskId = useId();
  const { name, parts } = glyph(grid);
  const bolt = parts.find((part) => part.role === "bolt");
  const rest = parts.filter((part) => part !== bolt).map((part, i) => <Part key={i} part={part} />);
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
        {bolt ? (
          <>
            <mask id={maskId} maskUnits="userSpaceOnUse" x={0} y={0} width={grid.px} height={grid.px}>
              <rect width={grid.px} height={grid.px} fill="white" stroke="none" />
              <path d={bolt.d} fill="black" stroke="black" strokeWidth={2 * grid.stroke} />
            </mask>
            <g mask={`url(#${maskId})`}>{rest}</g>
            <Part part={bolt} />
          </>
        ) : (
          rest
        )}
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
 * Windows' logo in its blue, before « Démarrer ».
 * @returns The decorative logo.
 */
export function WindowsLogo() {
  return (
    <svg aria-hidden="true" width="14" height="14" viewBox="0 0 16 16" fill="#0a84e0" style={{ flex: "none" }}>
      <path d="M1 1h6.6v6.6H1zM8.4 1H15v6.6H8.4zM1 8.4h6.6V15H1zM8.4 8.4H15V15H8.4z" />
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
 * The battery, filled to its charge in whole pixels, under a coral bolt while the charger
 * is plugged in.
 * @param props - `percent`: the charge, 0 to 100; `charging`: the charger is plugged in; `zoom`: see {@link ScaleProps}.
 * @returns The decorative pictogram.
 */
export function BatteryIcon({ percent, charging, zoom }: { percent: number; charging: boolean } & ScaleProps) {
  return <Pictogram glyph={(grid) => batteryGlyph(percent, charging, grid)} zoom={zoom} />;
}
