use super::*;

#[test]
fn a_new_window_starts_on_the_requested_page() {
    assert_eq!(
        settings_opening(false, Some(SettingsPage::Widgets)),
        SettingsOpening::Create(SettingsPage::Widgets)
    );
}

#[test]
fn a_new_window_without_a_page_starts_on_appearance() {
    assert_eq!(
        settings_opening(false, None),
        SettingsOpening::Create(SettingsPage::Appearance)
    );
}

#[test]
fn an_open_window_switches_to_the_requested_page() {
    assert_eq!(
        settings_opening(true, Some(SettingsPage::Widgets)),
        SettingsOpening::Show(Some(SettingsPage::Widgets))
    );
}

#[test]
fn page_names_match_the_strings_the_views_use() {
    for (page, name) in [
        (SettingsPage::TopBar, "topbar"),
        (SettingsPage::Windows, "windows"),
        (SettingsPage::Weather, "weather"),
        (SettingsPage::Aircraft, "aircraft"),
        (SettingsPage::Lol, "lol"),
    ] {
        assert_eq!(page.as_str(), name);
        assert_eq!(serde_json::to_string(&page).unwrap(), format!("\"{name}\""));
        assert_eq!(
            serde_json::from_str::<SettingsPage>(&format!("\"{name}\"")).unwrap(),
            page
        );
    }
}

#[test]
fn an_open_window_without_a_page_keeps_its_page() {
    assert_eq!(settings_opening(true, None), SettingsOpening::Show(None));
}
