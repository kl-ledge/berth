//! The HTTP proxy the websocket goes through, from the same environment
//! variables reqwest reads for the app's HTTPS requests, so that the reading
//! takes the route the sign-in took.
//!
//! `HTTPS_PROXY`, then `ALL_PROXY` (either case, an empty value unset), an
//! `http://` proxy with an optional `user:password@`, and `NO_PROXY` to go
//! direct: `*`, or a domain that matches itself and its subdomains. Through
//! the proxy, the socket opens a tunnel with `CONNECT` before its TLS.

use base64::Engine;

/// An HTTP proxy to open a tunnel through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proxy {
    /// The proxy's host name or address.
    pub host: String,
    /// The proxy's port, 80 when the variable names none.
    pub port: u16,
    /// The `Proxy-Authorization` value, from the variable's `user:password@`.
    pub authorization: Option<String>,
}

/// The proxy to reach `host` on port 443 through, from the variables `var`
/// reads; `None` to go direct (no variable, `NO_PROXY` matches `host`, or a
/// proxy that is not `http://`).
pub fn https_proxy(host: &str, var: impl Fn(&str) -> Option<String>) -> Option<Proxy> {
    let read = |name: &str| {
        var(name)
            .or_else(|| var(&name.to_lowercase()))
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
    };
    if read("NO_PROXY").is_some_and(|list| bypassed(host, &list)) {
        return None;
    }
    parse(&read("HTTPS_PROXY").or_else(|| read("ALL_PROXY"))?)
}

/// Whether the `NO_PROXY` list sends `host` direct.
fn bypassed(host: &str, list: &str) -> bool {
    let host = host.to_ascii_lowercase();
    list.split(',').map(str::trim).any(|entry| {
        let domain = entry.trim_start_matches('.').to_ascii_lowercase();
        entry == "*"
            || (!domain.is_empty() && (host == domain || host.ends_with(&format!(".{domain}"))))
    })
}

/// A proxy variable's value: `[http://][user:password@]host[:port][/]`.
fn parse(value: &str) -> Option<Proxy> {
    let rest = match value.split_once("://") {
        Some((scheme, rest)) if scheme.eq_ignore_ascii_case("http") => rest,
        Some(_) => return None,
        None => value,
    };
    let rest = rest.split('/').next().unwrap_or_default();
    let (userinfo, address) = match rest.rsplit_once('@') {
        Some((userinfo, address)) => (Some(userinfo), address),
        None => (None, rest),
    };
    let (host, port) = match address.rsplit_once(':') {
        Some((host, port)) => (host, port.parse().ok()?),
        None => (address, 80),
    };
    if host.is_empty() {
        return None;
    }
    let authorization = userinfo.map(|userinfo| {
        let credentials = percent_decode(userinfo);
        format!(
            "Basic {}",
            base64::engine::general_purpose::STANDARD.encode(credentials)
        )
    });
    Some(Proxy {
        host: host.to_string(),
        port,
        authorization,
    })
}

