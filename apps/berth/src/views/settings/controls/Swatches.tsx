import { useEffect, useRef, type CSSProperties, type KeyboardEvent } from "react";
import { intents } from "../../../lib/ipc";
import type { AccentChoice } from "../../../lib/snapshot";
import { send } from "../pages/send";

/** The swatches in order: the choice, its French name, and the colour it shows (the light pair's accent). */
const CHOICES: readonly { choice: AccentChoice; label: string; color: string }[] = [
  { choice: "coral", label: "Corail", color: "#d6543d" },
  { choice: "amber", label: "Ambre", color: "#b36109" },
  { choice: "sage", label: "Sauge", color: "#4f7d4a" },
  { choice: "lagoon", label: "Lagon", color: "#1f7a80" },
  { choice: "blue", label: "Bleu", color: "#2f63c8" },
  { choice: "lavender", label: "Lavande", color: "#7350c4" },
  { choice: "rose", label: "Rose", color: "#c2416f" },
  { choice: "graphite", label: "Graphite", color: "#5b5650" },
  { choice: "windows", label: "Windows", color: "#0078d4" },
  { choice: "custom", label: "Personnalisée", color: "" },
];

/** What {@link Swatches} shows and sends. */
export interface SwatchesProps {
  /** The accent of the snapshot. */
  accent: AccentChoice;
  /** The free colour of the snapshot, shown by the last swatch, as `#rrggbb`. */
  custom: string;
  /** Windows' accent, which the Windows swatch shows whatever the choice; a Windows blue when Windows gave none. */
  windows?: string | undefined;
}

/**
 * The accent colour picker: a radio group of round swatches, the current one ringed. Arrow keys
 * move between them and Space selects; the last one, « Personnalisée », shows the free colour
 * and wraps a visually hidden colour input whose change sends the colour, then selects it.
 * @param props - See {@link SwatchesProps}.
 */
export function Swatches({ accent, custom, windows }: SwatchesProps) {
  const group = useRef<HTMLDivElement>(null);
  const picker = useRef<HTMLInputElement>(null);

  // The native `change` fires when the picker commits a colour, not on each step of its drag.
  useEffect(() => {
    const input = picker.current;
    if (!input) return;
    const commit = () => {
      send(
        "set_accent_custom",
        intents.setAccentCustom(input.value).then(() => intents.setAccent("custom")),
      );
    };
    input.addEventListener("change", commit);
    return () => input.removeEventListener("change", commit);
  }, []);

  // A colour changed elsewhere (the snapshot is the truth) shows in the picker when it opens.
  useEffect(() => {
    if (picker.current) picker.current.value = custom;
  }, [custom]);

  const radios = () => Array.from(group.current?.querySelectorAll<HTMLElement>('[role="radio"]') ?? []);

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const current = (event.target as HTMLElement).closest<HTMLElement>('[role="radio"]');
    if (!current) return;
    const all = radios();
    const at = all.indexOf(current);
    if (event.key === "ArrowRight" || event.key === "ArrowDown") {
      event.preventDefault();
      all[(at + 1) % all.length]?.focus();
    } else if (event.key === "ArrowLeft" || event.key === "ArrowUp") {
      event.preventDefault();
      all[(at - 1 + all.length) % all.length]?.focus();
    } else if (event.key === " ") {
      event.preventDefault();
      const choice = CHOICES[at]?.choice;
      if (choice && choice !== accent) send("set_accent", intents.setAccent(choice));
    }
  };

  return (
    <div ref={group} className="berth-swatches" role="radiogroup" aria-label="Couleur d'accent" onKeyDown={onKeyDown}>
      {CHOICES.map(({ choice, label, color }) => {
        const checked = accent === choice;
        const shown = choice === "custom" ? custom : choice === "windows" ? (windows ?? color) : color;
        const common = {
          role: "radio",
          "aria-checked": checked,
          "aria-label": label,
          title: label,
          tabIndex: checked ? 0 : -1,
          className: "berth-swatch",
          style: { "--swatch": shown } as CSSProperties,
        } as const;
        if (choice === "custom") {
          return (
            <div key={choice} {...common} data-custom="">
              <input ref={picker} type="color" tabIndex={-1} aria-hidden="true" defaultValue={custom} />
            </div>
          );
        }
        return <button key={choice} type="button" {...common} onClick={() => !checked && send("set_accent", intents.setAccent(choice))} />;
      })}
    </div>
  );
}
