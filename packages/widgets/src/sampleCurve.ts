/** Readings a source keeps: a full history. */
const LENGTH = 60;

/**
 * A full history of made-up readings, always the same, that ends at `last`.
 * @param last - The newest reading.
 * @param swing - How far the curve moves around it, as a share of `last` (0 to 1).
 * @param pace - How fast it moves: two curves of one tile take different ones.
 * @returns 60 whole numbers, oldest first.
 */
export function sampleCurve(last: number, swing: number, pace: number): number[] {
  return Array.from({ length: LENGTH }, (_, i) => {
    const age = (LENGTH - 1 - i) * pace;
    return Math.round(last * (1 + swing * (0.65 * Math.sin(age / 4) + 0.35 * Math.sin(age / 1.3))));
  });
}
