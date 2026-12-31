//! What the person reads when an agreement withdrawn left something behind.

/// The French line shown, if any: whether the secrets were `erased`, and the settings `saved`
/// without the agreement.
pub fn line(erased: bool, saved: bool) -> Option<&'static str> {
    match (erased, saved) {
        (true, true) => None,
        (false, true) => Some(STILL_KEPT),
        (true, false) => Some(NOT_SAVED),
        (false, false) => Some(NEITHER),
    }
}

const STILL_KEPT: &str = "L’accord est retiré, mais Windows n’a pas supprimé les clés et les comptes de ce widget. Berth réessaiera à son prochain démarrage.";

const NOT_SAVED: &str = "L’accord est retiré, mais Berth n’a pas pu l’enregistrer. Berth réessaie\u{a0}; si cela échoue encore, l’accord pourrait revenir au prochain démarrage.";

const NEITHER: &str = "L’accord est retiré, mais Berth n’a pas pu l’enregistrer. Berth réessaie\u{a0}; si cela échoue encore, l’accord pourrait revenir au prochain démarrage. Windows n’a pas non plus supprimé les clés et les comptes de ce widget.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_stays_behind_is_said_and_nothing_else() {
        assert_eq!(line(true, true), None);
        let said = |erased, saved| {
            let line = line(erased, saved).expect("a line");
            assert!(line.starts_with("L’accord est retiré, mais "), "{line}");
            (line.contains("clés"), line.contains(" Berth réessaie\u{a0}; si cela échoue encore, l’accord pourrait revenir au prochain démarrage."))
        };
        assert_eq!(said(false, true), (true, false));
        assert_eq!(said(true, false), (false, true));
        assert_eq!(said(false, false), (true, true));
    }
}
