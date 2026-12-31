import { Group } from "../controls/Group";
import { Range } from "../controls/Range";

/** Whether one value drives all of Berth, or each part has its own. */
export type TransparencyMode = "together" | "separate";

/** What a slider drives: all of Berth, or one part. */
export type TransparencySlider = "all" | "topbar" | "widgets" | "dock" | "windows";

/** The « Transparence » setting: the mode and, for each slider, its percent. Each mode keeps its values. */
export type TransparencySetting = { mode: TransparencyMode } & Record<TransparencySlider, number>;

const MODES: readonly { mode: TransparencyMode; label: string }[] = [
  { mode: "together", label: "Ensemble" },
  { mode: "separate", label: "Séparément" },
];

const SLIDERS: Record<TransparencyMode, readonly { slider: TransparencySlider; label: string }[]> = {
  together: [{ slider: "all", label: "Tout Berth" }],
  separate: [
    { slider: "topbar", label: "Barre du haut" },
    { slider: "widgets", label: "Widgets" },
    { slider: "dock", label: "Dock" },
    { slider: "windows", label: "Menus et fenêtres" },
  ],
};

/**
 * A transparency in words, for the slider and its reader.
 * @param pct - The value, 0 to 100.
 * @param slider - The slider it is on: the windows always keep a ground, so theirs never reads « Sans fond ».
 * @returns The French text.
 */
export function transparencyText(pct: number, slider: TransparencySlider): string {
  if (pct === 0) return "Opaque";
  return pct === 100 && slider !== "windows" ? "Sans fond" : `${pct} %`;
}

/**
 * The setting in a few words, for the part list.
 * @param setting - The setting.
 * @returns The French text.
 */
export function transparencySummary(setting: TransparencySetting): string {
  if (setting.mode === "separate") return "Transparence par partie";
  const text = transparencyText(setting.all, "all");
  return setting.all === 0 || setting.all === 100 ? text : `Transparence ${text}`;
}

/** Props of {@link Transparency}. */
export interface TransparencyProps {
  /** The setting of the snapshot. */
  setting: TransparencySetting;
  /** Asks for the other mode. */
  onMode: (mode: TransparencyMode) => void;
  /** Asks for a slider's value, once it is released. */
  onPct: (slider: TransparencySlider, pct: number) => void;
}

/**
 * The « Transparence » group of the Appearance page and its caption: one slider for all of Berth
 * or one for each part, from opaque to « Sans fond ».
 * @param props - The setting, and whom to ask for a change.
 */
export function Transparency({ setting, onMode, onPct }: TransparencyProps) {
  return (
    <>
      <Group>
        <div className="berth-row berth-seg-row">
          <span>
            <span className="berth-row-label">Transparence</span>
            <span className="berth-row-desc">0 % : opaque. 100 % : sans fond, posé sur le fond d'écran. Les menus restent en verre.</span>
          </span>
          <div className="berth-seg" role="group" aria-label="Réglage de la transparence">
            {MODES.map(({ mode, label }) => (
              <button key={mode} type="button" aria-pressed={setting.mode === mode} onClick={() => onMode(mode)}>
                {label}
              </button>
            ))}
          </div>
        </div>
        {SLIDERS[setting.mode].map(({ slider, label }) => (
          <Range
            key={slider}
            label={label}
            value={setting[slider]}
            min={0}
            max={100}
            step={5}
            unit="%"
            format={(pct) => transparencyText(pct, slider)}
            onCommit={(pct) => onPct(slider, pct)}
          />
        ))}
      </Group>
      <p className="berth-caption">
        « Menus et fenêtres » : menus, centre de contrôle, calendrier, recherche, galerie, aperçus du dock et Réglages. À 100 %, ils gardent un verre
        flouté pour rester lisibles au-dessus des applications.
      </p>
    </>
  );
}
