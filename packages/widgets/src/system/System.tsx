import type { CSSProperties } from "react";
import { Sparkline } from "../Sparkline";
import type { WidgetSize } from "../snapshot";
import { Tile } from "../Tile";
import type { WidgetProps } from "../types";
import type { SystemData } from "./parse";

const LOADING = "…";
const TITLE = "Système";
const decimal = new Intl.NumberFormat("fr-FR", { minimumFractionDigits: 1, maximumFractionDigits: 1 });

const caption: CSSProperties = { color: "var(--at-ink2)", fontSize: 12 };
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

/** One small-tile row: label, percentage and a 6 px bar; `pct` is `null` while unknown. */
function Row(props: { label: string; pct: number | null; hot?: boolean }) {
  const { label, pct, hot = false } = props;
  return (
    <div>
      <div style={{ display: "flex", justifyContent: "space-between", fontSize: 12, marginBottom: 4 }}>
        <span style={caption}>{label}</span>
        <span style={ink}>{pct === null ? LOADING : `${pct} %`}</span>
      </div>
      <div
        role="progressbar"
        aria-label={label}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={pct ?? undefined}
        style={{ height: 6, borderRadius: 3, background: "var(--at-raise)", overflow: "hidden" }}
      >
        <div style={{ width: `${pct ?? 0}%`, height: 6, borderRadius: 3, background: color(hot) }} />
      </div>
    </div>
  );
}

function Small({ data }: { data: SystemData }) {
  const { disk } = data;
  return (
    <div className="berth-fill" style={{ display: "flex", flexDirection: "column", justifyContent: "space-between" }}>
      <div style={caption}>{TITLE}</div>
      <Row label="CPU" pct={data.cpu} />
      <Row label="RAM" pct={percent(data.memUsed, data.memTotal)} hot={isHot(data.memUsed, data.memTotal)} />
      {disk && (
        <Row
          label={disk.root}
          pct={percent(disk.total - disk.free, disk.total)}
          hot={isHot(disk.total - disk.free, disk.total)}
        />
      )}
    </div>
  );
}

function Wide({ data }: { data: SystemData }) {
  const { disk } = data;
  const ram: CSSProperties = isHot(data.memUsed, data.memTotal) ? { color: "var(--warning)" } : ink;
  const drive: CSSProperties =
    disk && isHot(disk.total - disk.free, disk.total) ? { color: "var(--warning)" } : ink;
  return (
    <div className="berth-fill" style={{ display: "flex", flexDirection: "column", justifyContent: "space-between" }}>
      <div style={{ display: "flex", justifyContent: "space-between", fontSize: 12 }}>
        <span style={caption}>{TITLE}</span>
        <span style={ink}>{data.cpu === null ? `CPU ${LOADING}` : `CPU ${data.cpu} %`}</span>
      </div>
      <Sparkline values={data.cpuHistory} max={100} color="var(--info)" width={242} height={44} />
      <div style={{ display: "flex", justifyContent: "space-between", fontSize: 12 }}>
        <span style={ram}>{`RAM ${go(data.memUsed)} / ${go(data.memTotal)} Go`}</span>
        {disk && <span style={drive}>{`${disk.root} ${go(disk.free)} Go libres`}</span>}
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
 * The system widget: CPU, memory and system-drive usage as three bars when small;
 * the CPU curve over two minutes, memory and free space when wide. Usage of 90 %
 * or more turns amber.
 * @param props - Tile size and the latest measure (`null` before the first one).
 */
export function System({ size, data }: WidgetProps<SystemData | null>) {
  return (
    <Tile size={size}>
      {data === null ? <Waiting size={size} /> : size === "wide" ? <Wide data={data} /> : <Small data={data} />}
    </Tile>
  );
}
