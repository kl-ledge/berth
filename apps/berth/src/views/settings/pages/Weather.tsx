import type { SettingsView } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
import { Page } from "../Page";
import { CitySearch } from "./CitySearch";

/**
 * The Weather page of « Configuration »: the weather city.
 * @param props - `settings` of the snapshot.
 */
export function Weather({ settings }: { settings: SettingsView }) {
  return (
    <Page title="Météo" subtitle="Le temps du moment, à l’endroit choisi." crumb="Réglages › Widgets › Météo">
      <Group target>
        <CitySearch place={settings.place} />
      </Group>
      <p className="berth-caption">La ville part vers Open-Meteo pour la prévision, toutes les 30 minutes.</p>
    </Page>
  );
}
