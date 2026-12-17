import { useEffect, useId, useState } from "react";
import { intents } from "../../../lib/ipc";
import type { AircraftSettingsView, Coords, SettingsView } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
import { Range } from "../controls/Range";
import { Switch } from "../controls/Switch";
import { formatCoords, parseCoords } from "./coords";
import { send } from "./send";
import { WidgetSection } from "./WidgetSection";

function save(aircraft: AircraftSettingsView, change: Partial<{ followWeather: boolean; position: Coords | null; radiusKm: number }>) {
  const next = { followWeather: aircraft.followWeather, position: aircraft.position, radiusKm: aircraft.radiusKm, ...change };
  send("set_aircraft", intents.setAircraft(next.followWeather, next.position, next.radiusKm));
}

/** The house's position: pasted from Google Maps, saved when the field is left or on Entrée. */
function HouseField({ aircraft }: { aircraft: AircraftSettingsView }) {
  const id = useId();
  const saved = aircraft.position ? formatCoords(aircraft.position) : "";
  const [text, setText] = useState(saved);
  const [wrong, setWrong] = useState(false);
  useEffect(() => setText(saved), [saved]);
  const commit = () => {
    if (text.trim() === saved) return setWrong(false);
    const position = parseCoords(text);
    setWrong(position === null);
    if (position) save(aircraft, { position });
  };
  return (
    <div className="berth-row">
      <label htmlFor={id}>Coordonnées de la maison</label>
      <input
        id={id}
        className="berth-field berth-field-gap"
        type="text"
        autoComplete="off"
        spellCheck={false}
        placeholder="48.8566, 2.3522"
        value={text}
        aria-invalid={wrong}
        onChange={(event) => setText(event.target.value)}
        onBlur={commit}
        onKeyDown={(event) => event.key === "Enter" && commit()}
      />
      <p className="berth-row-desc" role="status">
        {wrong
          ? "Coordonnées non reconnues : par exemple 48.8566, 2.3522."
          : "Dans Google Maps, clic droit sur la maison, puis clic sur les coordonnées pour les copier."}
      </p>
    </div>
  );
}

/** The adsb.lol key: typed, never shown back; « Retirer » once one is set. */
function KeyField({ hasKey }: { hasKey: boolean }) {
  const id = useId();
  const [text, setText] = useState("");
  const commit = () => {
    if (!text.trim()) return;
    send("set_aircraft_key", intents.setAircraftKey(text.trim()));
    setText("");
  };
  return (
    <div className="berth-row">
      <div className="berth-city-head">
        <label htmlFor={id}>
          Clé adsb.lol <span className="berth-caption">· facultative</span>
        </label>
        {hasKey && (
          <button type="button" className="berth-small" onClick={() => send("set_aircraft_key", intents.setAircraftKey(null))}>
            Retirer
          </button>
        )}
      </div>
      <input
        id={id}
        className="berth-field berth-field-gap"
        type="password"
        autoComplete="off"
        placeholder={hasKey ? "Clé enregistrée" : "Aucune"}
        value={text}
        onChange={(event) => setText(event.target.value)}
        onBlur={commit}
        onKeyDown={(event) => event.key === "Enter" && commit()}
      />
      <p className="berth-row-desc">
        Sans clé, 500 requêtes par jour : un rafraîchissement toutes les 1 à 3 minutes. Une clé gratuite en donne 1 000.
      </p>
    </div>
  );
}

/**
 * The Aircraft section of the Widgets page: where to search (the weather city or
 * the house), how far, and the optional adsb.lol key.
 * @param props - `settings` of the snapshot, and `target` when a widget menu asked for this section (its card is the one lit).
 */
export function Aircraft({ settings, target = false }: { settings: SettingsView; target?: boolean }) {
  const aircraft = settings.aircraft;
  const city = settings.place?.name;
  return (
    <WidgetSection kind="aircraft" title="Avions" subtitle="Les avions qui passent au-dessus de la maison.">
      <Group target={target}>
        <Switch
          label="Même lieu que la météo"
          description={city ? `${city} : le centre de la ville, pas la maison.` : "Aucune ville choisie pour la météo."}
          checked={aircraft.followWeather}
          onChange={(followWeather) => save(aircraft, { followWeather })}
        />
        {!aircraft.followWeather && <HouseField aircraft={aircraft} />}
        <Range label="Rayon" value={aircraft.radiusKm} min={2} max={30} step={1} unit="km" onCommit={(radiusKm) => save(aircraft, { radiusKm })} />
        <KeyField hasKey={aircraft.hasKey} />
      </Group>
      <p className="berth-caption">
        La position, arrondie à environ 1 km, part vers adsb.lol ; les indicatifs des vols, vers adsbdb.com. Rien n’est envoyé sans tuile Avions
        posée.
      </p>
    </WidgetSection>
  );
}
