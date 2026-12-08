//! Distance and direction on the Earth, and the rounding applied to the
//! house's position before it leaves the machine.

const EARTH_RADIUS_KM: f64 = 6371.0;

/// Great-circle distance in km between two points given in degrees
/// (haversine formula).
pub fn distance_km(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let (p1, p2) = (lat1.to_radians(), lat2.to_radians());
    let dp = (lat2 - lat1).to_radians();
    let dl = (lon2 - lon1).to_radians();
    let a = (dp / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dl / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_KM * a.sqrt().asin()
}

/// Initial bearing in degrees from north, in `0.0..360.0`, from the first
/// point towards the second.
pub fn bearing_deg(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let (p1, p2) = (lat1.to_radians(), lat2.to_radians());
    let dl = (lon2 - lon1).to_radians();
    let y = dl.sin() * p2.cos();
    let x = p1.cos() * p2.sin() - p1.sin() * p2.cos() * dl.cos();
    y.atan2(x).to_degrees().rem_euclid(360.0)
}

/// `degrees` rounded to 0.01° (about 1 km), the precision sent to adsb.lol so
/// the request does not carry the house's exact position.
pub fn round_coord(degrees: f64) -> f64 {
    (degrees * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    #[test]
    fn one_degree_of_latitude_is_about_111_km() {
        assert!(close(distance_km(50.0, 4.0, 51.0, 4.0), 111.2, 0.1));
    }

    #[test]
    fn brussels_to_london_is_about_320_km() {
        assert!(close(distance_km(50.85, 4.35, 51.51, -0.13), 320.0, 5.0));
    }

    #[test]
    fn the_same_point_is_zero_km_away() {
        assert_eq!(distance_km(50.9, 4.48, 50.9, 4.48), 0.0);
    }

    #[test]
    fn bearings_point_to_the_four_quarters() {
        assert!(close(bearing_deg(50.0, 4.0, 51.0, 4.0), 0.0, 0.01));
        assert!(close(bearing_deg(50.0, 4.0, 50.0, 5.0), 90.0, 0.5));
        assert!(close(bearing_deg(50.0, 4.0, 49.0, 4.0), 180.0, 0.01));
        assert!(close(bearing_deg(50.0, 4.0, 50.0, 3.0), 270.0, 0.5));
    }

    #[test]
    fn rounding_keeps_two_decimals() {
        assert_eq!(round_coord(50.84567), 50.85);
        assert_eq!(round_coord(4.3449), 4.34);
        assert_eq!(round_coord(-0.126), -0.13);
    }
}
