//! Settings pages of one part of the table: Applications, Comptes, Heure et langue, Jeux.
//!
//! Data only; [`super::SETTINGS_PAGES`] joins the parts in their order.

use super::SettingsPageEntry;

/// The pages of this part, most common first.
pub(super) const PAGES: &[SettingsPageEntry] = &[
    SettingsPageEntry {
        title: "Applications installées",
        keywords: &[
            "désinstaller",
            "programmes",
            "logiciels",
            "applications et fonctionnalités",
            "supprimer une application",
        ],
        uri: "ms-settings:appsfeatures",
    },
    SettingsPageEntry {
        title: "Applications par défaut",
        keywords: &[
            "ouvrir avec",
            "navigateur par défaut",
            "programme par défaut",
            "associations de fichiers",
        ],
        uri: "ms-settings:defaultapps",
    },
    SettingsPageEntry {
        title: "Applications au démarrage",
        keywords: &[
            "démarrage",
            "lancer au démarrage",
            "programmes au démarrage",
            "autostart",
        ],
        uri: "ms-settings:startupapps",
    },
    SettingsPageEntry {
        title: "Fonctionnalités facultatives",
        keywords: &[
            "fonctionnalités optionnelles",
            "ajouter une fonctionnalité",
            "langues facultatives",
        ],
        uri: "ms-settings:optionalfeatures",
    },
    SettingsPageEntry {
        title: "Vos informations",
        keywords: &["compte", "profil", "photo de profil", "nom d'utilisateur"],
        uri: "ms-settings:yourinfo",
    },
    SettingsPageEntry {
        title: "Comptes e-mail et comptes",
        keywords: &[
            "messagerie",
            "courrier",
            "comptes e-mail",
            "comptes de l'application",
        ],
        uri: "ms-settings:emailandaccounts",
    },
    SettingsPageEntry {
        title: "Options de connexion",
        keywords: &[
            "mot de passe",
            "code pin",
            "windows hello",
            "empreinte digitale",
            "connexion",
        ],
        uri: "ms-settings:signinoptions",
    },
    SettingsPageEntry {
        title: "Famille et autres utilisateurs",
        keywords: &[
            "famille",
            "autres utilisateurs",
            "ajouter un utilisateur",
            "compte enfant",
        ],
        uri: "ms-settings:otherusers",
    },
    SettingsPageEntry {
        title: "Accès professionnel ou scolaire",
        keywords: &[
            "compte professionnel",
            "compte scolaire",
            "entreprise",
            "travail",
        ],
        uri: "ms-settings:workplace",
    },
    SettingsPageEntry {
        title: "Sauvegarde Windows",
        keywords: &[
            "sauvegarde",
            "backup",
            "historique des fichiers",
            "onedrive",
        ],
        uri: "ms-settings:backup",
    },
    SettingsPageEntry {
        title: "Date et heure",
        keywords: &[
            "heure",
            "horloge",
            "fuseau horaire",
            "calendrier",
            "changer la date",
        ],
        uri: "ms-settings:dateandtime",
    },
    SettingsPageEntry {
        title: "Langue et région",
        keywords: &[
            "langue",
            "région",
            "pays",
            "format régional",
            "langue d'affichage",
        ],
        uri: "ms-settings:regionlanguage",
    },
    SettingsPageEntry {
        title: "Jeux",
        keywords: &["game bar", "xbox", "mode jeu", "capture de jeu"],
        uri: "ms-settings:gaming-gamebar",
    },
];
