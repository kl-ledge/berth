/**
 * The colour arithmetic of the free accent picker: `#rrggbb` to and from HSV, and the ink that
 * reads on a colour. The resolution of the accent itself (contrast fitting) is Rust's.
 */

/** A colour as the picker holds it: hue 0–360, saturation and value 0–100. */
export interface Hsv {
  h: number;
  s: number;
  v: number;
}

/** The only colour code the picker takes: `#` and six hex digits. */
export const HEX_CODE = /^#[0-9a-f]{6}$/i;

const clamp = (n: number, min: number, max: number) => Math.min(max, Math.max(min, n));

/**
 * The colour of `hsv` as `#rrggbb`, lowercase.
 * @param hsv - Hue 0–360, saturation and value 0–100; out-of-range values are clamped.
 * @returns The hex code.
 */
export function hsvToHex({ h, s, v }: Hsv): string {
  const hue = (clamp(h, 0, 360) % 360) / 60;
  const sat = clamp(s, 0, 100) / 100;
  const val = clamp(v, 0, 100) / 100;
  const chroma = val * sat;
  const x = chroma * (1 - Math.abs((hue % 2) - 1));
  const sector = Math.floor(hue);
  const sectors: readonly (readonly [number, number, number])[] = [
    [chroma, x, 0],
    [x, chroma, 0],
    [0, chroma, x],
    [0, x, chroma],
    [x, 0, chroma],
    [chroma, 0, x],
  ];
  const m = val - chroma;
  const byte = (c: number) =>
    Math.round((c + m) * 255)
      .toString(16)
      .padStart(2, "0");
  return `#${(sectors[sector] ?? [0, 0, 0]).map(byte).join("")}`;
}

/**
 * The HSV of a `#rrggbb` code.
 * @param hex - A code matching {@link HEX_CODE}.
 * @param hue - The hue to keep when the colour has none (a grey), as the picker's strip stays put.
 * @returns Hue 0–360, saturation and value 0–100.
 */
export function hexToHsv(hex: string, hue = 0): Hsv {
  const [r, g, b] = rgb(hex).map((c) => c / 255) as [number, number, number];
  const max = Math.max(r, g, b);
  const delta = max - Math.min(r, g, b);
  let h = hue;
  if (delta > 0) {
    if (max === r) h = 60 * (((g - b) / delta + 6) % 6);
    else if (max === g) h = 60 * ((b - r) / delta + 2);
    else h = 60 * ((r - g) / delta + 4);
  }
  return { h, s: max === 0 ? 0 : (delta / max) * 100, v: max * 100 };
}

function rgb(hex: string): number[] {
  return [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16));
}

/** WCAG 2 relative luminance of a `#rrggbb` colour. */
function luminance(hex: string): number {
  const [r, g, b] = rgb(hex).map((c) => {
    const s = c / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  }) as [number, number, number];
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x) as [number, number];
  return (hi + 0.05) / (lo + 0.05);
}

/** Berth's dark ink. */
const DARK_INK = "#1b1712";

/**
 * Whichever of white and Berth's dark ink contrasts more with `hex`, as Rust's `ink_on` picks it.
 * @param hex - A `#rrggbb` colour.
 * @returns `#ffffff` or `#1b1712`.
 */
export function inkOn(hex: string): string {
  return contrast(hex, "#ffffff") >= contrast(hex, DARK_INK) ? "#ffffff" : DARK_INK;
}
