/** The system drive: its root (« C: »), and free and total bytes. */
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
  /** Physical memory in use, in bytes. */
  memUsed: number;
  /** Physical memory, in bytes. */
  memTotal: number;
  /** The system drive, when it could be read. */
  disk: DiskData | null;
}

const isNumber = (v: unknown): v is number => typeof v === "number" && Number.isFinite(v);
const isRecord = (v: unknown): v is Record<string, unknown> => typeof v === "object" && v !== null;

/**
 * Checks the raw entry of the system widget.
 * @param raw - The value of `snapshot.widgets.system`.
 * @returns The data, or `null` when it does not have the published shape.
 */
export function parseSystem(raw: unknown): SystemData | null {
  if (!isRecord(raw)) return null;
  const { cpu, cpuHistory, memUsed, memTotal, disk } = raw;
  if (cpu !== null && !isNumber(cpu)) return null;
  if (!Array.isArray(cpuHistory) || !cpuHistory.every(isNumber)) return null;
  if (!isNumber(memUsed) || !isNumber(memTotal)) return null;
  if (disk !== null) {
    if (!isRecord(disk) || typeof disk.root !== "string" || !isNumber(disk.free) || !isNumber(disk.total)) return null;
    return { cpu, cpuHistory, memUsed, memTotal, disk: { root: disk.root, free: disk.free, total: disk.total } };
  }
  return { cpu, cpuHistory, memUsed, memTotal, disk: null };
}
