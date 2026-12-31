//! The links of the Ledge widget: to the local Ledge daemon (its token, read through WSL,
//! and its websocket) and to Ledge Desktop (its executable and the `--open` argument).
//!
//! Nothing here changes Ledge: the daemon is read, and asked once per link for the board it
//! already serves (`openrig.board`); Ledge Desktop is only started with an argument it already
//! reads. The token goes into the handshake's `Authorization`
//! header, marked sensitive, and is never logged.

use std::ffi::OsString;
use std::io::{self, Read};
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tungstenite::client::IntoClientRequest;
use tungstenite::handshake::client::ClientHandshake;
use tungstenite::http::header::{HeaderValue, AUTHORIZATION};
use tungstenite::protocol::WebSocketConfig;
use tungstenite::{HandshakeError, Message, WebSocket};

/// The daemon's websocket: path `/`, a loopback `Host`, no `Origin`.
const DAEMON_URL: &str = "ws://127.0.0.1:47831";
/// The daemon's port, on the IPv4 loopback.
const DAEMON_PORT: u16 = 47831;
/// How long the source waits before it tries again after Ledge was absent or offline.
pub const RETRY: Duration = Duration::from_secs(30);
/// The read timeout of the open link: how often the reader asks whether the kind is still wanted.
pub const READ_STEP: Duration = Duration::from_secs(1);
/// The deadline of the TCP connection, then of each read and write of the handshake.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
/// The deadline of each write once the link is open (the close frame, the pongs).
const WRITE_TIMEOUT: Duration = Duration::from_secs(5);
/// The deadline of the probe of the daemon's port, before any `wsl.exe` runs.
const PROBE_TIMEOUT: Duration = Duration::from_secs(1);
/// How long `wsl.exe` may take to print the token (a cold WSL starts in a few seconds).
const TOKEN_TIMEOUT: Duration = Duration::from_secs(20);
/// The largest message or frame read from the daemon.
const MAX_MESSAGE: usize = 16 << 20;
/// The script `wsl.exe` runs: a fixed command, nothing interpolated.
const TOKEN_SCRIPT: &str = r#"cat "${LEDGE_HOME:-$HOME/.ledge}/token""#;
/// `CREATE_NO_WINDOW`: `wsl.exe` runs without a console window.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Why the daemon could not be read.
#[derive(Debug)]
pub enum LinkError {
    /// `wsl.exe` is not there.
    NoWsl,
    /// WSL answered without a token: the daemon never ran, or the file is not a token.
    NoToken,
    /// The daemon answered the handshake with an HTTP refusal (a wrong token).
    Refused,
    /// Anything else: nothing listens on the port, a timeout, a broken stream.
    Io(io::Error),
}

impl std::fmt::Display for LinkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LinkError::NoWsl => f.write_str("no wsl.exe"),
            LinkError::NoToken => f.write_str("no daemon token"),
            LinkError::Refused => f.write_str("refused by the daemon"),
            LinkError::Io(e) => write!(f, "{e}"),
        }
    }
}

/// Ledge Desktop's executable, `%LOCALAPPDATA%\Ledge Desktop\ledge-desktop.exe`, if it exists.
pub fn desktop_exe() -> Option<PathBuf> {
    let path = desktop_path(std::env::var_os("LOCALAPPDATA")?);
    path.is_file().then_some(path)
}

/// Where Ledge Desktop's executable sits under the local application data folder `local`.
fn desktop_path(local: OsString) -> PathBuf {
    PathBuf::from(local)
        .join("Ledge Desktop")
        .join("ledge-desktop.exe")
}

/// Whether something listens on the daemon's port: a bare TCP connect, closed at once.
/// Runs no `wsl.exe`, so it never starts WSL or the daemon.
///
/// # Errors
///
/// [`LinkError::Io`] when the connect fails: refused, reset (WSL's mirrored networking resets
/// a closed loopback port instead of refusing it) or past [`PROBE_TIMEOUT`].
pub fn probe() -> Result<(), LinkError> {
    let address = SocketAddr::from(([127, 0, 0, 1], DAEMON_PORT));
    let tcp = TcpStream::connect_timeout(&address, PROBE_TIMEOUT).map_err(LinkError::Io)?;
    let _ = tcp.shutdown(Shutdown::Both);
    Ok(())
}

/// Reads the daemon's token from inside WSL, without a window, trimmed.
///
/// # Errors
///
/// [`LinkError::NoWsl`] when `wsl.exe` cannot be found, [`LinkError::NoToken`] when the
/// command fails or prints something that is not a token, [`LinkError::Io`] when it cannot
/// start or runs past its deadline.
pub fn read_token() -> Result<String, LinkError> {
    let mut wsl = Command::new("wsl.exe");
    wsl.args(["--exec", "sh", "-c", TOKEN_SCRIPT])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW);
    let mut child = berth_shell::spawn(&mut wsl).map_err(|e| match e.kind() {
        io::ErrorKind::NotFound => LinkError::NoWsl,
        _ => LinkError::Io(e),
    })?;
    let deadline = Instant::now() + TOKEN_TIMEOUT;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(50)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(LinkError::Io(io::ErrorKind::TimedOut.into()));
            }
            Err(e) => {
                let _ = child.kill();
                return Err(LinkError::Io(e));
            }
        }
    };
    // The token is 65 bytes: it fits the pipe, so the child never waited on a full pipe.
    let mut out = Vec::new();
    if let Some(pipe) = child.stdout.take() {
        pipe.take(4096)
            .read_to_end(&mut out)
            .map_err(LinkError::Io)?;
    }
    token_of(status.success(), &out)
}

