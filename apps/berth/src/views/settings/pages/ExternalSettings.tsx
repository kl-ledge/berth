import { createContext, useContext, useEffect, useId, useRef, useState } from "react";
import { intents } from "../../../lib/ipc";
import type { ExternalLive, ExternalSetting, ExternalWidget } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
import { Range } from "../controls/Range";
import { Segments } from "../controls/Segments";
import { Switch } from "../controls/Switch";
import { send } from "./send";
import { InfoRow, ListRow } from "./widget/LiveRows";
import { PlaceRow } from "./widget/PlaceRow";
import { AccountRow, SecretRow, UntilClosed } from "./widget/SecretRows";

/** The lists and lines that the program of the widget whose page is open gives, `null` before any. */
export const LiveContext = createContext<ExternalLive | null>(null);

/** Typing pause after which a text, a number or a date is sent. */
const TYPING_MS = 400;
/** The most characters the core takes in a text, counted as code points (`maxLength` would count UTF-16 units). */
const MAX_TEXT = 500;

/** The most options drawn as segments; more make a list. */
const MAX_SEGMENTS = 3;

type Typed = Extract<ExternalSetting, { type: "text" | "number" | "date" }>;

/** What `text` means for `setting`; `undefined` while it means nothing yet (an emptied number or date). */
function parse(setting: Typed, text: string): string | number | undefined {
  if (setting.type === "text") return text;
  if (text === "") return undefined;
  return setting.type === "number" ? Number(text) : text;
}

/** A setting's label, and its help under it, whose id is the control's id and `-help`. */
function Label({ id, setting }: { id: string; setting: ExternalSetting }) {
  return (
    <div>
      <label htmlFor={id}>{setting.label}</label>
      {setting.help && (
        <span id={`${id}-help`} className="berth-row-desc">
          {setting.help}
        </span>
      )}
    </div>
  );
}

/**
 * A typed setting: sent 400 ms after the last key, or when left. What is typed stays while
 * the field has the focus, whatever snapshot arrives; left, a refused value gives way to
 * the last good one.
 */
function TypedRow({ widget, setting, value }: { widget: string; setting: Typed; value: unknown }) {
  const id = useId();
  const saved = String(value);
  const [draft, setDraft] = useState<string | null>(null);
  const focused = useRef(false);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const waiting = useRef<() => void>(undefined);
  /** Whether the last typed value was accepted. */
  const accepted = useRef(Promise.resolve(true));

  const flush = () => {
    clearTimeout(timer.current);
    waiting.current?.();
    waiting.current = undefined;
  };

  useEffect(() => {
    if (!focused.current) setDraft(null);
  }, [saved]);
  // A value still waiting when the page closes is sent, not lost.
  useEffect(() => flush, []);

  const type = (text: string) => {
    setDraft(text);
    clearTimeout(timer.current);
    waiting.current = () => {
      const next = parse(setting, text);
      if (next === undefined) {
        accepted.current = Promise.resolve(false);
        return;
      }
      accepted.current = intents.setExternal(widget, setting.id, next).then(
        () => true,
        (error: unknown) => {
          console.error("external_set failed", error);
          return false;
        },
      );
    };
    timer.current = setTimeout(flush, TYPING_MS);
  };

  const leave = () => {
    focused.current = false;
    flush();
    void accepted.current.then((ok) => {
      if (!ok && !focused.current) setDraft(null);
    });
  };

  const bounds = setting.type === "number" ? { min: setting.min, max: setting.max, step: setting.step } : {};
  const unit = setting.type === "number" ? setting.unit : undefined;
  const describers = [setting.help && `${id}-help`, unit && `${id}-unit`].filter(Boolean).join(" ");
  const input = (
    <input
      id={id}
      aria-describedby={describers || undefined}
      className="berth-field"
      type={setting.type}
      autoComplete="off"
      spellCheck={false}
      {...bounds}
      value={draft ?? saved}
      onFocus={() => (focused.current = true)}
      onChange={(event) => {
        const text = event.target.value;
        type(setting.type === "text" ? [...text].slice(0, MAX_TEXT).join("") : text);
      }}
      onBlur={leave}
      onKeyDown={(event) => event.key === "Enter" && flush()}
    />
  );
  return (
    <div className="berth-row berth-city">
      <Label id={id} setting={setting} />
      {unit ? (
        <div className="berth-field-unit">
          {input}
          <span id={`${id}-unit`}>{unit}</span>
        </div>
      ) : (
        input
      )}
    </div>
  );
}

/** The control of one setting, by its type. */
function SettingRow({ widget: { id: widget, values, given, allowed }, setting }: { widget: ExternalWidget; setting: ExternalSetting }) {
  const id = useId();
  const live = useContext(LiveContext);
  const value = values[setting.id];
  const set = (next: unknown) => send("external_set", intents.setExternal(widget, setting.id, next));
  switch (setting.type) {
    case "toggle":
      return <Switch label={setting.label} description={setting.help} checked={value === true} onChange={set} />;
    case "choice":
      if (setting.optionsFrom !== undefined) return <ListRow setting={setting} value={value} live={live} onChange={set} />;
      if (setting.options.length > 1 && setting.options.length <= MAX_SEGMENTS)
        return <Segments label={setting.label} description={setting.help} options={setting.options} value={String(value)} onChange={set} />;
      return (
        <div className="berth-row berth-city">
          <Label id={id} setting={setting} />
          <select
            id={id}
            aria-describedby={setting.help ? `${id}-help` : undefined}
            className="berth-field"
            value={String(value)}
            onChange={(event) => set(event.target.value)}
          >
            {setting.options.map((option) => (
              <option key={option.value} value={option.value}>
                {option.label}
              </option>
            ))}
          </select>
        </div>
      );
    case "number":
      if (setting.slider && setting.min !== undefined && setting.max !== undefined) {
        const { label, help, min, max, step = 1, unit = "" } = setting;
        return <Range label={label} description={help} value={Number(value)} min={min} max={max} step={step} unit={unit} onCommit={set} />;
      }
      return <TypedRow widget={widget} setting={setting} value={value} />;
    case "place":
      return <PlaceRow setting={setting} value={value} given={given[setting.id]} allowed={allowed} onChange={set} />;
    case "info":
      return <InfoRow setting={setting} live={live} />;
    case "secret":
      return (
        <UntilClosed>
          <SecretRow widget={widget} setting={setting} kept={value === true} allowed={allowed} />
        </UntilClosed>
      );
    case "account":
      return (
        <UntilClosed>
          <AccountRow widget={widget} setting={setting} signed={value === true} allowed={allowed} live={live} />
        </UntilClosed>
      );
    default:
      return <TypedRow widget={widget} setting={setting} value={value} />;
  }
}

/**
 * The settings of an installed widget, drawn from what it declares, without those hidden now;
 * its note is under them.
 * @param props - The `widget`, and `target` when a jump asked for these settings (their card is the one lit).
 */
export function ExternalSettings({ widget, target = false }: { widget: ExternalWidget; target?: boolean }) {
  const shown = widget.settings.filter((setting) => !widget.hidden.includes(setting.id));
  return (
    <>
      <Group target={target}>
        {shown.length === 0 && <NothingToSet />}
        {shown.map((setting) => (
          <SettingRow key={`${widget.id}:${setting.id}`} widget={widget} setting={setting} />
        ))}
      </Group>
      {widget.note && <p className="berth-caption">{widget.note}</p>}
    </>
  );
}

/** What stands for the settings of a widget that has none. */
export function NothingToSet() {
  return (
    <div className="berth-row">
      <p className="berth-caption">Ce widget n’a rien à régler.</p>
    </div>
  );
}
