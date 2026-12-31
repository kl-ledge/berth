import { sizeLabel, type WidgetManifest } from "@berth/widgets";
import { useId, useRef, useState } from "react";
import { intents } from "../../../../lib/ipc";
import type { Snapshot, TileView } from "../../../../lib/snapshot";
import { Group } from "../../controls/Group";
import { Switch } from "../../controls/Switch";
import { toggled } from "../barWidgets";
import { send } from "../send";
import { Section } from "./Section";
import { tilesOf } from "./tiles";

/**
 * « Affichage »: whether the widget is in the top bar, for those that have a bar view, and its
 * tiles, which can be removed and added here.
 * @param props - `widget`, the name of its page (see `externalPage`), its `manifest` and the `snapshot`.
 */
export function Display({ widget, manifest, snapshot }: { widget: string; manifest: WidgetManifest; snapshot: Snapshot }) {
  const { barWidgets, locked } = snapshot.settings;
  const { kind } = manifest;
  const tiles = tilesOf(snapshot, widget);
  const lockedId = useId();
  const addButton = useRef<HTMLButtonElement>(null);
  const [refused, setRefused] = useState("");

  const add = () =>
    intents.addWidget(kind).then(
      () => setRefused(""),
      (error: unknown) => {
        console.error("widget_add failed", error);
        setRefused(error === "noRoom" ? "Pas de place libre sur cet écran." : "La tuile n’a pas pu être ajoutée.");
      },
    );
  const remove = (tile: TileView) => {
    if (locked) return;
    // It makes room: the last refusal no longer holds.
    setRefused("");
    send("widget_remove", intents.remove(tile.id));
    // The chip goes with its tile.
    addButton.current?.focus({ preventScroll: true });
  };

  return (
    <Section title="Affichage">
      <Group>
        {manifest.Bar && (
          <Switch
            label="Dans la barre du haut"
            description={manifest.barHint}
            checked={barWidgets.includes(kind)}
            onChange={(on) => send("set_bar_widgets", intents.setBarWidgets(toggled(barWidgets, kind, on)))}
          />
        )}
        <div className="berth-row berth-wp-line">
          <div>
            <span className="berth-row-label">Sur le bureau</span>
            {tiles.length === 0 ? (
              <span className="berth-row-desc">Aucune tuile</span>
            ) : (
              <ul className="berth-wp-tiles">
                {tiles.map((tile) => (
                  <li key={tile.id}>
                    {sizeLabel(tile.size)}
                    <button
                      type="button"
                      aria-label={`Retirer la tuile ${sizeLabel(tile.size)}`}
                      aria-disabled={locked}
                      aria-describedby={locked ? lockedId : undefined}
                      onClick={() => remove(tile)}
                    >
                      <svg aria-hidden="true" viewBox="0 0 24 24">
                        <path d="M6 6l12 12M18 6L6 18" />
                      </svg>
                    </button>
                  </li>
                ))}
              </ul>
            )}
            {locked && tiles.length > 0 && (
              <span id={lockedId} className="berth-row-desc berth-wp-locked">
                La disposition est verrouillée.
              </span>
            )}
            <span className="berth-row-desc berth-error" role="status">
              {refused}
            </span>
          </div>
          <button ref={addButton} type="button" className="berth-small" onClick={() => void add()}>
            Ajouter une tuile
          </button>
        </div>
      </Group>
    </Section>
  );
}
