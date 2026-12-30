import type { MenuAction, MenuChoice, MenuEntry, MenuIntent, MenuToggle } from "@berth/widgets";
import { useState } from "react";
import { MenuSwitch } from "./MenuSwitch";
import { MENU_COMMANDS, runMenuIntent } from "./ownEntries";
import { close, send } from "./rows";

/** Sends `run` without waiting; a refusal is logged under its command's name. */
function sendIntent(run: MenuIntent): void {
  send(MENU_COMMANDS[run.intent], runMenuIntent(run));
}

/** A row that acts once and closes; a settings page opens first, the menu closes once it has. */
function ActionRow({ entry }: { entry: MenuAction }) {
  const act = () => {
    if (entry.disabled) return;
    if (entry.run.intent === "openSettings") {
      // The settings window takes the foreground while the menu still holds it (see BerthMenu).
      send(MENU_COMMANDS.openSettings, runMenuIntent(entry.run).finally(close));
      return;
    }
    sendIntent(entry.run);
    close();
  };
  return (
    <button type="button" className="berth-mi" role="menuitem" tabIndex={-1} aria-disabled={entry.disabled === true} onClick={act}>
      <span>{entry.label}</span>
      {entry.hint !== undefined && <span className="berth-mi-hint">{entry.hint}</span>}
    </button>
  );
}

/** A row with a switch; the menu stays open and the snapshot brings the new state. */
function ToggleRow({ entry }: { entry: MenuToggle }) {
  return (
    <button type="button" className="berth-mi" role="menuitemcheckbox" aria-checked={entry.on} tabIndex={-1} onClick={() => sendIntent(entry.run)}>
      <span>{entry.label}</span>
      <MenuSwitch on={entry.on} />
    </button>
  );
}

/** A row with a segment of choices; its stop roves with the focus, the menu stays open. */
function ChoiceRow({ entry }: { entry: MenuChoice }) {
  const [roving, setRoving] = useState(entry.options.some((option) => option.value === entry.value) ? entry.value : entry.options[0]?.value);
  return (
    <div className="berth-mi berth-choice" role="none">
      <span aria-hidden="true">{entry.label}</span>
      <div className="berth-seg berth-seg-choice" role="group" aria-label={entry.label}>
        {entry.options.map((option) => (
          <button
            key={option.value}
            type="button"
            role="menuitemradio"
            aria-checked={option.value === entry.value}
            tabIndex={option.value === roving ? 0 : -1}
            onFocus={() => setRoving(option.value)}
            onClick={() => {
              if (option.value !== entry.value) sendIntent(option.run);
            }}
          >
            {option.label}
          </button>
        ))}
      </div>
    </div>
  );
}

/**
 * A widget's own section of the tile menu, washed with the accent: its actions (they close the
 * menu), its switches and its choices (the menu stays). Nothing is drawn without entries.
 * @param props - `entries`, from `ownEntries`.
 * @returns The section, or nothing.
 */
export function OwnSection({ entries }: { entries: readonly MenuEntry[] }) {
  if (entries.length === 0) return null;
  return (
    <div className="berth-own" role="none">
      {entries.map((entry, row) => {
        // By place: an external widget may give two settings the same label.
        switch (entry.type) {
          case "action":
            return <ActionRow key={row} entry={entry} />;
          case "toggle":
            return <ToggleRow key={row} entry={entry} />;
          case "choice":
            return <ChoiceRow key={row} entry={entry} />;
        }
      })}
    </div>
  );
}
