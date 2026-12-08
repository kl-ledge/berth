//! The aircraft settings page's intents on the core: where to search, how far,
//! and the adsb.lol key.
//!
//! These never touch the layout lock: it guards widgets only.

use crate::aircraft::{clean_key, AircraftSettings, Coords, Home};

use super::Core;

impl Core {
    /// Sets whether the weather place is followed, the house's position (kept
    /// while the weather place is followed) and the radius; out-of-range values
    /// are clamped or dropped. The key is left as it is.
    pub fn set_aircraft(&mut self, follow_weather: bool, position: Option<Coords>, radius_km: u16) {
        let api_key = self.settings.aircraft.api_key.take();
        self.settings.aircraft = AircraftSettings {
            follow_weather,
            position,
            radius_km,
            api_key,
        }
        .clamped();
    }

    /// Sets the adsb.lol key; blank or `None` removes it.
    pub fn set_aircraft_key(&mut self, key: Option<String>) {
        self.settings.aircraft.api_key = clean_key(key);
    }

    /// The position, radius and quota the aircraft source uses, from the
    /// settings and the weather place; `None` when there is no position.
    pub fn aircraft_home(&self) -> Option<Home> {
        self.settings.aircraft.home(self.settings.place.as_ref())
    }

    /// The adsb.lol key, for the source's requests only.
    pub fn aircraft_key(&self) -> Option<String> {
        self.settings.aircraft.api_key.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{core_with, monitor};
    use super::*;

    fn core() -> Core {
        core_with(vec![monitor("a", 1920, 1080, 1.0, true)])
    }

    const HOUSE: Coords = Coords {
        latitude: 45.7,
        longitude: 4.9,
    };

    #[test]
    fn the_snapshot_shows_the_settings_but_not_the_key() {
        let mut c = core();
        c.set_aircraft(false, Some(HOUSE), 15);
        c.set_aircraft_key(Some(" abc ".into()));
        let view = c.snapshot().settings.aircraft;
        assert!(!view.follow_weather);
        assert_eq!(view.position, Some(HOUSE));
        assert_eq!(view.radius_km, 15);
        assert!(view.has_key);
        assert_eq!(c.aircraft_key().as_deref(), Some("abc"));
        let json = serde_json::to_string(&c.snapshot()).unwrap();
        assert!(!json.contains("abc"));
    }

    #[test]
    fn setting_the_place_keeps_the_key_and_clamps() {
        let mut c = core();
        c.set_aircraft_key(Some("k".into()));
        c.set_aircraft(true, None, 99);
        assert_eq!(c.aircraft_key().as_deref(), Some("k"));
        assert_eq!(c.snapshot().settings.aircraft.radius_km, 30);
        c.set_aircraft_key(Some("  ".into()));
        assert_eq!(c.aircraft_key(), None);
    }

    #[test]
    fn the_home_follows_the_house_once_set() {
        let mut c = core();
        assert_eq!(c.aircraft_home(), None);
        c.set_aircraft(false, Some(HOUSE), 10);
        let home = c.aircraft_home().unwrap();
        assert_eq!(
            (home.latitude, home.longitude, home.radius_km),
            (45.7, 4.9, 10.0)
        );
    }
}
