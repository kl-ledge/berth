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

/** Where a search that is not one for a city leads: a place, or the line saying why not. */
export type Read = { place: Place } | { refused: string };

/** Props of {@link PlaceSearch}. */
export interface PlaceSearchProps {
  /** The id of the field, for its label. */
  id?: string;
  /** The field's accessible name, without a label. */
  name?: string;
  /** The field's placeholder. */
  placeholder: string;
  /** Reads what is typed before it is looked for; `undefined` looks for a city. */
  read?: (query: string) => Read | undefined;
  /** Told the place chosen. */
  onChoose: (place: Place) => void;
}

/**
 * A search field for a city (300 ms after the last key), up to five results, and what came of it.
 * An answer to an older query is dropped.
 * @param props - See {@link PlaceSearchProps}.
 */
export function PlaceSearch({ id, name, placeholder, read, onChoose }: PlaceSearchProps) {
  const [query, setQuery] = useState("");
  const [outcome, setOutcome] = useState<Outcome>({ kind: "idle" });
  const generation = useRef(0);
  const field = useRef<HTMLInputElement>(null);
  const text = query.trim();
  const direct = text ? read?.(text) : undefined;
  const looked = direct ? "" : text;

  useEffect(() => {
    const mine = ++generation.current;
    if (!looked) {
      setOutcome({ kind: "idle" });
      return;
    }
    const timer = setTimeout(() => {
      intents.weatherSearch(looked).then(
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
  }, [looked]);

  const choose = (chosen: Place) => {
    onChoose(chosen);
    setQuery("");
    // The button pressed goes away with the results.
    field.current?.focus();
  };
  const found = direct ? ("place" in direct ? [direct.place] : []) : outcome.kind === "places" ? outcome.places : [];

  return (
    <>
      <input
        ref={field}
        id={id}
        aria-label={name}
        className="berth-field"
        type="text"
        autoComplete="off"
        spellCheck={false}
        placeholder={placeholder}
        value={query}
        onChange={(event) => setQuery(event.target.value)}
      />
      {found.length > 0 && (
        <ul className="berth-city-results">
          {found.map((result, index) => (
            <li key={index}>
              <button type="button" onClick={() => choose(result)}>
                {placeLabel(result)}
              </button>
            </li>
          ))}
        </ul>
      )}
      <p className="berth-row-desc" role="status">
        {direct && "refused" in direct && direct.refused}
        {!direct && outcome.kind === "places" && (found.length === 1 ? "1 ville trouvée" : `${found.length} villes trouvées`)}
        {!direct && outcome.kind === "none" && "Aucune ville trouvée"}
        {!direct && outcome.kind === "offline" && "Recherche impossible hors ligne"}
      </p>
    </>
  );
}

/**
 * The weather city: the current one with « Retirer », and the search that sets another.
 * @param props - `place`, the snapshot's weather place.
 */
export function CitySearch({ place }: { place: Place | null }) {
  const inputId = useId();
  const set = (next: Place | null) => send("weather_set_place", intents.weatherSetPlace(next));
  return (
    <div className="berth-row berth-city">
      <div className="berth-city-head">
        <label htmlFor={inputId}>Ville de la météo</label>
        {place && (
          <span className="berth-city-current">
            <span>{placeLabel(place)}</span>
            <button type="button" className="berth-small" onClick={() => set(null)}>
              Retirer
            </button>
          </span>
        )}
      </div>
      <PlaceSearch id={inputId} placeholder="Rechercher une ville" onChoose={set} />
    </div>
  );
}
