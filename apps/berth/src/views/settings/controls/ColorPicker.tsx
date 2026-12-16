import { useEffect, useId, useRef, useState, type CSSProperties, type KeyboardEvent, type PointerEvent } from "react";
import { intents } from "../../../lib/ipc";
import { send } from "../pages/send";
import { AccentPreview } from "./AccentPreview";
import { HEX_CODE, hexToHsv, hsvToHex, type Hsv } from "./hsv";

/** What a {@link ColorPicker} shows and sends. */
export interface ColorPickerProps {
  /** The free colour of the snapshot, as `#rrggbb`. */
  value: string;
  /** Whether the free colour is the accent now. */
  selected: boolean;
}

/** The French message under a code the field does not take. */
const BAD_CODE = "Format attendu : # et six chiffres hexadécimaux, par exemple #d6543d.";

const clamp = (n: number, min: number, max: number) => Math.min(max, Math.max(min, n));

/** The keyboard step: 1 % of the range, 10 % with Shift. */
const step = (event: KeyboardEvent, range: number) => ((event.shiftKey ? 10 : 1) * range) / 100;

/**
 * The free accent colour, on the page: a saturation and lightness area, a hue strip, a
 * `#rrggbb` field and a preview that wears the colour being picked. A drag, the arrow keys
 * (1 %, Shift 10 %) or typing only change the picker and its preview; the colour is committed
 * once, when the pointer is released, on Enter, or when the control loses focus after a change:
 * `set_accent_custom`, then `set_accent` « custom ». No native colour dialog.
 * @param props - See {@link ColorPickerProps}.
 */
