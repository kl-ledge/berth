import type { CSSProperties } from "react";
import { Sparkline } from "../Sparkline";
import type { WidgetSize } from "../snapshot";
import { Tile } from "../Tile";
import type { WidgetProps } from "../types";
import type { DiskData, SystemData } from "./parse";

const LOADING = "…";
const TITLE = "Système";
const decimal = new Intl.NumberFormat("fr-FR", { minimumFractionDigits: 1, maximumFractionDigits: 1 });

// 16 px lines instead of the page's 20 px: a small tile holds the title and four rows
// (CPU, RAM, C:, D:) in its 120 px of content.
const caption: CSSProperties = { color: "var(--at-ink2)", fontSize: 12, lineHeight: "16px" };
const ink: CSSProperties = { color: "var(--at-ink)" };

/**
 * Whether a usage is high enough to turn amber.
 * @param used - Amount in use.
 * @param total - Total amount.
 * @returns `true` from 90 % used.
 */
export function isHot(used: number, total: number): boolean {
  return total > 0 && used * 10 >= total * 9;
}

/** Bytes as « 19,5 » (gigabytes of 10^9 bytes, one decimal). */
const go = (bytes: number) => decimal.format(bytes / 1_000_000_000);
const percent = (used: number, total: number) => (total > 0 ? Math.round((used * 100) / total) : 0);
const color = (hot: boolean) => (hot ? "var(--warning)" : "var(--info)");

/** One small-tile row: label, percentage and a 3 px bar; `pct` is `null` while unknown. */
function Row(props: { label: string; pct: number | null; hot?: boolean }) {
  const { label, pct, hot = false } = props;
  return (
    <div>
      <div style={{ display: "flex", justifyContent: "space-between", fontSize: 12, lineHeight: "16px", marginBottom: 3 }}>
        <span style={caption}>{label}</span>
        <span style={ink}>{pct === null ? LOADING : `${pct} %`}</span>
      </div>
      <div
        role="progressbar"
        aria-label={label}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={pct ?? undefined}
        style={{ height: 3, borderRadius: 2, background: "var(--at-raise)", overflow: "hidden" }}
      >
        <div style={{ width: `${pct ?? 0}%`, height: 3, borderRadius: 2, background: color(hot) }} />
      </div>
    </div>
  );
}

const used = (disk: DiskData) => disk.total - disk.free;

function Small({ data }: { data: SystemData }) {
  return (
    <div className="berth-fill" style={{ display: "flex", flexDirection: "column", justifyContent: "space-between" }}>
      <div style={caption}>{TITLE}</div>
      <Row label="CPU" pct={data.cpu} />
      <Row label="RAM" pct={percent(data.memUsed, data.memTotal)} hot={isHot(data.memUsed, data.memTotal)} />
      {data.disks.map((disk) => (
        <Row
          key={disk.root}
          label={disk.root}
          pct={percent(used(disk), disk.total)}
          hot={isHot(used(disk), disk.total)}
        />
      ))}
    </div>
  );
}

const warn = (hot: boolean): CSSProperties => (hot ? { color: "var(--warning)" } : ink);

function Wide({ data }: { data: SystemData }) {
  return (
    <div className="berth-fill" style={{ display: "flex", flexDirection: "column", justifyContent: "space-between" }}>
      <div style={{ display: "flex", justifyContent: "space-between", fontSize: 12 }}>
        <span style={caption}>{TITLE}</span>
        <span style={ink}>{data.cpu === null ? `CPU ${LOADING}` : `CPU ${data.cpu} %`}</span>
      </div>
      <Sparkline values={data.cpuHistory} max={100} color="var(--info)" width={242} height={44} />
      <div style={{ fontSize: 12 }}>
        <span style={warn(isHot(data.memUsed, data.memTotal))}>
          {`RAM ${go(data.memUsed)} / ${go(data.memTotal)} Go`}
        </span>
      </div>
      <div style={{ display: "flex", justifyContent: "space-between", gap: 8, fontSize: 12 }}>
        {data.disks.map((disk) => (
          <span key={disk.root} style={{ ...warn(isHot(used(disk), disk.total)), whiteSpace: "nowrap" }}>
            {`${disk.root} ${go(disk.free)} Go libres`}
          </span>
        ))}
      </div>
    </div>
  );
}

/** What the tile shows before the first measure: the title and « … ». */
function Waiting({ size }: { size: WidgetSize }) {
  return (
    <div className="berth-fill" style={{ display: "flex", flexDirection: "column", justifyContent: "space-between" }}>
      <div style={caption}>{TITLE}</div>
      <div style={{ ...caption, fontSize: size === "small" ? 28 : 32 }}>{LOADING}</div>
    </div>
  );
}

/**
 * The system widget: CPU, memory and drive usage (the system drive, then « D: ») as
 * thin bars when small; the CPU curve over two minutes, memory and each drive's free
 * space when wide. Usage of 90 % or more turns amber.
 * @param props - Tile size and the latest measure (`null` before the first one).
 */
export function System({ size, data }: WidgetProps<SystemData | null>) {
  return (
    <Tile size={size}>
      {data === null ? <Waiting size={size} /> : size === "wide" ? <Wide data={data} /> : <Small data={data} />}
    </Tile>
  );
}
