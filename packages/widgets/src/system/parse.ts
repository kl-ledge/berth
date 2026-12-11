/** One drive: its root (« C: »), and free and total bytes. */
export interface DiskData {
  root: string;
  free: number;
  total: number;
}

/** What the system source publishes (mirror of the Rust `SystemData`). */
export interface SystemData {
  /** Share of busy CPU time, 0 to 100; `null` before the second measure. */
  cpu: number | null;
  /** The last CPU readings, oldest first (60 at most, 2 s apart). */
  cpuHistory: number[];
  /** Busiest GPU engine load, 0 to 100; `null` before the second measure or without GPU counters. */
  gpu: number | null;
  /** The last GPU readings, oldest first (60 at most, 2 s apart). */
  gpuHistory: number[];
  /** Physical memory in use, in bytes. */
  memUsed: number;
  /** Physical memory, in bytes. */
  memTotal: number;
  /** The drives that could be read: the system drive first, then « D: ». */
  disks: DiskData[];
}

const isNumber = (v: unknown): v is number => typeof v === "number" && Number.isFinite(v);
const isRecord = (v: unknown): v is Record<string, unknown> => typeof v === "object" && v !== null;
const isDisk = (v: unknown): v is DiskData => isRecord(v) && typeof v.root === "string" && isNumber(v.free) && isNumber(v.total);

/**
 * Checks the raw entry of the system widget.
 * @param raw - The value of `snapshot.widgets.system`.
 * @returns The data, or `null` when it does not have the published shape.
 */
export function parseSystem(raw: unknown): SystemData | null {
  if (!isRecord(raw)) return null;
  const { cpu, cpuHistory, gpu, gpuHistory, memUsed, memTotal, disks } = raw;
  if (cpu !== null && !isNumber(cpu)) return null;
  if (!Array.isArray(cpuHistory) || !cpuHistory.every(isNumber)) return null;
  if (gpu !== null && !isNumber(gpu)) return null;
  if (!Array.isArray(gpuHistory) || !gpuHistory.every(isNumber)) return null;
  if (!isNumber(memUsed) || !isNumber(memTotal)) return null;
  if (!Array.isArray(disks) || !disks.every(isDisk)) return null;
  const copies = disks.map(({ root, free, total }) => ({ root, free, total }));
  return { cpu, cpuHistory, gpu, gpuHistory, memUsed, memTotal, disks: copies };
}