/// `%XX` escapes decoded; an incomplete one is kept as written.
fn percent_decode(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes
            .get(i + 1..i + 3)
            .and_then(|pair| std::str::from_utf8(pair).ok())
            .and_then(|pair| u8::from_str_radix(pair, 16).ok());
        match (bytes[i], hex) {
            (b'%', Some(byte)) => {
                out.push(byte);
                i += 3;
            }
            (byte, _) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    out
}

/// The request that opens a tunnel to `host:port` through `proxy`.
pub fn connect_request(proxy: &Proxy, host: &str, port: u16) -> String {
    let authorization = proxy
        .authorization
        .as_ref()
        .map(|value| format!("Proxy-Authorization: {value}\r\n"))
        .unwrap_or_default();
    format!("CONNECT {host}:{port} HTTP/1.1\r\nHost: {host}:{port}\r\n{authorization}\r\n")
}

/// The status code of the proxy's answer to `CONNECT`, from its head;
/// `None` when it is not an HTTP status line.
pub fn connect_status(head: &[u8]) -> Option<u16> {
    let line = head.split(|&byte| byte == b'\n').next()?;
    let line = std::str::from_utf8(line).ok()?;
    let mut parts = line.split_whitespace();
    if !parts.next()?.starts_with("HTTP/1.") {
        return None;
    }
    parts.next()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOST: &str = "websocket.emea-prod.mobilesdk.mercedes-benz.com";

    fn vars(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let pairs: Vec<(String, String)> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |name| {
            pairs
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.clone())
        }
    }

    fn proxy(host: &str, port: u16) -> Option<Proxy> {
        Some(Proxy {
            host: host.into(),
            port,
            authorization: None,
        })
    }

    #[test]
    fn no_variable_goes_direct() {
        assert_eq!(https_proxy(HOST, vars(&[])), None);
    }

    #[test]
    fn https_proxy_is_read_in_either_case() {
        let upper = vars(&[("HTTPS_PROXY", "http://192.0.2.2:3128")]);
        assert_eq!(https_proxy(HOST, upper), proxy("192.0.2.2", 3128));
        let lower = vars(&[("https_proxy", "http://192.0.2.2:3128/")]);
        assert_eq!(https_proxy(HOST, lower), proxy("192.0.2.2", 3128));
    }

    #[test]
    fn all_proxy_is_the_fallback_and_an_empty_value_is_unset() {
        let both = vars(&[("HTTPS_PROXY", " "), ("ALL_PROXY", "proxy.example:8080")]);
        assert_eq!(https_proxy(HOST, both), proxy("proxy.example", 8080));
    }

    #[test]
    fn a_proxy_without_port_is_on_80() {
        let only = vars(&[("HTTPS_PROXY", "http://proxy.example")]);
        assert_eq!(https_proxy(HOST, only), proxy("proxy.example", 80));
    }

    #[test]
    fn a_proxy_that_is_not_http_goes_direct() {
        let socks = vars(&[("HTTPS_PROXY", "socks5://192.0.2.2:1080")]);
        assert_eq!(https_proxy(HOST, socks), None);
    }

    #[test]
    fn credentials_become_a_basic_authorization() {
        let with = vars(&[("HTTPS_PROXY", "http://ana%40ex:p%3Ass@192.0.2.2:3128")]);
        let found = https_proxy(HOST, with).unwrap();
        // base64("ana@ex:p:ss")
        assert_eq!(
            found.authorization.as_deref(),
            Some("Basic YW5hQGV4OnA6c3M=")
        );
        assert_eq!((found.host.as_str(), found.port), ("192.0.2.2", 3128));
    }

    #[test]
    fn no_proxy_sends_a_matching_domain_direct() {
        let proxied = [("HTTPS_PROXY", "http://192.0.2.2:3128")];
        for list in [
            "*",
            ".mercedes-benz.com",
            "mercedes-benz.com",
            "x.lan, MOBILESDK.mercedes-benz.com",
        ] {
            let with = vars(&[proxied[0], ("no_proxy", list)]);
            assert_eq!(https_proxy(HOST, with), None, "{list}");
        }
        let other = vars(&[
            proxied[0],
            ("NO_PROXY", "localhost,.speos.lan,benz.com.example"),
        ]);
        assert_eq!(https_proxy(HOST, other), proxy("192.0.2.2", 3128));
    }

    #[test]
    fn the_connect_request_names_the_host_and_the_credentials() {
        let mut through = proxy("192.0.2.2", 3128).unwrap();
        assert_eq!(
            connect_request(&through, HOST, 443),
            format!("CONNECT {HOST}:443 HTTP/1.1\r\nHost: {HOST}:443\r\n\r\n")
        );
        through.authorization = Some("Basic YQ==".into());
        assert!(connect_request(&through, HOST, 443)
            .ends_with("\r\nProxy-Authorization: Basic YQ==\r\n\r\n"));
    }

    #[test]
    fn the_connect_status_is_read_from_the_head() {
        assert_eq!(
            connect_status(b"HTTP/1.1 200 Connection established\r\n\r\n"),
            Some(200)
        );
        assert_eq!(
            connect_status(b"HTTP/1.0 407 Proxy Authentication Required\r\n"),
            Some(407)
        );
        assert_eq!(connect_status(b"SSH-2.0-OpenSSH\r\n"), None);
        assert_eq!(connect_status(b""), None);
    }
}
