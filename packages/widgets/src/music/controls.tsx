import { useContext, type CSSProperties } from "react";
import { WidgetActionsContext, type MediaCommand } from "../actions";

const PATH = {
  play: "M8 5v14l11-7z",
  pause: "M7 5h4v14H7zM13 5h4v14h-4z",
  previous: "M6 5h2v14H6zM20 5v14l-10-7z",
  next: "M16 5h2v14h-2zM4 5v14l10-7z",
};

/** One round transport button; its icon is drawn at a bit under half its size. */
function RoundButton(props: {
  label: string;
  path: string;
  px: number;
  icon: number;
  coral?: boolean;
  disabled: boolean;
  onClick: () => void;
}) {
  const style: CSSProperties = { width: props.px, height: props.px };
  if (props.coral) Object.assign(style, { background: "var(--at-coral)", color: "var(--at-coral-ink)" });
  return (
    <button
      type="button"
      className="berth-round"
      aria-label={props.label}
      title={props.label}
      disabled={props.disabled}
      style={style}
      onClick={props.onClick}
    >
      <svg aria-hidden="true" width={props.icon} height={props.icon} viewBox="0 0 24 24" fill="currentColor">
        <path d={props.path} />
      </svg>
    </button>
  );
}

/** Size of the buttons and of their icons, in logical pixels. */
export interface ButtonSize {
  px: number;
  icon: number;
}

/**
 * The coral play/pause button: « Lecture » while paused, « Pause » while playing.
 * @param props - Whether playback runs, whether there is a session at all, and the button size.
 */
export function PlayButton(props: { playing: boolean; enabled: boolean } & ButtonSize) {
  const { mediaCommand } = useContext(WidgetActionsContext);
  return (
    <RoundButton
      label={props.playing ? "Pause" : "Lecture"}
      path={props.playing ? PATH.pause : PATH.play}
      px={props.px}
      icon={props.icon}
      coral
      disabled={!props.enabled}
      onClick={() => mediaCommand("playPause")}
    />
  );
}

/**
 * Previous, play/pause and next, side by side.
 * @param props - As {@link PlayButton}.
 */
export function Transport(props: { playing: boolean; enabled: boolean } & ButtonSize) {
  const { mediaCommand } = useContext(WidgetActionsContext);
  const skip = (label: string, path: string, action: MediaCommand) => (
    <RoundButton
      label={label}
      path={path}
      px={props.px}
      icon={props.icon}
      disabled={!props.enabled}
      onClick={() => mediaCommand(action)}
    />
  );
  return (
    <div style={{ display: "flex", gap: 6, alignItems: "center" }}>
      {skip("Piste précédente", PATH.previous, "previous")}
      <PlayButton {...props} />
      {skip("Piste suivante", PATH.next, "next")}
    </div>
  );
}
