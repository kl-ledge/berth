//! Settings pages of one part of the table: Bluetooth et appareils.
//!
//! Data only; [`super::SETTINGS_PAGES`] joins the parts in their order.

use super::SettingsPageEntry;

/// The pages of this part, most common first.
pub(super) const PAGES: &[SettingsPageEntry] = &[
    SettingsPageEntry {
        title: "Bluetooth et appareils",
        keywords: &[
            "appareils",
            "périphériques",
            "ajouter un appareil",
            "casque",
        ],
        uri: "ms-settings:bluetooth",
    },
    SettingsPageEntry {
        title: "Imprimantes et scanners",
        keywords: &["imprimante", "imprimer", "scanner", "impression"],
        uri: "ms-settings:printers",
    },
    SettingsPageEntry {
        title: "Souris",
        keywords: &[
            "pointeur",
            "clic",
            "curseur",
            "vitesse du pointeur",
            "molette",
        ],
        uri: "ms-settings:mousetouchpad",
    },
    SettingsPageEntry {
        title: "Pavé tactile",
        keywords: &["touchpad", "trackpad", "gestes"],
        uri: "ms-settings:devices-touchpad",
    },
    SettingsPageEntry {
        title: "Saisie",
        keywords: &["clavier", "correction automatique", "suggestions de texte"],
        uri: "ms-settings:typing",
    },
    SettingsPageEntry {
        title: "Stylet et Windows Ink",
        keywords: &["stylet", "pen", "ink", "écriture manuscrite"],
        uri: "ms-settings:pen",
    },
    SettingsPageEntry {
        title: "Lecture automatique",
        keywords: &["autoplay", "clé usb", "carte mémoire"],
        uri: "ms-settings:autoplay",
    },
    SettingsPageEntry {
        title: "USB",
        keywords: &["périphériques usb", "port usb"],
        uri: "ms-settings:usb",
    },
    SettingsPageEntry {
        title: "Appareils photo",
        keywords: &["caméra", "webcam"],
        uri: "ms-settings:camera",
    },
];
