import { useEffect, useId, useRef, useState } from "react";
import { intents } from "../../../lib/ipc";
import type { Place } from "../../../lib/snapshot";
import { send } from "./send";

/** Typing pause after which the search runs. */
const SEARCH_DELAY_MS = 300;
/** Most results listed. */
const MAX_RESULTS = 5;

/** What the last search for the current query gave. */
type Outcome = { kind: "idle" } | { kind: "places"; places: Place[] } | { kind: "none" } | { kind: "offline" };

/**
 * A place as listed: « Nom, région », or the name alone without a region.
 * @param place - The place.
 * @returns Its display text.
 */
export function placeLabel(place: Place): string {
  return place.region ? `${place.name}, ${place.region}` : place.name;
}

/**
 * The weather city: the current one with « Retirer », a search field (300 ms
 * after the last key) and up to five results. An answer to an older query is
 * dropped. Choosing a result sets the place.
 * @param props - `place`, the snapshot's weather place.
 */
export function CitySearch({ place }: { place: Place | null }) {
  const inputId = useId();
  const [query, setQuery] = useState("");
  const [outcome, setOutcome] = useState<Outcome>({ kind: "idle" });
  const generation = useRef(0);

  useEffect(() => {
    const mine = ++generation.current;
    const text = query.trim();
    if (!text) {
      setOutcome({ kind: "idle" });
      return;
    }
    const timer = setTimeout(() => {
      intents.weatherSearch(text).then(
        (places) => {
          if (generation.current !== mine) return;
          setOutcome(places.length ? { kind: "places", places: places.slice(0, MAX_RESULTS) } : { kind: "none" });
        },
        // The only error is "offline": the request or its answer did not go through.
        () => {
          if (generation.current === mine) setOutcome({ kind: "offline" });
        },
      );
    }, SEARCH_DELAY_MS);
    return () => clearTimeout(timer);
  }, [query]);

  const choose = (chosen: Place) => {
    send("weather_set_place", intents.weatherSetPlace(chosen));
    setQuery("");
  };

  return (
    <div className="berth-row berth-city">
      <div className="berth-city-head">
        <label htmlFor={inputId}>Ville de la météo</label>
        {place && (
          <span className="berth-city-current">
            <span>{placeLabel(place)}</span>
            <button type="button" className="berth-small" onClick={() => send("weather_set_place", intents.weatherSetPlace(null))}>
              Retirer
            </button>
          </span>
        )}
      </div>
      <input
        id={inputId}
        className="berth-field"
        type="text"
        autoComplete="off"
        spellCheck={false}
        placeholder="Rechercher une ville"
        value={query}
        onChange={(event) => setQuery(event.target.value)}
      />
      {outcome.kind === "places" && (
        <ul className="berth-city-results">
          {outcome.places.map((result, index) => (
            <li key={index}>
              <button type="button" onClick={() => choose(result)}>
                {placeLabel(result)}
              </button>
            </li>
          ))}
        </ul>
      )}
      <p className="berth-row-desc" role="status">
        {outcome.kind === "none" && "Aucune ville trouvée"}
        {outcome.kind === "offline" && "Recherche impossible hors ligne"}
      </p>
    </div>
  );
}
