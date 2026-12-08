//! Settings pages of one part of the table: Confidentialité et sécurité, then the rest of Système.
//!
//! Data only; [`super::SETTINGS_PAGES`] joins the parts in their order.

use super::SettingsPageEntry;

/// The pages of this part, most common first.
pub(super) const PAGES: &[SettingsPageEntry] = &[
    SettingsPageEntry {
        title: "Confidentialité et sécurité",
        keywords: &[
            "confidentialité",
            "vie privée",
            "autorisations",
            "publicité",
        ],
        uri: "ms-settings:privacy-general",
    },
    SettingsPageEntry {
        title: "Localisation",
        keywords: &["emplacement", "géolocalisation", "gps", "position"],
        uri: "ms-settings:privacy-location",
    },
    SettingsPageEntry {
        title: "Caméra",
        keywords: &["autorisation caméra", "accès à la caméra", "webcam"],
        uri: "ms-settings:privacy-webcam",
    },
    SettingsPageEntry {
        title: "Microphone",
        keywords: &["micro", "accès au microphone", "enregistrement audio"],
        uri: "ms-settings:privacy-microphone",
    },
    SettingsPageEntry {
        title: "Sécurité Windows",
        keywords: &["antivirus", "defender", "protection", "virus", "pare-feu"],
        uri: "ms-settings:windowsdefender",
    },
    SettingsPageEntry {
        title: "Informations système",
        keywords: &[
            "à propos",
            "nom du pc",
            "version de windows",
            "processeur",
            "mémoire",
            "ram",
            "spécifications",
        ],
        uri: "ms-settings:about",
    },
    SettingsPageEntry {
        title: "Récupération",
        keywords: &[
            "réinitialiser ce pc",
            "restauration",
            "réinstaller windows",
            "options de démarrage avancées",
        ],
        uri: "ms-settings:recovery",
    },
    SettingsPageEntry {
        title: "Activation",
        keywords: &["clé de produit", "licence", "activer windows"],
        uri: "ms-settings:activation",
    },
    SettingsPageEntry {
        title: "Résolution des problèmes",
        keywords: &["dépannage", "réparer", "diagnostic", "dépanner"],
        uri: "ms-settings:troubleshoot",
    },
    SettingsPageEntry {
        title: "Presse-papiers",
        keywords: &["copier coller", "historique du presse-papiers", "coller"],
        uri: "ms-settings:clipboard",
    },
    SettingsPageEntry {
        title: "Projection sur ce PC",
        keywords: &[
            "projeter",
            "écran externe",
            "miracast",
            "dupliquer l'écran",
            "étendre l'écran",
        ],
        uri: "ms-settings:project",
    },
    SettingsPageEntry {
        title: "Bureau à distance",
        keywords: &["rdp", "connexion à distance", "prise en main à distance"],
        uri: "ms-settings:remotedesktop",
    },
    SettingsPageEntry {
        title: "Veilleuse",
        keywords: &[
            "lumière bleue",
            "mode nuit",
            "teinte chaude",
            "confort visuel",
        ],
        uri: "ms-settings:nightlight",
    },
];
