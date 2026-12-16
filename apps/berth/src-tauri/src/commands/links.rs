//! The web pages the About page links to. Granted to the settings window only
//! (`capabilities/settings.json`).

use berth_shell::WebLink;
use serde::Deserialize;

/// A web page the About page links to, as the view names it: `"source"`, `"releases"`,
/// `"issues"`, `"openMeteo"`, `"adsbLol"` or `"adsbdb"`; anything else, an address
/// included, is rejected by deserialisation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AboutLink {
    /// Berth's source code.
    Source,
    /// Berth's release notes.
    Releases,
    /// The form that reports a problem.
    Issues,
    /// Open-Meteo's licence.
    OpenMeteo,
    /// adsb.lol's data terms.
    AdsbLol,
    /// adsbdb.
    Adsbdb,
}

impl From<AboutLink> for WebLink {
    fn from(link: AboutLink) -> WebLink {
        match link {
            AboutLink::Source => WebLink::Source,
            AboutLink::Releases => WebLink::Releases,
            AboutLink::Issues => WebLink::Issues,
            AboutLink::OpenMeteo => WebLink::OpenMeteo,
            AboutLink::AdsbLol => WebLink::AdsbLol,
            AboutLink::Adsbdb => WebLink::Adsbdb,
        }
    }
}

/// Opens `link` in the default browser, on a blocking task, without waiting for it.
#[tauri::command]
pub async fn open_web_link(link: AboutLink) {
    tauri::async_runtime::spawn_blocking(move || berth_shell::open_web_link(link.into()));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(name: &str) -> Result<AboutLink, serde_json::Error> {
        serde_json::from_value(serde_json::Value::from(name))
    }

    #[test]
    fn links_are_named_in_camel_case() {
        assert_eq!(parse("openMeteo").unwrap(), AboutLink::OpenMeteo);
        assert_eq!(parse("adsbLol").unwrap(), AboutLink::AdsbLol);
    }

    #[test]
    fn an_unknown_link_is_refused() {
        assert!(parse("https://example.com").is_err());
    }
}
