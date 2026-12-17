import type { SettingsView } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
import { CitySearch } from "./CitySearch";
import { WidgetSection } from "./WidgetSection";

/**
 * The Weather section of the Widgets page: the weather city.
 * @param props - `settings` of the snapshot, and `target` when a widget menu asked for this section (its card is the one lit).
 */
export function Weather({ settings, target = false }: { settings: SettingsView; target?: boolean }) {
  return (
    <WidgetSection kind="weather" title="Météo" subtitle="Le temps du moment, à l’endroit choisi.">
      <Group target={target}>
        <CitySearch place={settings.place} />
      </Group>
      <p className="berth-caption">La ville part vers Open-Meteo pour la prévision, toutes les 30 minutes.</p>
    </WidgetSection>
  );
}
