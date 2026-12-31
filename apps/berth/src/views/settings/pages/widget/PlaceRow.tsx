import { useState } from "react";
import type { ExternalPlace, ExternalSetting } from "../../../../lib/snapshot";
import { Segments } from "../../controls/Segments";
import { placeLabel, PlaceSearch, type Read } from "../CitySearch";

/** The most characters the core takes in the name of a place. */
const MAX_NAME = 100;

/** Two numbers with a point, and a comma, a semicolon or a space between them. */
const POINTS = /^(-?\d{1,3}(?:\.\d+)?)(?:\s*[,;]\s*|\s+)(-?\d{1,3}(?:\.\d+)?)$/;
/** The same with a comma in the numbers. */
const COMMAS = /^(-?\d{1,3}(?:,\d+)?)(?:\s*;\s*|,?\s+)(-?\d{1,3}(?:,\d+)?)$/;

/** Coordinates are a place by themselves; an address is told off here, so that it is never sent to the search. */
function read(query: string): Read | undefined {
  const pair = POINTS.exec(query) ?? COMMAS.exec(query);
  if (pair) {
    const [latitude = 0, longitude = 0] = pair.slice(1).map((number) => Number(number.replace(",", ".")));
    if (Math.abs(latitude) > 90 || Math.abs(longitude) > 180) return { refused: "La latitude va de -90 à 90, la longitude de -180 à 180." };
    return { place: { name: `${latitude}, ${longitude}`, region: "", latitude, longitude } };
  }
  return /^\d+.*\p{L}/u.test(query) ? { refused: "Une adresse n’est pas acceptée : cherchez la ville." } : undefined;
}

/** Props of {@link PlaceRow}. */
export interface PlaceRowProps {
  /** The setting. */
  setting: Extract<ExternalSetting, { type: "place" }>;
  /** Its value: `"weather"`, a place, or `null` for none. */
  value: unknown;
  /** The place the widget receives, `null` when there is none and until the person agrees. */
  given: unknown;
  /** Told the new value. */
  onChange: (value: "weather" | ExternalPlace | null) => void;
}

const isPlace = (value: unknown): value is ExternalPlace => typeof value === "object" && value !== null && "name" in value;

/**
 * A place an installed widget asks for: the weather's, another one, or none for a widget that
 * starts without. « Un autre lieu » opens the search; nothing changes until a place is chosen.
 * @param props - See {@link PlaceRowProps}.
 */
export function PlaceRow({ setting, value, given, onChange }: PlaceRowProps) {
  const [searching, setSearching] = useState(false);
  const own = isPlace(value) ? value : undefined;
  const shown = searching || own ? "other" : value === "weather" ? "weather" : "none";
  const choose = (next: string) => {
    setSearching(next === "other");
    if (next !== "other") onChange(next === "weather" ? "weather" : null);
  };
  const line = {
    weather: isPlace(given) ? `${given.name} : le centre de la ville, pas la maison.` : "La ville choisie pour la météo.",
    other: "Une ville ou des coordonnées, pas une adresse.",
    none: "",
  }[shown];
  return (
    <>
      <Segments
        label={setting.label}
        description={[setting.help, line].filter(Boolean).join(" ") || undefined}
        options={[
          ...(setting.default === null ? [{ value: "none", label: "Aucun lieu" }] : []),
          { value: "weather", label: "Comme la météo" },
          { value: "other", label: "Un autre lieu" },
        ]}
        value={shown}
        onChange={choose}
      />
      {shown === "other" && (
        <div className="berth-row berth-city">
          {own && <span>{own.name}</span>}
          <PlaceSearch
            name="Autre lieu"
            placeholder="Rechercher une ville, ou 48.8566, 2.3522"
            read={read}
            onChoose={(place) => {
              setSearching(false);
              onChange({ name: [...placeLabel(place)].slice(0, MAX_NAME).join(""), lat: place.latitude, lon: place.longitude });
            }}
          />
        </div>
      )}
    </>
  );
}