/// The token in the read command's output: exactly 64 lowercase hex characters once trimmed.
fn token_of(success: bool, stdout: &[u8]) -> Result<String, LinkError> {
    if !success {
        return Err(LinkError::NoToken);
    }
    match std::str::from_utf8(stdout).map(str::trim) {
        Ok(token)
            if token.len() == 64
                && token
                    .bytes()
                    .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) =>
        {
            Ok(token.to_string())
        }
        _ => Err(LinkError::NoToken),
    }
}

/// The parameters that make Ledge Desktop show the session `id` (an already qualified id),
/// quoted for `ShellExecute`: `--open "{\"kind\":\"session\",\"id\":\"…\"}"`; with no id,
/// none (Ledge Desktop just comes to the front).
///
/// The caller passes an id with no `"`, `\` or control character, as a qualified id is.
pub fn open_args(id: Option<&str>) -> String {
    match id {
        // Inside the quotes, `\"` is a quote of the argument (`CommandLineToArgvW`), so Ledge
        // Desktop reads one argument, `{"kind":"session","id":"…"}`.
        Some(id) => format!(r#"--open "{{\"kind\":\"session\",\"id\":\"{id}\"}}""#),
        None => String::new(),
    }
}

/// The parameters that make Ledge Desktop show the card `id` of the local daemon's Missions
/// board, quoted for `ShellExecute`: `--open "{\"kind\":\"card\",\"machine\":\"local\",\"id\":\"…\"}"`.
/// `local` is Ledge Desktop's own name for the local daemon (`ASKS_MACHINE`).
///
/// The caller passes an id with no `"`, `\` or control character ([`super::missions::safe_id`]).
pub fn open_card_args(id: &str) -> String {
    format!(r#"--open "{{\"kind\":\"card\",\"machine\":\"local\",\"id\":\"{id}\"}}""#)
}

/// The parameters that make Ledge Desktop show the local Missions board: `--open "{\"kind\":\"requests\"}"`.
pub fn open_board_args() -> String {
    r#"--open "{\"kind\":\"requests\"}""#.to_string()
}

/// Now, in UTC with milliseconds (`YYYY-MM-DDTHH:MM:SS.mmmZ`), the form of the daemon's
/// `toISOString`, so that the model can sort times as text.
pub fn utc_now_rfc3339() -> String {
    rfc3339_millis(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default(),
    )
}

/// The UTC time `since` after the Unix epoch, as `YYYY-MM-DDTHH:MM:SS.mmmZ`.
fn rfc3339_millis(since: Duration) -> String {
    let secs = since.as_secs();
    let (year, month, day) = civil_from_days(secs / 86_400);
    let rest = secs % 86_400;
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60,
        since.subsec_millis()
    )
}

/// The proleptic Gregorian date `days` after 1970-01-01, as (year, month, day).
// Source: Howard Hinnant, `civil_from_days`, <https://howardhinnant.github.io/date_algorithms.html>.
fn civil_from_days(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    (year, month, day)
}

/// One step of reading the link.
#[derive(Debug, PartialEq)]
pub enum Frame {
    /// A text message.
    Text(String),
    /// Nothing within the read timeout, or a frame that is not text.
    Idle,
    /// The link is closed or broken.
    Closed,
}

/// A source of frames: the open link, or a script in tests.
pub trait Frames {
    /// Blocks at most about [`READ_STEP`] for the next frame.
    fn next(&mut self) -> Frame;
    /// Sends the text message `text`.
    ///
    /// # Returns
    ///
    /// Whether it went out; a failure shows as [`Frame::Closed`] on the next read.
    fn send(&mut self, text: &str) -> bool;
}

/// The open websocket to the daemon. Dropping it closes the socket.
pub struct Link {
    ws: WebSocket<TcpStream>,
}

/// Opens the daemon's websocket with the token `token`.
///
/// # Errors
///
/// [`LinkError::Refused`] when the daemon refuses the handshake, [`LinkError::NoToken`] when
/// the token cannot be a header value, [`LinkError::Io`] otherwise.
pub fn connect(token: &str) -> Result<Link, LinkError> {
    let mut request = DAEMON_URL
        .into_client_request()
        .map_err(|e| LinkError::Io(io::Error::other(e.to_string())))?;
    let mut bearer =
        HeaderValue::from_str(&format!("Bearer {token}")).map_err(|_| LinkError::NoToken)?;
    bearer.set_sensitive(true);
    request.headers_mut().insert(AUTHORIZATION, bearer);
    let address = SocketAddr::from(([127, 0, 0, 1], DAEMON_PORT));
    let tcp = TcpStream::connect_timeout(&address, CONNECT_TIMEOUT).map_err(LinkError::Io)?;
    tcp.set_read_timeout(Some(CONNECT_TIMEOUT))
        .and_then(|()| tcp.set_write_timeout(Some(CONNECT_TIMEOUT)))
        .map_err(LinkError::Io)?;
    let config = WebSocketConfig::default()
        .max_message_size(Some(MAX_MESSAGE))
        .max_frame_size(Some(MAX_MESSAGE));
    let (ws, _response) = tungstenite::client::client_with_config(request, tcp, Some(config))
        .map_err(handshake_error)?;
    ws.get_ref()
        .set_read_timeout(Some(READ_STEP))
        .and_then(|()| ws.get_ref().set_write_timeout(Some(WRITE_TIMEOUT)))
        .map_err(LinkError::Io)?;
    Ok(Link { ws })
}

/// A failed handshake as a [`LinkError`]; an HTTP answer keeps nothing of the response.
fn handshake_error(e: HandshakeError<ClientHandshake<TcpStream>>) -> LinkError {
    match e {
        HandshakeError::Failure(tungstenite::Error::Http(_)) => LinkError::Refused,
        HandshakeError::Failure(tungstenite::Error::Io(e)) => LinkError::Io(e),
        HandshakeError::Failure(other) => LinkError::Io(io::Error::other(other.to_string())),
        HandshakeError::Interrupted(_) => LinkError::Io(io::ErrorKind::TimedOut.into()),
    }
}

impl Frames for Link {
    fn next(&mut self) -> Frame {
        match self.ws.read() {
            Ok(Message::Text(text)) => Frame::Text(text.as_str().to_owned()),
            Ok(Message::Close(_)) => Frame::Closed,
            Ok(_) => Frame::Idle,
            Err(tungstenite::Error::Io(e)) if timed_out(&e) => Frame::Idle,
            Err(_) => Frame::Closed,
        }
    }

    fn send(&mut self, text: &str) -> bool {
        self.ws.send(Message::text(text.to_owned())).is_ok()
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        let _ = self.ws.close(None);
        let _ = self.ws.flush();
        let _ = self.ws.get_ref().shutdown(Shutdown::Both);
    }
}

/// Whether a read ran out of time: `WouldBlock` on Unix, `TimedOut` on Windows.
fn timed_out(e: &io::Error) -> bool {
    matches!(
        e.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEX: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    #[test]
    fn open_args_quotes_the_target() {
        assert_eq!(
            open_args(Some("local:a%3Ab")),
            r#"--open "{\"kind\":\"session\",\"id\":\"local:a%3Ab\"}""#
        );
        assert_eq!(open_args(None), "");
    }

    #[test]
    fn the_missions_targets_are_quoted_for_ledge_desktop() {
        assert_eq!(
            open_card_args("qitem-1"),
            r#"--open "{\"kind\":\"card\",\"machine\":\"local\",\"id\":\"qitem-1\"}""#
        );
        assert_eq!(open_board_args(), r#"--open "{\"kind\":\"requests\"}""#);
    }

    #[test]
    fn a_token_is_64_lowercase_hex_chars_trimmed() {
        assert_eq!(
            token_of(true, format!("{HEX}\n").as_bytes()).ok(),
            Some(HEX.to_string())
        );
        let upper = HEX.to_uppercase();
        for out in [&b""[..], b"nope", &HEX.as_bytes()[..63], upper.as_bytes()] {
            assert!(matches!(token_of(true, out), Err(LinkError::NoToken)));
        }
        assert!(matches!(
            token_of(false, HEX.as_bytes()),
            Err(LinkError::NoToken)
        ));
    }

    #[test]
    fn utc_times_have_milliseconds_and_a_z() {
        assert_eq!(rfc3339_millis(Duration::ZERO), "1970-01-01T00:00:00.000Z");
        assert_eq!(
            rfc3339_millis(Duration::from_millis(1_766_145_723_045)),
            "2025-12-19T12:02:03.045Z"
        );
        assert_eq!(
            rfc3339_millis(Duration::from_secs(951_782_400)),
            "2000-02-29T00:00:00.000Z"
        );
        assert_eq!(
            rfc3339_millis(Duration::from_millis(4_102_444_799_999)),
            "2099-12-31T23:59:59.999Z"
        );
    }

    #[test]
    fn now_has_the_daemon_form() {
        let now = utc_now_rfc3339();
        let bytes = now.as_bytes();
        assert_eq!(now.len(), 24, "{now}");
        for (at, sep) in [
            (4, b'-'),
            (7, b'-'),
            (10, b'T'),
            (13, b':'),
            (16, b':'),
            (19, b'.'),
            (23, b'Z'),
        ] {
            assert_eq!(bytes[at], sep, "{now}");
        }
        assert!(now.starts_with("20"), "{now}");
    }

    #[test]
    fn ledge_desktop_sits_under_local_app_data() {
        assert_eq!(
            desktop_path(OsString::from(r"C:\Users\a\AppData\Local")),
            PathBuf::from(r"C:\Users\a\AppData\Local\Ledge Desktop\ledge-desktop.exe")
        );
    }
}
