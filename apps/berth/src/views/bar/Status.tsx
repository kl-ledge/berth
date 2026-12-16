import { useRef, type KeyboardEvent, type MouseEvent } from "react";
import { createPortal } from "react-dom";
import type { Brightness, StatusView } from "../../lib/snapshot";
import { ControlCenter, type ClosedBy } from "./control/ControlCenter";
import { statusButtonLabel } from "./control/labels";
import { volumeLevel } from "./glyphs";
import { BatteryIcon, NetworkIcon, VolumeIcon } from "./icons";
import type { OpenMenuState } from "./useOpenMenu";

/** Room between the bar's bottom edge and the panel, at any scale, from the mockup. */
const PANEL_GAP = 6;
/** The bar's height at 100 %. */
const BAR_HEIGHT = 32;

/** What a {@link Status} needs. */
export interface StatusProps {
  /** The readouts from the snapshot. */
  status: StatusView;
  /** The brightness of this bar's screen. */
  brightness: Brightness;
  /** The bar scale in percent, which places the panel under the bar. */
  pct: number;
  /** The bar's open menu; the control center is one of them. */
  menus: OpenMenuState;
}

/**
 * The status group: one button with the volume, network and battery pictograms (absent
 * hardware has none) that opens the control center, like a menu of the bar (↓ too). The
 * panel is drawn outside the bar's zoom, so its size does not follow the bar scale.
 * @param props - See {@link StatusProps}.
 * @returns The status button and, when open, the control center.
 */
export function Status({ status, brightness, pct, menus }: StatusProps) {
  const { open, show, close, closeForPage } = menus;
  const button = useRef<HTMLButtonElement>(null);
  const panelOpen = open?.menu === "control";

  const toggle = (event: MouseEvent) => {
    if (panelOpen) close();
    // A click from the keyboard (Enter, Space) has no pointer position: detail 0.
    else show("control", event.detail === 0);
  };
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key !== "ArrowDown") return;
    event.preventDefault();
    show("control", true);
  };
  const onClose = (by: ClosedBy) => {
    if (by === "page") closeForPage();
    else close();
    if (by === "escape") button.current?.focus();
  };

  return (
    <div className="berth-bar-status" role="group" aria-label="État du système">
      <button
        ref={button}
        type="button"
        className="bb berth-bar-state"
        aria-label={statusButtonLabel(status)}
        aria-haspopup="dialog"
        aria-expanded={panelOpen}
        onClick={toggle}
        onKeyDown={onKeyDown}
      >
        {status.volume ? <VolumeIcon level={volumeLevel(status.volume)} zoom={pct / 100} /> : null}
        <NetworkIcon network={status.network} zoom={pct / 100} />
        {status.battery ? <BatteryIcon percent={status.battery.percent} charging={status.battery.charging} zoom={pct / 100} /> : null}
      </button>
      {panelOpen
        ? createPortal(
            <ControlCenter
              status={status}
              brightness={brightness}
              top={Math.round((BAR_HEIGHT * pct) / 100) + PANEL_GAP}
              focusFirst={open.focusFirst}
              onClose={onClose}
            />,
            document.body,
          )
        : null}
    </div>
  );
}
