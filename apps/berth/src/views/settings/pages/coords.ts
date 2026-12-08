import type { Coords } from "../../../lib/snapshot";

const DOT_PAIR = /^\s*(-?\d+(?:\.\d+)?)\s*[,;\s]\s*(-?\d+(?:\.\d+)?)\s*$/;
const COMMA_PAIR = /^\s*(-?\d+(?:,\d+)?)\s*[;\s]\s*(-?\d+(?:,\d+)?)\s*$/;

/**
 * Reads a pasted position: « 45.76401, 4.83566 » as Google Maps copies it, or
 * French decimal commas split by a semicolon or a space (« 45,76 4,83 »).
 * @param text - What was typed or pasted.
 * @returns The position, or `null` when it cannot be read or is out of range.
 */
export function parseCoords(text: string): Coords | null {
  const match = DOT_PAIR.exec(text) ?? COMMA_PAIR.exec(text);
  if (!match) return null;
  const [latitude, longitude] = [match[1]!, match[2]!].map((n) => Number(n.replace(",", ".")));
  if (!(Math.abs(latitude!) <= 90 && Math.abs(longitude!) <= 180)) return null;
  return { latitude: latitude!, longitude: longitude! };
}

/**
 * A position as Google Maps writes it, « 45.764, 4.8357 ».
 * @param coords - The position.
 * @returns Its text.
 */
export function formatCoords(coords: Coords): string {
  return `${coords.latitude}, ${coords.longitude}`;
}
