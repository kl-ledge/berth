import type { Sky } from "../snapshot";

/** The label shown under the temperature, by sky (same words as `sky_label` in Rust). */
export const SKY_LABEL: Record<Sky, string> = {
  clear: "Ciel dégagé",
  partlyCloudy: "Éclaircies",
  cloudy: "Couvert",
  fog: "Brouillard",
  drizzle: "Bruine",
  rain: "Pluie",
  snow: "Neige",
  showers: "Averses",
  thunder: "Orage",
};

/** A cloud resting on y = 15, for the skies that fall from one. */
const HIGH_CLOUD = "M7.5 15h9a3.5 3.5 0 000-7 5.2 5.2 0 00-10 1.4A2.9 2.9 0 007.5 15z";

/** One stroked path per sky, on a 24 × 24 grid. */
const PATHS: Record<Sky, string> = {
  clear:
    "M12 2.5v2M12 19.5v2M2.5 12h2M19.5 12h2M5.3 5.3l1.4 1.4M17.3 17.3l1.4 1.4M5.3 18.7l1.4-1.4M17.3 6.7l1.4-1.4M16 12a4 4 0 11-8 0 4 4 0 018 0z",
  partlyCloudy:
    "M8 3v2M3 8h2M4.5 4.5l1.4 1.4M11.5 4.5l-1 1M8 12a4 4 0 113.5-6M9 20h9a3.5 3.5 0 000-7 5 5 0 00-9.6 1.5A2.8 2.8 0 009 20z",
  cloudy: "M7.5 19h9.5a4.5 4.5 0 000-9 6 6 0 00-11.6 1.8A3.6 3.6 0 007.5 19z",
  fog: "M7.5 11.5h9a3 3 0 000-6 4.5 4.5 0 00-8.7 1.2A2.4 2.4 0 007.5 11.5zM4 15h16M6 18.5h12M8.5 22h7",
  drizzle: `${HIGH_CLOUD}M9 18.5v.5M13 18.5v.5M17 18.5v.5M11 21.5v.5M15 21.5v.5`,
  rain: `${HIGH_CLOUD}M9 18l-1 3.5M13 18l-1 3.5M17 18l-1 3.5`,
  snow: `${HIGH_CLOUD}M8 18.5l2 2M10 18.5l-2 2M14 18.5l2 2M16 18.5l-2 2M11 21.5l2 2M13 21.5l-2 2`,
  showers:
    "M6 2.5v1.5M2.5 6h1.5M3.5 3.5l1 1M5.5 10.5a3.5 3.5 0 013.8-5.3M9.5 15h8a3.5 3.5 0 000-7 5 5 0 00-9.5 1.4A2.8 2.8 0 009.5 15zM11 18l-1 3.5M15 18l-1 3.5M19 18l-1 3.5",
  thunder: `${HIGH_CLOUD}M13 16.5l-2.5 3.5h3.5l-2.5 3.5`,
};

/**
 * The pictogram of a sky: one coral stroke, labelled with the sky's name.
 * @param props - The sky and the size in pixels.
 */
export function SkyIcon({ sky, px }: { sky: Sky; px: number }) {
  return (
    <svg
      role="img"
      aria-label={SKY_LABEL[sky]}
      width={px}
      height={px}
      viewBox="0 0 24 24"
      fill="none"
      stroke="var(--at-coral)"
      strokeWidth={1.6}
      strokeLinecap="round"
      strokeLinejoin="round"
      style={{ flex: "none" }}
    >
      <path d={PATHS[sky]} />
    </svg>
  );
}
