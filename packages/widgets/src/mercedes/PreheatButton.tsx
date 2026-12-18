import { useContext } from "react";
import { WidgetActionsContext } from "../actions";
import type { MercedesPreheat } from "./parse";

/** The heat glyph: three wavy lines, stroked, in a 24 × 24 box. */
export const HEAT = "M8 3c-2 2.5 2 4.5 0 7s2 4.5 0 7M12 5c-2 2.5 2 4.5 0 7s2 4.5 0 7M16 3c-2 2.5 2 4.5 0 7s2 4.5 0 7";

/** The button's tooltip and accessible name, per preheat state. */
const TIPS: Record<MercedesPreheat, string> = {
  off: "Préchauffer",
  sending: "Envoi à la voiture…",
  on: "Préchauffage en cours. Cliquer pour l'arrêter",
  failed: "La voiture n'a pas répondu. Cliquer pour réessayer",
};

/**
 * The heat glyph, in the current text colour.
 * @param props - `size`, its side in pixels.
 * @returns The icon, hidden from assistive technology.
 */
export function HeatIcon({ size }: { size: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" strokeWidth={2} strokeLinecap="round">
      <path d={HEAT} />
    </svg>
  );
}

/**
 * The discreet preheat button of the tile's header: a 24 px icon button, grey at rest,
 * pulsing while the command is sent, coral on a tinted ground while preheating, amber when
 * the car did not answer. A click asks the source to start (or, while preheating, to stop);
 * it does nothing while a command is on its way. Its look comes from `berth-preheat`.
 * @param props - `preheat`, the view's preheat state; `null` reads as off.
 * @returns The button.
 */
export function PreheatButton({ preheat }: { preheat: MercedesPreheat | null }) {
  const { send } = useContext(WidgetActionsContext);
  const look = preheat ?? "off";
  const tip = TIPS[look];
  const onClick = () => {
    if (look === "sending") return;
    // A refused command comes back as the `failed` state; the view logs the error.
    void send("preheat", { on: look !== "on" }).catch(() => undefined);
  };
  return (
    <button
      type="button"
      className="berth-preheat"
      data-preheat={look}
      title={tip}
      aria-label={tip}
      aria-pressed={look === "on" ? true : undefined}
      onClick={onClick}
    >
      <HeatIcon size={16} />
    </button>
  );
}
