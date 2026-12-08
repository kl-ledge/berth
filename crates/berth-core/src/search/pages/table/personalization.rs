//! Settings pages of one part of the table: Personnalisation.
//!
//! Data only; [`super::SETTINGS_PAGES`] joins the parts in their order.

use super::SettingsPageEntry;

/// The pages of this part, most common first.
pub(super) const PAGES: &[SettingsPageEntry] = &[
    SettingsPageEntry {
        title: "Arrière-plan",
        keywords: &[
            "fond d'écran",
            "fond",
            "image du bureau",
            "wallpaper",
            "diaporama",
        ],
        uri: "ms-settings:personalization-background",
    },
    SettingsPageEntry {
        title: "Couleurs",
        keywords: &[
            "mode sombre",
            "mode clair",
            "thème sombre",
            "couleur d'accentuation",
            "transparence",
        ],
        uri: "ms-settings:personalization-colors",
    },
    SettingsPageEntry {
        title: "Thèmes",
        keywords: &["thème", "apparence", "personnalisation", "personnaliser"],
        uri: "ms-settings:themes",
    },
    SettingsPageEntry {
        title: "Écran de verrouillage",
        keywords: &["verrouillage", "écran d'accueil", "verrouiller"],
        uri: "ms-settings:lockscreen",
    },
    SettingsPageEntry {
        title: "Démarrer",
        keywords: &["menu démarrer", "épingles", "dossiers du menu démarrer"],
        uri: "ms-settings:personalization-start",
    },
    SettingsPageEntry {
        title: "Barre des tâches",
        keywords: &[
            "taskbar",
            "icônes de la barre",
            "comportements de la barre des tâches",
        ],
        uri: "ms-settings:taskbar",
    },
    SettingsPageEntry {
        title: "Polices",
        keywords: &["police", "fonts", "typographie"],
        uri: "ms-settings:fonts",
    },
];
