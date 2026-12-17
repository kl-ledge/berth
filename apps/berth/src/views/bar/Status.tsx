import type { KeyboardEvent, MouseEvent } from "react";
import type { StatusView } from "../../lib/snapshot";
import { PANEL_WIDTH } from "./control/ControlCenter";
import { statusButtonLabel } from "./control/labels";
import { volumeLevel } from "./glyphs";
import { BatteryIcon, NetworkIcon, VolumeIcon } from "./icons";
import type { BarPanelState } from "./useBarPanel";
import { useStatusHover } from "./useStatusHover";

/** The control center's room from the bar's right edge, from the mockup. */
const EDGE = 8;

/** What a {@link Status} needs. */
export interface StatusProps {
  /** The readouts from the snapshot. */
  status: StatusView;
  /** The bar scale in percent, for the pictograms' pixels. */
  pct: number;
  /** The bar's panel; the control center is one of them. */
  panel: BarPanelState;
}

/**
 * The status group: one button with the volume, network and battery pictograms (absent
 * hardware has none) that opens the control center in the panel window, 8 px from the
 * bar's right edge, like a menu of the bar (↓ too). The pointer resting on a pictogram
 * opens a bubble with its value under it ({@link useStatusHover}); a press closes it.
 * @param props - See {@link StatusProps}.
 * @returns The status button.
 */
export function Status({ status, pct, panel }: StatusProps) {
  const anchorX = () => window.innerWidth - EDGE - PANEL_WIDTH;
  const toggle = (event: MouseEvent) => {
    // A click from the keyboard (Enter, Space) has no pointer position: detail 0.
    panel.toggle({ kind: "control" }, anchorX(), event.detail === 0);
  };
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key !== "ArrowDown") return;
    event.preventDefault();
    panel.show({ kind: "control" }, anchorX(), true);
  };

  const hover = useStatusHover();

  return (
    <div className="berth-bar-status" role="group" aria-label="État du système" {...hover}>
      <button
        type="button"
        className="bb berth-bar-state"
        aria-label={statusButtonLabel(status)}
        aria-haspopup="dialog"
        aria-expanded={panel.open?.kind === "control"}
        onClick={toggle}
        onKeyDown={onKeyDown}
      >
        {status.volume ? (
          <span data-status-item="volume">
            <VolumeIcon level={volumeLevel(status.volume)} zoom={pct / 100} />
          </span>
        ) : null}
        <span data-status-item="network">
          <NetworkIcon network={status.network} zoom={pct / 100} />
        </span>
        {status.battery ? (
          <span data-status-item="battery">
            <BatteryIcon percent={status.battery.percent} charging={status.battery.charging} zoom={pct / 100} />
          </span>
        ) : null}
      </button>
    </div>
  );
}
