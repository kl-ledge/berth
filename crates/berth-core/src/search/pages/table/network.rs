//! Settings pages of one part of the table: Réseau et Internet.
//!
//! Data only; [`super::SETTINGS_PAGES`] joins the parts in their order.

use super::SettingsPageEntry;

/// The pages of this part, most common first.
pub(super) const PAGES: &[SettingsPageEntry] = &[
    SettingsPageEntry {
        title: "Réseau et Internet",
        keywords: &[
            "internet",
            "connexion",
            "état du réseau",
            "réseau",
            "connexion internet",
        ],
        uri: "ms-settings:network-status",
    },
    SettingsPageEntry {
        title: "Ethernet",
        keywords: &["câble réseau", "réseau filaire", "rj45"],
        uri: "ms-settings:network-ethernet",
    },
    SettingsPageEntry {
        title: "VPN",
        keywords: &["réseau privé virtuel", "connexion vpn"],
        uri: "ms-settings:network-vpn",
    },
    SettingsPageEntry {
        title: "Point d'accès mobile",
        keywords: &["hotspot", "partage de connexion", "partager internet"],
        uri: "ms-settings:network-mobilehotspot",
    },
    SettingsPageEntry {
        title: "Mode avion",
        keywords: &["avion", "mode vol", "désactiver les communications"],
        uri: "ms-settings:network-airplanemode",
    },
    SettingsPageEntry {
        title: "Proxy",
        keywords: &["serveur proxy", "configuration du proxy"],
        uri: "ms-settings:network-proxy",
    },
    SettingsPageEntry {
        title: "Paramètres réseau avancés",
        keywords: &[
            "adaptateurs réseau",
            "réinitialisation du réseau",
            "pare-feu",
        ],
        uri: "ms-settings:network-advancedsettings",
    },
];
