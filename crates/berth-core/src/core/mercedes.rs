//! The Mercedes me settings page's intents on the core: the account, the chosen
//! car and where the sign-in stands.
//!
//! None of them touches the layout lock: it guards widgets only. The e-mail and
//! the FIN are never logged.

use crate::mercedes::{MercedesCar, Session};

use super::Core;

impl Core {
    /// Records a successful sign-in: the account's e-mail and cars. The chosen
    /// car is kept while it is still listed, else the first one.
    pub fn set_mercedes_account(&mut self, email: String, cars: Vec<MercedesCar>) {
        let m = &mut self.settings.mercedes;
        let keep = m
            .car
            .as_ref()
            .filter(|fin| cars.iter().any(|c| &c.fin == *fin))
            .cloned();
        m.car = keep.or_else(|| cars.first().map(|c| c.fin.clone()));
        m.email = Some(email);
        m.cars = cars;
        m.session = Session::Active;
    }

    /// Chooses the car the tile follows; ignored when it is not listed.
    pub fn set_mercedes_car(&mut self, fin: String) {
        let m = &mut self.settings.mercedes;
        if m.cars.iter().any(|c| c.fin == fin) {
            m.car = Some(fin);
        }
    }

    /// Sets where the sign-in stands, keeping the e-mail and the cars.
    pub fn set_mercedes_session(&mut self, session: Session) {
        self.settings.mercedes.session = session;
    }

    /// Forgets the account: no e-mail, no car, signed out.
    pub fn sign_out_mercedes(&mut self) {
        self.settings.mercedes = crate::mercedes::MercedesSettings::default();
    }

    /// The chosen car, when there is one.
    #[must_use]
    pub fn mercedes_car(&self) -> Option<MercedesCar> {
        let m = &self.settings.mercedes;
        let fin = m.car.as_ref()?;
        m.cars.iter().find(|c| &c.fin == fin).cloned()
    }

    /// Where the sign-in stands.
    #[must_use]
    pub fn mercedes_session(&self) -> Session {
        self.settings.mercedes.session
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{core_with, monitor};
    use super::*;

    fn car(fin: &str, name: &str) -> MercedesCar {
        MercedesCar {
            fin: fin.to_owned(),
            vin: format!("VIN-{fin}"),
            name: name.to_owned(),
        }
    }

    fn two() -> Vec<MercedesCar> {
        vec![car("F1", "EQA"), car("F2", "GLC")]
    }

    fn fresh() -> Core {
        core_with(vec![monitor("a", 1920, 1080, 1.0, true)])
    }

    #[test]
    fn account_is_saved_and_published() {
        let mut c = fresh();
        assert_eq!(c.mercedes_session(), Session::None);
        c.set_mercedes_account("a@b.c".to_owned(), two());
        let m = c.snapshot().settings.mercedes;
        assert_eq!(m.email.as_deref(), Some("a@b.c"));
        assert_eq!(m.car.as_deref(), Some("F1"));
        assert_eq!(m.session, Session::Active);
        let json = serde_json::to_value(&m).unwrap();
        assert_eq!(
            json["cars"][1],
            serde_json::json!({"fin":"F2","name":"GLC"})
        );
        assert!(!json.to_string().contains("VIN-"));
        assert_eq!(c.mercedes_car(), Some(car("F1", "EQA")));
    }

    #[test]
    fn car_choice_is_kept() {
        let mut c = fresh();
        c.set_mercedes_account("a@b.c".to_owned(), two());
        c.set_mercedes_car("F2".to_owned());
        c.set_mercedes_account("a@b.c".to_owned(), two());
        assert_eq!(c.mercedes_car(), Some(car("F2", "GLC")));
        c.set_mercedes_account("a@b.c".to_owned(), vec![car("F9", "EQB")]);
        assert_eq!(c.mercedes_car(), Some(car("F9", "EQB")));
    }

    #[test]
    fn unknown_car_is_ignored() {
        let mut c = fresh();
        c.set_mercedes_account("a@b.c".to_owned(), two());
        c.set_mercedes_car("nope".to_owned());
        assert_eq!(c.snapshot().settings.mercedes.car.as_deref(), Some("F1"));
    }

    #[test]
    fn refused_session_keeps_email() {
        let mut c = fresh();
        c.set_mercedes_account("a@b.c".to_owned(), two());
        c.set_mercedes_session(Session::Refused);
        let m = c.snapshot().settings.mercedes;
        assert_eq!(m.session, Session::Refused);
        assert_eq!((m.email.as_deref(), m.cars.len()), (Some("a@b.c"), 2));
    }

    #[test]
    fn sign_out_clears_everything() {
        let mut c = fresh();
        c.set_mercedes_account("a@b.c".to_owned(), two());
        c.sign_out_mercedes();
        let m = c.snapshot().settings.mercedes;
        assert_eq!(
            (m.email, m.cars.len(), m.car, m.session),
            (None, 0, None, Session::None)
        );
        assert_eq!(c.mercedes_car(), None);
    }
}
