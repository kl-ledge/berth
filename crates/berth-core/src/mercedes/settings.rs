//! What Berth keeps of the Mercedes me account in `settings.json`: the e-mail,
//! the cars, the chosen one and the device id. No token lives here; the FIN
//! and VIN are not secrets but are never logged, and the snapshot carries no
//! VIN and no device id.

use serde::{Deserialize, Serialize};

use super::account::MercedesCar;

/// Where the sign-in stands.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Session {
    /// Not signed in.
    #[default]
    None,
    /// Signed in and working.
    Active,
    /// The account refused the stored session: a new sign-in is needed.
    Refused,
}

/// The Mercedes me account as stored in the settings.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MercedesSettings {
    /// The account's e-mail address.
    pub email: Option<String>,
    /// The cars of the account.
    pub cars: Vec<MercedesCar>,
    /// The FIN of the chosen car.
    pub car: Option<String>,
    /// Where the sign-in stands.
    pub session: Session,
    /// The device id (a UUID) made at the first sign-in: the `CIAM.DEVICE`
    /// cookie of the sign-in and the `X-Device-Id` of the refresh, as
    /// mbapi2020 keeps one `device_guid`. Not a secret; not in the views.
    pub device_id: Option<String>,
}

/// A car the settings page offers, without its VIN.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CarChoice {
    /// The FIN identifying the car.
    pub fin: String,
    /// A short model name for display.
    pub name: String,
}

/// The settings as the views see them: no VIN.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MercedesSettingsView {
    /// The account's e-mail address.
    pub email: Option<String>,
    /// The cars to choose from.
    pub cars: Vec<CarChoice>,
    /// The FIN of the chosen car.
    pub car: Option<String>,
    /// Where the sign-in stands.
    pub session: Session,
}

impl MercedesSettings {
    /// The view of these settings, without the VINs.
    #[must_use]
    pub fn view(&self) -> MercedesSettingsView {
        MercedesSettingsView {
            email: self.email.clone(),
            cars: self
                .cars
                .iter()
                .map(|c| CarChoice {
                    fin: c.fin.clone(),
                    name: c.name.clone(),
                })
                .collect(),
            car: self.car.clone(),
            session: self.session,
        }
    }
}
