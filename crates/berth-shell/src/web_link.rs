//! The web pages Berth links to, opened in the default browser.
//!
//! It opens nothing beyond the fixed addresses of [`WebLink`], and never waits for
//! the browser.

use crate::shell_open::shell_open;

/// A web page Berth links to from its About page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebLink {
    /// Berth's source code.
    Source,
    /// Berth's release notes.
    Releases,
    /// The form that reports a problem with Berth.
    Issues,
    /// The licence of Open-Meteo, the weather's source.
    OpenMeteo,
    /// The data terms of adsb.lol, the aircraft's source.
    AdsbLol,
    /// adsbdb, the source of the flights' routes.
    Adsbdb,
}

impl WebLink {
    /// The page's address.
    pub fn url(self) -> &'static str {
        match self {
            WebLink::Source => "https://github.com/kl-ledge/berth",
            WebLink::Releases => "https://github.com/kl-ledge/berth/releases",
            WebLink::Issues => "https://github.com/kl-ledge/berth/issues/new/choose",
            WebLink::OpenMeteo => "https://open-meteo.com/en/licence",
            WebLink::AdsbLol => "https://www.adsb.lol/docs/open-data/api",
            WebLink::Adsbdb => "https://www.adsbdb.com",
        }
    }
}

/// Opens `link` in the default browser, without waiting; a refusal is logged.
pub fn open_web_link(link: WebLink) {
    shell_open(link.url(), "link");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_link_has_its_address() {
        for (link, url) in [
            (WebLink::Source, "https://github.com/kl-ledge/berth"),
            (
                WebLink::Releases,
                "https://github.com/kl-ledge/berth/releases",
            ),
            (
                WebLink::Issues,
                "https://github.com/kl-ledge/berth/issues/new/choose",
            ),
            (WebLink::OpenMeteo, "https://open-meteo.com/en/licence"),
            (WebLink::AdsbLol, "https://www.adsb.lol/docs/open-data/api"),
            (WebLink::Adsbdb, "https://www.adsbdb.com"),
        ] {
            assert_eq!(link.url(), url);
        }
    }
}
