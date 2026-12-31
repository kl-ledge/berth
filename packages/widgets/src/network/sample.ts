import { sampleCurve } from "../sampleCurve";
import type { NetworkData } from "./parse";

/**
 * Made-up rates on a wired connection with a full history, for the gallery's preview.
 * @returns The data.
 */
export function networkSample(): NetworkData {
  const down = 12_400_000;
  const up = 3_100_000;
  return { link: "wired", name: null, down, up, downHistory: sampleCurve(down, 0.6, 1), upHistory: sampleCurve(up, 0.4, 0.7) };
}
