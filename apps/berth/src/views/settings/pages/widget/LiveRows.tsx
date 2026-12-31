import { useId } from "react";
import type { ExternalLive, ExternalSetting } from "../../../../lib/snapshot";

type Choice = Extract<ExternalSetting, { type: "choice" }>;
type Info = Extract<ExternalSetting, { type: "info" }>;

/** What precedes the program's own values in the list, so that none is taken for « none ». */
const OPTION = "option:";

/**
 * A choice among the list a widget's program gives. It waits, disabled, for the list; a kept
 * choice stays when the list does not have it, and can always be taken back.
 * @param props - The `setting`, its `value` (`null` for none), the program's `live` lists, `null` before any, and `onChange`.
 */
export function ListRow(props: { setting: Choice; value: unknown; live: ExternalLive | null; onChange: (value: string | null) => void }) {
  const { setting, value, live, onChange } = props;
  const id = useId();
  const options = live?.options[setting.optionsFrom ?? ""];
  const kept = typeof value === "string" ? value : undefined;
  const lost = kept !== undefined && !options?.some((option) => option.value === kept);
  const nothing = kept === undefined && !options?.length;
  const none = !nothing ? "Aucun choix" : options === undefined ? "En attente du programme…" : "Rien à choisir pour le moment";
  return (
    <div className="berth-row berth-city">
      <div>
        <label htmlFor={id}>{setting.label}</label>
        {setting.help && (
          <span id={`${id}-help`} className="berth-row-desc">
            {setting.help}
          </span>
        )}
      </div>
      <select
        id={id}
        aria-describedby={setting.help ? `${id}-help` : undefined}
        className="berth-field"
        disabled={nothing}
        value={nothing || kept === undefined ? "none" : OPTION + kept}
        onChange={({ target }) => onChange(target.value === "none" ? null : target.value.slice(OPTION.length))}
      >
        <option value="none">{none}</option>
        {lost && <option value={OPTION + kept}>{options ? "Choix absent de la liste" : "Choix gardé, en attente du programme"}</option>}
        {options?.map((option) => (
          <option key={option.value} value={OPTION + option.value}>
            {option.label}
          </option>
        ))}
      </select>
    </div>
  );
}

/**
 * A line of a widget's program, told as the program's: it could write « Vérifié par Berth ».
 * @param props - The `setting`, and the program's `live` lines, `null` before any.
 */
export function InfoRow({ setting, live }: { setting: Info; live: ExternalLive | null }) {
  const id = useId();
  const line = live?.info[setting.from];
  return (
    <div className="berth-row berth-city" role="group" aria-labelledby={id}>
      <div>
        <span id={id} className="berth-row-label">
          {setting.label}
        </span>
        {setting.help && <span className="berth-row-desc">{setting.help}</span>}
      </div>
      {line ? (
        <p className="berth-live">
          Le programme dit : <bdi data-tone={line.tone}>{line.text}</bdi>
        </p>
      ) : (
        <p className="berth-live">Rien pour le moment.</p>
      )}
    </div>
  );
}
