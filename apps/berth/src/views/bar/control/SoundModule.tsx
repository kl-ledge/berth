import { useId, useRef, useState, type KeyboardEvent } from "react";
import { intents } from "../../../lib/ipc";
import type { OutputView, StatusView } from "../../../lib/snapshot";
import { volumeLevel } from "../glyphs";
import { VolumeIcon } from "../icons";
import { send } from "../send";
import { Glyph } from "./Chip";
import type { ClosedBy } from "./ControlCenter";
import { ThickSlider } from "./ThickSlider";

/** Rows of the output list shown before it scrolls, and their height, from the mockup. */
const VISIBLE_ROWS = 5;
const ROW_HEIGHT = 28;

/** The mixer and speaker pictograms of the two links, from the mockup. */
const MIXER = "M5 4v6M5 14v6M12 4v2M12 10v10M19 4v9M19 17v3M3 12h4M10 8h4M17 15h4";
const SPEAKER = "M4 10v4h4l5 4V6l-5 4zM17 9a4 4 0 010 6M19.5 6.5a8 8 0 010 11";

/** What a {@link SoundModule} needs. */
export interface SoundModuleProps {
  /** The readouts from the snapshot. */
  status: StatusView;
  /** Closes the panel; a Settings page opened from here closes it with `"page"`. */
  onClose: (by: ClosedBy) => void;
}

/** The option that takes the Tab stop of the list: the current output, else the first. */
function tabStop(outputs: OutputView[]): string | undefined {
  return (outputs.find((output) => output.current) ?? outputs[0])?.id;
}

/**
 * The Son module: its title, the current output (a button that unfolds the list of
 * outputs), the volume slider and the two links to Windows' mixer and sound Settings,
 * always shown. The list is a listbox that follows the snapshot: only the output Windows
 * reports as the default is selected. Without any output the slider is disabled.
 * @param props - See {@link SoundModuleProps}.
 * @returns The module.
 */
export function SoundModule({ status, onClose }: SoundModuleProps) {
  const [listOpen, setListOpen] = useState(false);
  const toggle = useRef<HTMLButtonElement>(null);
  const titleId = useId();
  const listId = useId();
  const { outputs, volume } = status;
  const current = outputs.find((output) => output.current);
  const name = current?.name ?? "Aucune sortie";
  // The last output gone folds the list for good: one coming back must not reopen it.
  if (listOpen && outputs.length === 0) setListOpen(false);
  const expanded = listOpen && outputs.length > 0;
  const stop = tabStop(outputs);

  const fold = () => {
    setListOpen(false);
    toggle.current?.focus();
  };
  const choose = (output: OutputView) => {
    send("set_audio_output", intents.setAudioOutput(output.id));
    fold();
  };
  const openPage = (page: "volumeMixer" | "sound") => () => {
    send("open_system_page", intents.openSystemPage(page));
    onClose("page");
  };
  const onListKey = (event: KeyboardEvent<HTMLDivElement>) => {
    const options = Array.from(event.currentTarget.querySelectorAll<HTMLElement>('[role="option"]'));
    const at = options.indexOf(document.activeElement as HTMLElement);
    let next: HTMLElement | undefined;
    if (event.key === "ArrowDown") next = options[Math.min(at + 1, options.length - 1)];
    else if (event.key === "ArrowUp") next = options[Math.max(at - 1, 0)];
    else if (event.key === "Home") next = options[0];
    else if (event.key === "End") next = options.at(-1);
    else if (event.key === "Escape") {
      // Escape folds the list alone; the panel stays open.
      event.stopPropagation();
      fold();
    } else return;
    event.preventDefault();
    next?.focus();
  };

  return (
    <div className="berth-cc-module berth-cc-sound">
      <div className="berth-cc-head">
        <span id={titleId} className="berth-cc-title">
          Son
        </span>
        <button
          ref={toggle}
          type="button"
          className="berth-cc-output"
          aria-label={`Sortie audio : ${name}`}
          aria-expanded={expanded}
          aria-controls={expanded ? listId : undefined}
          disabled={outputs.length === 0}
          onClick={() => setListOpen(!expanded)}
        >
          <span className="berth-cc-output-name">{name}</span>
          <svg
            aria-hidden="true"
            width="10"
            height="10"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2.4"
            strokeLinecap="round"
            strokeLinejoin="round"
          >
            <path d="M6 9l6 6 6-6" />
          </svg>
        </button>
      </div>
      <ThickSlider
        labelId={titleId}
        value={volume?.percent ?? 0}
        disabled={volume === null || outputs.length === 0}
        icon={<VolumeIcon level={volume ? volumeLevel(volume) : "silent"} />}
        onInput={(percent) => send("set_volume", intents.setVolume(percent))}
      />
      {expanded ? (
        <div
          id={listId}
          role="listbox"
          aria-label="Sorties audio"
          className={outputs.length > VISIBLE_ROWS ? "berth-cc-outputs berth-cc-outputs-scroll" : "berth-cc-outputs"}
          style={{ maxHeight: VISIBLE_ROWS * ROW_HEIGHT }}
          onKeyDown={onListKey}
        >
          {outputs.map((output) => (
            <div
              key={output.id}
              role="option"
              aria-selected={output.current}
              tabIndex={output.id === stop ? 0 : -1}
              className="berth-cc-option"
              onClick={() => choose(output)}
              onKeyDown={(event) => {
                if (event.key !== "Enter" && event.key !== " ") return;
                event.preventDefault();
                choose(output);
              }}
            >
              <span className="berth-cc-option-name">{output.name}</span>
              <span className="berth-mi-dot" aria-hidden="true" data-current={output.current} />
            </div>
          ))}
        </div>
      ) : null}
      <div className="berth-cc-links">
        <button type="button" className="berth-cc-link" onClick={openPage("volumeMixer")}>
          <Glyph d={MIXER} />
          <span>Mélangeur de volume</span>
        </button>
        <button type="button" className="berth-cc-link" onClick={openPage("sound")}>
          <Glyph d={SPEAKER} />
          <span>Paramètres du son</span>
        </button>
      </div>
    </div>
  );
}
