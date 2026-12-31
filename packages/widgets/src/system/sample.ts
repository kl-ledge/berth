import { sampleCurve } from "../sampleCurve";
import type { SystemData } from "./parse";

const GO = 1_000_000_000;

/**
 * Made-up loads with a full history, for the gallery's preview.
 * @returns The data.
 */
export function systemSample(): SystemData {
  return {
    cpu: 34,
    cpuHistory: sampleCurve(34, 0.4, 1),
    gpu: 62,
    gpuHistory: sampleCurve(62, 0.3, 0.7),
    memUsed: 19.5 * GO,
    memTotal: 32 * GO,
    disks: [
      { root: "C:", free: 430 * GO, total: 1000 * GO },
      { root: "D:", free: 800 * GO, total: 1000 * GO },
    ],
  };
}
