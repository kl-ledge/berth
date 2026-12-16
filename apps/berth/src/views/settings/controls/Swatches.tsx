import { useRef, type CSSProperties, type KeyboardEvent } from "react";
import { useWornTheme } from "../../../lib/accent";
import { intents } from "../../../lib/ipc";
import type { AccentChoice, SystemAccent } from "../../../lib/snapshot";
import { send } from "../pages/send";

/** The swatches in order: the choice, its French name, and the colour it shows in each theme (the pairs of the Rust palette, accent.rs). */
const CHOICES: readonly { choice: AccentChoice; label: string; color: string; dark: string }[] = [
  { choice: "coral", label: "Corail", color: "#d6543d", dark: "#f27a63" },
  { choice: "amber", label: "Ambre", color: "#b36109", dark: "#f0a43a" },
  { choice: "sage", label: "Sauge", color: "#4f7d4a", dark: "#8cc084" },
  { choice: "blue", label: "Bleu", color: "#2f63c8", dark: "#7aa2f7" },
  { choice: "lavender", label: "Lavande", color: "#7350c4", dark: "#b49cf2" },
  { choice: "windows", label: "Windows", color: "#0078d4", dark: "#0078d4" },
  { choice: "custom", label: "Personnalisée", color: "", dark: "" },
];

/** What {@link Swatches} shows and sends. */
export interface SwatchesProps {
  /** The accent of the snapshot. */
  accent: AccentChoice;
  /** The free colour of the snapshot, shown by the last swatch, as `#rrggbb`. */
  custom: string;
  /** Windows' accent in both themes, which the Windows swatch shows whatever the choice; a Windows blue when Windows gave none. */
  windows?: SystemAccent | undefined;
}

/**
 * The accent choice: a radio group of round swatches, five presets, Windows and « Personnalisée »,
 * the current one ringed, each in the colour of the theme the window wears. Arrow keys move
 * between them and Space selects; the last one shows the free colour and selects it, which the
 * picker under the row edits.
 * @param props - See {@link SwatchesProps}.
 */
export function Swatches({ accent, custom, windows }: SwatchesProps) {
  const group = useRef<HTMLDivElement>(null);
  const worn = useWornTheme();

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
      {CHOICES.map(({ choice, label, color, dark }) => {
        const checked = accent === choice;
        const shown = choice === "custom" ? custom : choice === "windows" ? (windows?.[worn] ?? color) : worn === "dark" ? dark : color;
        return (
          <button
            key={choice}
            type="button"
            role="radio"
            aria-checked={checked}
            aria-label={label}
            title={label}
            tabIndex={checked ? 0 : -1}
            className="berth-swatch"
            style={{ "--swatch": shown } as CSSProperties}
            onClick={() => !checked && send("set_accent", intents.setAccent(choice))}
          />
        );
      })}
    </div>
  );
}