export function ColorPicker({ value, selected }: ColorPickerProps) {
  const errorId = useId();
  const [hsv, setHsv] = useState<Hsv>(() => hexToHsv(value));
  const [pending, setPending] = useState<string | undefined>(undefined);
  const [text, setText] = useState(value);
  const [bad, setBad] = useState(false);
  const latest = useRef<string | undefined>(undefined);
  const dirty = useRef(false);
  const hue = useRef(hsv.h);
  hue.current = hsv.h;
  const release = useRef<(() => void) | undefined>(undefined);

  // The snapshot is the truth: a colour stored elsewhere, or the one just committed, replaces the pick.
  useEffect(() => {
    if (release.current) return;
    setHsv(hexToHsv(value, hue.current));
    setText(value);
    setPending(undefined);
    setBad(false);
    latest.current = undefined;
    dirty.current = false;
  }, [value]);

  // A drag still running when the page closes stops listening.
  useEffect(() => () => release.current?.(), []);

  /** Shows `hex` in the picker and its preview, without sending anything. */
  const preview = (hex: string) => {
    latest.current = hex;
    dirty.current = true;
    setPending(hex);
  };

  const pick = (next: Hsv) => {
    setHsv(next);
    const hex = hsvToHex(next);
    setText(hex);
    setBad(false);
    preview(hex);
  };

  const commit = () => {
    const hex = latest.current;
    if (!dirty.current || hex === undefined) return;
    dirty.current = false;
    if (selected && hex === value) {
      setPending(undefined);
      return;
    }
    send(
      "set_accent_custom",
      intents.setAccentCustom(hex).then(() => intents.setAccent("custom")),
    );
  };

  /** Follows the pointer from a press on `target` until it is released, anywhere, then commits. */
  const drag = (event: PointerEvent<HTMLElement>, at: (x: number, y: number) => Hsv) => {
    if (event.button !== 0) return;
    event.preventDefault();
    const target = event.currentTarget;
    target.focus();
    const box = target.getBoundingClientRect();
    const follow = (x: number, y: number) =>
      pick(at(box.width > 0 ? clamp((x - box.left) / box.width, 0, 1) : 0, box.height > 0 ? clamp((y - box.top) / box.height, 0, 1) : 0));
    const move = (e: globalThis.PointerEvent) => follow(e.clientX, e.clientY);
    const end = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", end);
      window.removeEventListener("pointercancel", end);
      release.current = undefined;
      commit();
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", end);
    window.addEventListener("pointercancel", end);
    release.current = end;
    follow(event.clientX, event.clientY);
  };

  const onAreaKey = (event: KeyboardEvent<HTMLDivElement>) => {
    const by = step(event, 100);
    const moves: Record<string, Partial<Hsv>> = {
      ArrowLeft: { s: hsv.s - by },
      ArrowRight: { s: hsv.s + by },
      ArrowDown: { v: hsv.v - by },
      ArrowUp: { v: hsv.v + by },
    };
    const move = moves[event.key];
    if (move) {
      event.preventDefault();
      const next = { ...hsv, ...move };
      pick({ ...next, s: clamp(next.s, 0, 100), v: clamp(next.v, 0, 100) });
    } else if (event.key === "Enter") commit();
  };

  const onHueKey = (event: KeyboardEvent<HTMLDivElement>) => {
    const by = step(event, 360);
    const sign = { ArrowLeft: -1, ArrowDown: -1, ArrowRight: 1, ArrowUp: 1 }[event.key];
    if (sign) {
      event.preventDefault();
      pick({ ...hsv, h: clamp(hsv.h + sign * by, 0, 360) });
    } else if (event.key === "Enter") commit();
  };

  const onText = (next: string) => {
    setText(next);
    if (!HEX_CODE.test(next)) return;
    const hex = next.toLowerCase();
    setHsv(hexToHsv(hex, hsv.h));
    preview(hex);
  };

  const onTextDone = () => {
    const ok = HEX_CODE.test(text);
    setBad(!ok);
    if (ok) commit();
  };

  const s = Math.round(hsv.s);
  const v = Math.round(hsv.v);
  const h = Math.round(hsv.h);
  const shown = pending ?? value;
  const thumbs = { "--h": hsv.h, "--s": `${hsv.s}%`, "--v": `${hsv.v}%`, "--hue-at": `${(hsv.h / 360) * 100}%`, "--pick": shown } as CSSProperties;
  return (
    <div className="berth-picker" style={thumbs}>
      <div className="berth-picker-pads">
        <div
          className="berth-picker-area"
          role="slider"
          tabIndex={0}
          aria-label="Saturation et luminosité"
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={s}
          aria-valuetext={`Saturation ${s} %, luminosité ${v} %`}
          onPointerDown={(event) => drag(event, (x, y) => ({ h: hsv.h, s: x * 100, v: (1 - y) * 100 }))}
          onKeyDown={onAreaKey}
          onBlur={commit}
        >
          <span className="berth-picker-thumb" />
        </div>
        <div
          className="berth-picker-hue"
          role="slider"
          tabIndex={0}
          aria-label="Teinte"
          aria-orientation="horizontal"
          aria-valuemin={0}
          aria-valuemax={360}
          aria-valuenow={h}
          aria-valuetext={`${h}°`}
          onPointerDown={(event) => drag(event, (x) => ({ ...hsv, h: x * 360 }))}
          onKeyDown={onHueKey}
          onBlur={commit}
        >
          <span className="berth-picker-thumb" />
        </div>
      </div>
      <div className="berth-picker-side">
        <label className="berth-picker-code">
          <span>Code couleur</span>
          <input
            className="berth-field"
            type="text"
            autoComplete="off"
            spellCheck={false}
            maxLength={7}
            value={text}
            aria-invalid={bad}
            aria-describedby={bad ? errorId : undefined}
            onChange={(event) => onText(event.target.value)}
            onBlur={onTextDone}
            onKeyDown={(event) => event.key === "Enter" && onTextDone()}
          />
        </label>
        <p id={errorId} className="berth-row-desc" role="status">
          {bad ? BAD_CODE : ""}
        </p>
        <AccentPreview color={pending} />
      </div>
    </div>
  );
}
