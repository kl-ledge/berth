//! Settings pages of one part of the table: The pages people look for most often, across sections.
//!
//! Data only; [`super::SETTINGS_PAGES`] joins the parts in their order.

use super::SettingsPageEntry;

/// The pages of this part, most common first.
pub(super) const PAGES: &[SettingsPageEntry] = &[
    SettingsPageEntry {
        title: "Wi-Fi",
        keywords: &["wifi", "wi-fi", "sans fil", "wireless", "réseau sans fil"],
        uri: "ms-settings:network-wifi",
    },
    SettingsPageEntry {
        title: "Son",
        keywords: &[
            "volume",
            "audio",
            "haut-parleurs",
            "micro",
            "sortie audio",
            "entrée audio",
        ],
        uri: "ms-settings:sound",
    },
    SettingsPageEntry {
        title: "Windows Update",
        keywords: &["mise à jour", "mises à jour", "update", "mettre à jour"],
        uri: "ms-settings:windowsupdate",
    },
    SettingsPageEntry {
        title: "Affichage",
        keywords: &[
            "écran",
            "résolution",
            "luminosité",
            "mise à l'échelle",
            "moniteur",
            "orientation",
            "taille du texte et des applications",
        ],
        uri: "ms-settings:display",
    },
    SettingsPageEntry {
        title: "Notifications",
        keywords: &["alertes", "ne pas déranger", "assistant de concentration"],
        uri: "ms-settings:notifications",
    },
    SettingsPageEntry {
        title: "Alimentation et batterie",
        keywords: &[
            "batterie",
            "veille",
            "économiseur de batterie",
            "écran et veille",
            "énergie",
        ],
        uri: "ms-settings:powersleep",
    },
    SettingsPageEntry {
        title: "Stockage",
        keywords: &[
            "disque",
            "espace disque",
            "nettoyage",
            "assistant de stockage",
            "libérer de l'espace",
        ],
        uri: "ms-settings:storagesense",
    },
    SettingsPageEntry {
        title: "Multitâche",
        keywords: &["fenêtres ancrées", "bureaux virtuels", "snap", "alt+tab"],
        uri: "ms-settings:multitasking",
    },
];
