//! The League client's lockfile: where its local API listens and how to log in.

use std::fmt;

/// What the lockfile gives to reach the client's local API.
#[derive(Clone, PartialEq, Eq)]
pub struct Lockfile {
    /// Port the API listens on.
    pub port: u16,
    /// Password for the API's basic authentication.
    pub password: String,
}

impl fmt::Debug for Lockfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Lockfile")
            .field("port", &self.port)
            .finish_non_exhaustive()
    }
}

/// Reads `name:pid:port:password:protocol`; `None` for any other shape.
pub fn parse_lockfile(text: &str) -> Option<Lockfile> {
    let mut parts = text.trim().split(':');
    let _name = parts.next()?;
    let _pid = parts.next()?;
    let port = parts.next()?.parse().ok()?;
    let password = parts.next()?;
    let _protocol = parts.next()?;
    if password.is_empty() || parts.next().is_some() {
        return None;
    }
    Some(Lockfile {
        port,
        password: password.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_lockfile_reads_port_and_password() {
        let lock = parse_lockfile("LeagueClient:1234:51234:secret:https").unwrap();
        assert_eq!(lock.port, 51234);
        assert_eq!(lock.password, "secret");
        assert_eq!(parse_lockfile(""), None);
        assert_eq!(parse_lockfile("a:b"), None);
        assert_eq!(parse_lockfile("a:1:port:secret:https"), None);
    }

    #[test]
    fn lockfile_debug_hides_the_password() {
        let lock = parse_lockfile("LeagueClient:1234:51234:secret:https").unwrap();
        let shown = format!("{lock:?}");
        assert!(!shown.contains("secret"));
        assert!(shown.contains("51234"));
    }
}
