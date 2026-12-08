//! Settings pages of one part of the table: Accessibilité.
//!
//! Data only; [`super::SETTINGS_PAGES`] joins the parts in their order.

use super::SettingsPageEntry;

/// The pages of this part, most common first.
pub(super) const PAGES: &[SettingsPageEntry] = &[
    SettingsPageEntry {
        title: "Taille du texte",
        keywords: &[
            "accessibilité",
            "facilité d'accès",
            "handicap",
            "agrandir le texte",
            "texte plus grand",
            "taille de la police",
            "lisibilité",
        ],
        uri: "ms-settings:easeofaccess-display",
    },
    SettingsPageEntry {
        title: "Contraste élevé",
        keywords: &[
            "thèmes de contraste",
            "contraste",
            "daltonien",
            "contrastes",
        ],
        uri: "ms-settings:easeofaccess-highcontrast",
    },
    SettingsPageEntry {
        title: "Loupe",
        keywords: &["zoom", "agrandir l'écran", "magnifier"],
        uri: "ms-settings:easeofaccess-magnifier",
    },
    SettingsPageEntry {
        title: "Narrateur",
        keywords: &["lecteur d'écran", "narrator", "lecture à voix haute"],
        uri: "ms-settings:easeofaccess-narrator",
    },
    SettingsPageEntry {
        title: "Clavier d'accessibilité",
        keywords: &["clavier visuel", "touches rémanentes", "touches filtres"],
        uri: "ms-settings:easeofaccess-keyboard",
    },
    SettingsPageEntry {
        title: "Pointeur de la souris",
        keywords: &[
            "taille du pointeur",
            "couleur du pointeur",
            "curseur de souris",
        ],
        uri: "ms-settings:easeofaccess-mousepointer",
    },
    SettingsPageEntry {
        title: "Filtres de couleur",
        keywords: &["niveaux de gris", "daltonisme", "inverser les couleurs"],
        uri: "ms-settings:easeofaccess-colorfilter",
    },
];
