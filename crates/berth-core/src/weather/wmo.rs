//! WMO weather interpretation codes, as Open-Meteo reports them, mapped to
//! the skies the widget draws.

use super::Sky;

/// Maps a WMO weather code to its sky; an unknown code reads as overcast.
pub fn sky_from_wmo(code: u16) -> Sky {
    match code {
        0 => Sky::Clear,
        1 | 2 => Sky::PartlyCloudy,
        45 | 48 => Sky::Fog,
        51..=57 => Sky::Drizzle,
        61..=67 => Sky::Rain,
        71..=77 | 85 | 86 => Sky::Snow,
        80..=82 => Sky::Showers,
        95..=99 => Sky::Thunder,
        _ => Sky::Cloudy,
    }
}

/// The French label shown under the temperature for `sky`.
pub fn sky_label(sky: Sky) -> &'static str {
    match sky {
        Sky::Clear => "Ciel dégagé",
        Sky::PartlyCloudy => "Éclaircies",
        Sky::Cloudy => "Couvert",
        Sky::Fog => "Brouillard",
        Sky::Drizzle => "Bruine",
        Sky::Rain => "Pluie",
        Sky::Snow => "Neige",
        Sky::Showers => "Averses",
        Sky::Thunder => "Orage",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_wmo_code_maps_to_a_sky() {
        for code in 0..=99 {
            let _ = sky_label(sky_from_wmo(code));
        }
        assert_eq!(sky_from_wmo(0), Sky::Clear);
        assert_eq!(sky_from_wmo(2), Sky::PartlyCloudy);
        assert_eq!(sky_from_wmo(3), Sky::Cloudy);
        assert_eq!(sky_from_wmo(48), Sky::Fog);
        assert_eq!(sky_from_wmo(57), Sky::Drizzle);
        assert_eq!(sky_from_wmo(63), Sky::Rain);
        assert_eq!(sky_from_wmo(86), Sky::Snow);
        assert_eq!(sky_from_wmo(81), Sky::Showers);
        assert_eq!(sky_from_wmo(96), Sky::Thunder);
        assert_eq!(sky_from_wmo(42), Sky::Cloudy);
        assert_eq!(sky_from_wmo(u16::MAX), Sky::Cloudy);
    }

    #[test]
    fn labels_are_french() {
        assert_eq!(sky_label(Sky::PartlyCloudy), "Éclaircies");
        assert_eq!(sky_label(Sky::Thunder), "Orage");
    }
}
