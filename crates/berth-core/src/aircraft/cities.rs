//! French names of the cities adsbdb.com gives in English.
//!
//! Only cities whose French name differs are listed; any other name is shown
//! as the service gives it.

const FRENCH: &[(&str, &str)] = &[
    ("Abu Dhabi", "Abou Dabi"),
    ("Algiers", "Alger"),
    ("Antwerp", "Anvers"),
    ("Athens", "Athènes"),
    ("Basel", "Bâle"),
    ("Beijing", "Pékin"),
    ("Brussels", "Bruxelles"),
    ("Bucharest", "Bucarest"),
    ("Cairo", "Le Caire"),
    ("Cape Town", "Le Cap"),
    ("Copenhagen", "Copenhague"),
    ("Dubai", "Dubaï"),
    ("Edinburgh", "Édimbourg"),
    ("Frankfurt", "Francfort"),
    ("Frankfurt am Main", "Francfort"),
    ("Geneva", "Genève"),
    ("Genoa", "Gênes"),
    ("Ghent", "Gand"),
    ("Hamburg", "Hambourg"),
    ("Krakow", "Cracovie"),
    ("Liege", "Liège"),
    ("Lisbon", "Lisbonne"),
    ("London", "Londres"),
    ("Marrakesh", "Marrakech"),
    ("Mexico City", "Mexico"),
    ("Montreal", "Montréal"),
    ("Moscow", "Moscou"),
    ("Ostend", "Ostende"),
    ("Palermo", "Palerme"),
    ("Riyadh", "Riyad"),
    ("Saint Petersburg", "Saint-Pétersbourg"),
    ("Seville", "Séville"),
    ("Singapore", "Singapour"),
    ("Tangier", "Tanger"),
    ("Venice", "Venise"),
    ("Vienna", "Vienne"),
    ("Warsaw", "Varsovie"),
    ("Barcelona", "Barcelone"),
];

/// The French name of `city` when Berth knows one, else `city` itself.
pub fn city_fr(city: &str) -> String {
    FRENCH
        .iter()
        .find(|(english, _)| *english == city)
        .map_or(city, |&(_, french)| french)
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_cities_are_translated() {
        assert_eq!(city_fr("Brussels"), "Bruxelles");
        assert_eq!(city_fr("London"), "Londres");
        assert_eq!(city_fr("Frankfurt am Main"), "Francfort");
    }

    #[test]
    fn other_cities_are_kept() {
        assert_eq!(city_fr("Dublin"), "Dublin");
        assert_eq!(city_fr("Charleroi"), "Charleroi");
    }

    #[test]
    fn every_english_name_is_listed_once() {
        let mut names: Vec<_> = FRENCH.iter().map(|(english, _)| english).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), FRENCH.len());
    }
}
