import type { CSSProperties } from "react";
import { Sparkline } from "../Sparkline";
import { Tile } from "../Tile";
import type { WidgetProps } from "../types";
import { formatRate, splitRate, unitOf } from "./format";
import type { Link, NetworkData } from "./parse";

const LOADING = "…";
const caption: CSSProperties = { color: "var(--at-ink2)", fontSize: 12 };
const ink: CSSProperties = { color: "var(--at-ink)" };
const column: CSSProperties = { display: "flex", flexDirection: "column", justifyContent: "space-between" };

/** The name when the connection has none. */
const FALLBACK: Record<Link, string> = { wifi: "Wi-Fi", wired: "Ethernet", offline: "Réseau", unknown: "Réseau" };

function Name({ text }: { text: string }) {
  return (
    <div className="berth-ellipsis" title={text} style={{ ...caption, minWidth: 0 }}>
      {text}
    </div>
  );
}

function Small({ data, top }: { data: NetworkData; top: string }) {
  const unit = unitOf(Math.max(data.down, data.up));
  const big: CSSProperties = { fontSize: 24, lineHeight: "28px", fontWeight: 600 };
  return (
    <div className="berth-fill" style={column}>
      <Name text={top} />
      <div>
        <div style={big}>{`↓ ${splitRate(data.down, unit).value}`}</div>
        <div style={{ ...big, color: "var(--at-ink2)" }}>{`↑ ${splitRate(data.up, unit).value}`}</div>
        <div style={caption}>{unit}</div>
      </div>
    </div>
  );
}

function Wide({ data, top }: { data: NetworkData; top: string }) {
  const max = Math.max(1, ...data.downHistory, ...data.upHistory);
  return (
    <div className="berth-fill" style={column}>
      <Name text={top} />
      <div style={{ position: "relative", width: 242, height: 52 }}>
        <Sparkline values={data.downHistory} max={max} color="var(--info)" width={242} height={52} />
        <div style={{ position: "absolute", inset: 0 }}>
          <Sparkline values={data.upHistory} max={max} color="var(--at-ink2)" width={242} height={52} />
        </div>
      </div>
      <div style={{ display: "flex", justifyContent: "space-between", fontSize: 12, ...ink }}>
        <span>{`↓ ${formatRate(data.down)}`}</span>
        <span>{`↑ ${formatRate(data.up)}`}</span>
      </div>
    </div>
  );
}

/**
 * The network widget: connection name and both rates when small; two curves over
 * a minute (download in blue, upload in grey) and the rates when wide. Offline
 * shows « Hors ligne » and zero rates.
 * @param props - Tile size and the latest measure (`null` before the first one).
 */
export function Network({ size, data }: WidgetProps<NetworkData | null>) {
  if (data === null) {
    return (
      <Tile size={size}>
        <div className="berth-fill" style={column}>
          <Name text={FALLBACK.unknown} />
          <div style={{ ...caption, fontSize: 28 }}>{LOADING}</div>
        </div>
      </Tile>
    );
  }
  const offline = data.link === "offline";
  const top = offline ? "Hors ligne" : (data.name ?? FALLBACK[data.link]);
  const shown: NetworkData = offline
    ? { ...data, down: 0, up: 0, downHistory: data.downHistory.map(() => 0), upHistory: data.upHistory.map(() => 0) }
    : data;
  return <Tile size={size}>{size === "wide" ? <Wide data={shown} top={top} /> : <Small data={shown} top={top} />}</Tile>;
}
