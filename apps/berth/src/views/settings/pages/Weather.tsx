import type { SettingsView } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
import { CitySearch } from "./CitySearch";

/**
 * The settings of the Weather widget: the weather city.
 * @param props - `settings` of the snapshot, and `target` when a jump asked for these settings (their card is the one lit).
 */
export function Weather({ settings, target = false }: { settings: SettingsView; target?: boolean }) {
  return (
    <>
      <Group target={target}>
        <CitySearch place={settings.place} />
      </Group>
      <p className="berth-caption">La ville part vers Open-Meteo pour la prévision, toutes les 30 minutes.</p>
    </>
  );
}
