import type { WidgetManifest } from "@berth/widgets";
import type { ReactNode } from "react";
import { intents, type TrayButton } from "../../lib/ipc";
import { barManifestsIn, externalIn, manifestIn } from "../../lib/manifests";
import type { Brightness, MonitorBrightness, Snapshot, TrayIcon } from "../../lib/snapshot";
import { ClockPanel } from "../bar/clock/ClockPanel";
import { ControlCenter } from "../bar/control/ControlCenter";
import { BarEditDrawer } from "../bar/edit/BarEditDrawer";
import { AppMenu } from "../bar/menus/AppMenu";
import { BarWidgetMenu } from "../bar/menus/BarWidgetMenu";
import { BerthMenu } from "../bar/menus/BerthMenu";
import { HelpMenu } from "../bar/menus/HelpMenu";
import { WindowMenu } from "../bar/menus/WindowMenu";
import { send } from "../bar/send";
import { useTrayImages } from "../bar/tray/TrayIcon";
import { TrayList } from "../bar/tray/TrayList";
import { useTrayDrag } from "../bar/tray/useTrayDrag";
import type { PanelOpening } from "./opening";

/** How a drawn panel closes, moves on and says it is final. */
export interface PanelActions {
  /** Closes the panel, dismissed: the foreground goes back to the window in front at the opening. */
  dismiss: () => void;
  /** Closes the panel for a Windows Settings page, which must come forward. */
  page: () => void;
  /** Takes the panel off the screen once a choice is sent that closes it in Rust (`app_action`, `app_activate`). */
  chosen: () => void;
  /** Asks the bar for the menu before (`-1`) or after (`1`): ← and →. */
  walk: (step: 1 | -1) => void;
  /** Says that the panel has its final content, for one that loads it (« Fenêtre »). */
  ready: () => void;
}

/** What the panel window draws for an opening: the panel, or nothing left to show. */
export type Drawn =
  /** The panel, and whether it is final as soon as drawn (else it calls {@link PanelActions.ready}). */
  | { node: ReactNode; instant: boolean }
  /** The opening has nothing to show any more (no application in front, no hidden icon): close it. */
  | { node: null; instant: true };

/** What a screen's brightness is until Rust has read it. */
const READING: Brightness = { kind: "reading" };

/** Nothing to show. */
const GONE: Drawn = { node: null, instant: true };

/**
 * The brightness of one screen in the snapshot's list; a screen not listed yet is being read.
 * @param list - One entry per connected monitor.
 * @param monitor - The monitor of the bar the panel hangs from.
 * @returns That screen's brightness.
 */
function brightnessOf(list: MonitorBrightness[], monitor: string): Brightness {
  return list.find((entry) => entry.monitor === monitor)?.brightness ?? READING;
}

/** What {@link HiddenTray} needs. */
interface HiddenTrayProps {
  /** The hidden icons. */
  icons: TrayIcon[];
  /** Whether the first row takes the focus. */
  focusFirst: boolean;
  /** Closes the list, dismissed. */
  onClose: () => void;
}

/**
 * The list of hidden notification icons in the panel window. A left or double click
 * closes the list before it goes to the icon's application; a right click keeps it, as
 * Rust holds the panel through the application's menu. A row dragged up out of the
 * window, onto the bar above it, is pinned.
 * @param props - See {@link HiddenTrayProps}.
 * @returns The list.
 */
function HiddenTray({ icons, focusFirst, onClose }: HiddenTrayProps) {
  const drag = useTrayDrag({ above: { zone: "bar" } });
  const images = useTrayImages(icons);
  const forward = (key: string, button: TrayButton) => {
    if (button !== "right") onClose();
    send("tray_click", intents.trayClick(key, button));
  };
  return <TrayList icons={icons} images={images} focusFirst={focusFirst} drag={drag} onClose={onClose} forward={forward} />;
}

/**
 * The panel `opening` asks for, drawn from `snapshot`; keyed by the opening's count, so
 * that each opening starts afresh (focus, month on display, lists asked again).
 * @param snapshot - The latest snapshot.
 * @param opening - The opening to draw.
 * @param actions - See {@link PanelActions}.
 * @returns What to draw.
 */
export function panelOf(snapshot: Snapshot, opening: PanelOpening, actions: PanelActions): Drawn {
  const { target, count: key, focusFirst, monitor } = opening;
  const frame = { focusFirst, onClose: actions.dismiss, onSwitch: actions.walk };
  // The Start menu has a name but no menus: no application to act on.
  const app = snapshot.bar.app?.startMenu ? null : snapshot.bar.app;
  switch (target.kind) {
    case "berthMenu":
      return { node: <BerthMenu key={key} update={snapshot.update} monitor={monitor} {...frame} />, instant: true };
    case "appMenu":
      return app ? { node: <AppMenu key={key} name={app.name} onChosen={actions.chosen} {...frame} />, instant: true } : GONE;
    case "windowMenu":
      return app ? { node: <WindowMenu key={key} onChosen={actions.chosen} onReady={actions.ready} {...frame} />, instant: false } : GONE;
    case "help":
      return app ? { node: <HelpMenu key={key} name={app.name} onChosen={actions.chosen} {...frame} />, instant: true } : GONE;
    case "tray": {
      const icons = snapshot.bar.tray.hidden;
      return icons.length > 0
        ? { node: <HiddenTray key={key} icons={icons} focusFirst={focusFirst} onClose={actions.dismiss} />, instant: true }
        : GONE;
    }
    case "control":
      return {
        node: (
          <ControlCenter
            key={key}
            status={snapshot.bar.status}
            brightness={brightnessOf(snapshot.bar.brightness, opening.monitor)}
            focusFirst={focusFirst}
            onClose={(by) => (by === "page" ? actions.page() : actions.dismiss())}
          />
        ),
        instant: true,
      };
    case "clock":
      return { node: <ClockPanel key={key} focusFirst={focusFirst} onClose={actions.dismiss} />, instant: true };
    case "barEdit":
      return {
        node: (
          <BarEditDrawer
            key={key}
            manifests={barManifestsIn(snapshot)}
            chosen={snapshot.settings.barWidgets}
            focusFirst={focusFirst}
            onClose={actions.dismiss}
          />
        ),
        instant: true,
      };
    case "barWidget": {
      const { barWidgets } = snapshot.settings;
      const manifest = manifestIn(snapshot, target.widget);
      if (!barWidgets.includes(target.widget) || manifest?.Bar === undefined || hiddenInBar(manifest, snapshot)) return GONE;
      return {
        node: (
          <BarWidgetMenu
            key={key}
            manifest={manifest}
            external={externalIn(snapshot, target.widget)}
            data={barDataOf(manifest, snapshot)}
            chosen={barWidgets}
            monitor={monitor}
            {...frame}
          />
        ),
        instant: true,
      };
    }
  }
}

/** Whether the widget's bar view has nothing to show now (music with nothing playing). A throwing `select` counts as hidden, as in `shownBarWidgets`. */
function hiddenInBar(manifest: WidgetManifest, snapshot: Snapshot): boolean {
  try {
    return manifest.barHidden?.(manifest.select(snapshot)) === true;
  } catch {
    return true;
  }
}

/** The data the widget's `select` gives from `snapshot`, for its menu; `undefined` when `select` throws. */
function barDataOf(manifest: WidgetManifest, snapshot: Snapshot): unknown {
  try {
    return manifest.select(snapshot);
  } catch {
    return undefined;
  }
}
