//! The account's cars and capabilities, and the masking used in logs and the UI.

use serde::{Deserialize, Serialize};

use super::view::short_name;

/// A car of the account. The licence plate is never kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MercedesCar {
    /// The FIN, the car's id in the readings (`VehicleStatusUpdates`) and
    /// `/capabilities/commands`.
    pub fin: String,
    /// The vehicle identification number the commands are addressed to: a
    /// command sent with the FIN is refused. The FIN when the account does
    /// not give one.
    pub vin: String,
    /// A short model name for display.
    pub name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Vehicles {
    #[serde(default)]
    assigned_vehicles: Vec<Vehicle>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Vehicle {
    fin: String,
    vin: Option<String>,
    sales_related_information: Option<Sales>,
}

#[derive(Deserialize)]
struct Sales {
    baumuster: Option<Baumuster>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Baumuster {
    baumuster_description: Option<String>,
}

/// The cars of a `/v2/vehicles` answer; empty if the body is not one.
pub fn cars(body: &str) -> Vec<MercedesCar> {
    let Ok(parsed) = serde_json::from_str::<Vehicles>(body) else {
        return Vec::new();
    };
    parsed
        .assigned_vehicles
        .into_iter()
        .map(|v| {
            let description = v
                .sales_related_information
                .and_then(|s| s.baumuster)
                .and_then(|b| b.baumuster_description);
            MercedesCar {
                vin: v.vin.unwrap_or_else(|| v.fin.clone()),
                name: short_name(description.as_deref()),
                fin: v.fin,
            }
        })
        .collect()
}

#[derive(Deserialize)]
struct Capabilities {
    #[serde(default)]
    commands: Vec<Command>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Command {
    command_name: Option<String>,
    #[serde(default)]
    is_available: bool,
}

/// Whether the car offers pre-heating right now.
pub fn preheat_available(body: &str) -> bool {
    serde_json::from_str::<Capabilities>(body).is_ok_and(|c| {
        c.commands.iter().any(|c| {
            c.is_available && c.command_name.as_deref() == Some("ZEV_PRECONDITIONING_START")
        })
    })
}

/// A vehicle identifier with its last six characters hidden.
pub fn mask_id(id: &str) -> String {
    let chars: Vec<char> = id.chars().collect();
    let keep = chars.len().saturating_sub(6);
    chars
        .iter()
        .enumerate()
        .map(|(i, c)| if i < keep { *c } else { 'X' })
        .collect()
}

/// An e-mail address reduced to its first letter and its domain.
pub fn mask_email(email: &str) -> String {
    match email.split_once('@') {
        Some((local, domain)) => {
            let first: String = local.chars().take(1).collect();
            format!("{first}…@{domain}")
        }
        None => "…".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cars_parse() {
        let body = r#"{"assignedVehicles":[
            {"fin":"W1N1","vin":"VIN1","licensePlate":"1-ABC-234",
             "salesRelatedInformation":{"baumuster":{"baumuster":"2437021","baumusterDescription":"EQA 250+ Luxury Line"}}},
            {"fin":"W1N2","salesRelatedInformation":{"baumuster":{"baumusterDescription":"EQA 250+ Luxury Line"}}}
        ],"fleets":[]}"#;
        let cars = cars(body);
        assert_eq!(cars.len(), 2);
        assert_eq!(cars[0].vin, "VIN1");
        assert_eq!(cars[1].vin, "W1N2");
        assert_eq!(cars[1].name, "EQA 250+");
        assert!(!format!("{cars:?}").contains("1-ABC"));
        assert!(super::cars("nope").is_empty());
    }

    #[test]
    fn capability_found() {
        let body = r#"{"commands":[{"commandName":"DOORS_LOCK","isAvailable":true},
            {"commandName":"ZEV_PRECONDITIONING_START","isAvailable":true,"parameters":[]}]}"#;
        assert!(preheat_available(body));
    }

    #[test]
    fn capability_unavailable() {
        let off =
            r#"{"commands":[{"commandName":"ZEV_PRECONDITIONING_START","isAvailable":false}]}"#;
        assert!(!preheat_available(off));
        assert!(!preheat_available(r#"{"commands":[]}"#));
        assert!(!preheat_available("nope"));
    }

    #[test]
    fn masks() {
        assert_eq!(mask_id("W1N2437021J123456"), "W1N2437021JXXXXXX");
        assert_eq!(mask_id("abc"), "XXX");
        assert_eq!(mask_email("prenom@exemple.be"), "p…@exemple.be");
        assert_eq!(mask_email("garbage"), "…");
    }
}
