//! The Mercedes me app's websocket: reading the car, and sending it a
//! command and following its status.
//!
//! One connection per reading or command, made and used on the Mercedes
//! source's thread: `tungstenite` on a std `TcpStream`, no async runtime.
//! Every read is bounded by the deadline the caller gives (the stream's read
//! timeout is set to what is left before each read), frames and messages by
//! [`MAX_MESSAGE`], and the socket is closed on drop, so nothing here can
//! hang or grow without bound. Each connection copies the throwaway scripts
//! that read the car and preheated it on the owner's account on 2026-12-18
//! (after ReneNulschDE/mbapi2020, MIT): same URL and headers, same answers to
//! the server's pushes. Frames are decoded and encoded by
//! `berth_core::mercedes`; nothing is parsed twice here.
//!
//! The access token only goes into the handshake's `Authorization` header,
//! marked sensitive. Nothing here logs a token or a frame: each step logs
//! `mercedes: ws <step> -> <status or state>`, with vehicle ids masked, and
//! the errors carry no detail of the request.

use std::io::{self, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::time::{Duration, Instant};

use berth_core::mercedes::{
    ack_assigned_vehicles, ack_capabilities, ack_command, ack_data_change, ack_status,
    connect_request, connect_status, decode_push, https_proxy, mask_id, pending_response, CarState,
    CommandStatus, Proxy, Push, COMMAND_FAILED, COMMAND_FINISHED,
};
use rustls::ClientConfig;
use tungstenite::client::IntoClientRequest;
use tungstenite::handshake::client::Request;
use tungstenite::http::header::AUTHORIZATION;
use tungstenite::protocol::WebSocketConfig;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Connector, HandshakeError, Message, WebSocket};

use crate::log;
use crate::mercedes_http::{session_id, websocket_headers};

const URL: &str = "wss://websocket.emea-prod.mobilesdk.mercedes-benz.com/v2/ws";
const HOST: &str = "websocket.emea-prod.mobilesdk.mercedes-benz.com";
const PORT: u16 = 443;
/// The deadline of a reading (spec, « Relevé »).
pub const READ_TIMEOUT: Duration = Duration::from_secs(30);
/// The deadline of a command, from sending to its final state (spec,
/// « Préchauffage »).
pub const COMMAND_TIMEOUT: Duration = Duration::from_secs(60);
/// The deadline of the TCP connection, then of each read and write of the
/// handshake: the script's `create_connection(..., timeout=10)`.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// The deadline of each write after the handshake: an acknowledgement or a
/// command is a few dozen bytes.
const WRITE_TIMEOUT: Duration = Duration::from_secs(10);
/// How long the close frame may take to leave when the socket is dropped.
const CLOSE_TIMEOUT: Duration = Duration::from_secs(2);
/// How long a command waits for the server's pending-command request before
/// it is sent anyway. The script read the car first, which took a few
/// seconds, and the server asked for the pending commands on the way.
const PENDING_GRACE: Duration = Duration::from_secs(10);
/// The biggest message or frame read. A full status push of one car is a
/// few KiB.
const MAX_MESSAGE: usize = 4 * 1024 * 1024;
/// The biggest answer head a proxy may send to `CONNECT`.
const MAX_PROXY_HEAD: usize = 8 * 1024;

/// Why the websocket failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SocketError {
    /// The handshake was refused with 401 or 403: the access token.
    Unauthorized,
    /// The handshake was refused with 429.
    Throttled,
    /// The network, TLS, another status, or the server closing the socket.
    /// The text carries no detail of the request.
    Io(String),
    /// Nothing came before the deadline.
    Timeout,
}

/// How a command ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandEnd {
    /// The car finished it.
    Finished,
    /// It failed, with these error codes.
    Failed(Vec<String>),
    /// No final state before the deadline.
    TimedOut,
}

/// An open connection to the Mercedes me websocket.
pub struct CarSocket {
    ws: WebSocket<MaybeTlsStream<TcpStream>>,
    /// Whether the server's pending-command request was answered.
    pending_answered: bool,
}

impl CarSocket {
    /// Opens the websocket with the access token `access` and the app version
    /// `app_version` in the spec's headers.
    ///
    /// # Errors
    ///
    /// [`SocketError::Unauthorized`] or [`SocketError::Throttled`] when the
    /// handshake is refused with 401, 403 or 429, [`SocketError::Timeout`]
    /// when the server does not answer in time, [`SocketError::Io`] otherwise.
    pub fn connect(access: &str, app_version: &str) -> Result<CarSocket, SocketError> {
        let request = request(access, app_version, session_id())?;
        let tcp = open().inspect_err(|e| log::line(&format!("mercedes: ws connect -> {e:?}")))?;
        tcp.set_read_timeout(Some(CONNECT_TIMEOUT))
            .and_then(|()| tcp.set_write_timeout(Some(CONNECT_TIMEOUT)))
            .map_err(io_error)?;
        let config = WebSocketConfig::default()
            .max_message_size(Some(MAX_MESSAGE))
            .max_frame_size(Some(MAX_MESSAGE));
        let connector = Connector::Rustls(tls_config()?);
        let ws = match tungstenite::client_tls_with_config(
            request,
            tcp,
            Some(config),
            Some(connector),
        ) {
            Ok((ws, response)) => {
                log::line(&format!(
                    "mercedes: ws connect -> HTTP {}",
                    response.status().as_u16()
                ));
                ws
            }
            Err(HandshakeError::Failure(e)) => {
                let error = handshake_error(e);
                log::line(&format!("mercedes: ws connect -> {error:?}"));
                return Err(error);
            }
            Err(HandshakeError::Interrupted(_)) => {
                log::line("mercedes: ws connect -> Timeout");
                return Err(SocketError::Timeout);
            }
        };
        let socket = CarSocket {
            ws,
            pending_answered: false,
        };
        socket
            .tcp()?
            .set_write_timeout(Some(WRITE_TIMEOUT))
            .map_err(io_error)?;
        Ok(socket)
    }

    /// The TCP stream under the websocket, whose timeouts bound each read
    /// and write.
    fn tcp(&self) -> Result<&TcpStream, SocketError> {
        match self.ws.get_ref() {
            MaybeTlsStream::Plain(tcp) => Ok(tcp),
            MaybeTlsStream::Rustls(tls) => Ok(tls.get_ref()),
            _ => Err(SocketError::Io("no TCP stream".into())),
        }
    }

    /// Reads until the first status push that holds the car, known by any of
    /// `ids` (its FIN and its VIN: the pushes key it by the VIN when the two
    /// differ), applies it to `state` and acknowledges it. The pushes read on
    /// the way are answered and otherwise ignored; a status of another car is
    /// logged with its id masked.
    ///
    /// # Errors
    ///
    /// [`SocketError::Timeout`] when no such push comes within `timeout`,
    /// [`SocketError::Io`] when the socket fails or is closed.
    pub fn read_state(
        &mut self,
        ids: &[&str],
        state: &mut CarState,
        timeout: Duration,
    ) -> Result<(), SocketError> {
        let deadline = Instant::now() + timeout;
        loop {
            let push = self
                .next_push(deadline)
                .inspect_err(|e| log::line(&format!("mercedes: ws status -> {e:?}")))?;
            if let Push::Status { cars, .. } = push {
                if let Some(car) = cars.iter().find(|car| ids.contains(&car.id.as_str())) {
                    state.apply(car);
                    log::line(&format!("mercedes: ws status {} -> read", mask_id(&car.id)));
                    return Ok(());
                }
                for car in &cars {
                    log::line(&format!(
                        "mercedes: ws status {} -> another car",
                        mask_id(&car.id)
                    ));
                }
            }
        }
    }

    /// Sends the command `message`, whose request id is `request_id`, then
    /// follows its status until it finishes or fails, `timeout` at most. The
    /// status pushes of the car (any of `ids`) that come meanwhile are applied to
    /// `state`; every push is answered. The message carries the car's VIN,
    /// not its FIN (spec, « Préchauffage »).
    ///
    /// When the server has not asked for the pending commands yet, the
    /// command waits up to [`PENDING_GRACE`] for that request first: the
    /// script read the car before each command, and its notes say the server
    /// does not pass commands on to an app that has not answered it.
    ///
    /// # Errors
    ///
    /// [`SocketError::Io`] when the socket fails or is closed. A command with
    /// no final state in time is [`CommandEnd::TimedOut`], not an error.
    pub fn command(
        &mut self,
        ids: &[&str],
        message: Vec<u8>,
        request_id: &str,
        timeout: Duration,
        state: &mut CarState,
    ) -> Result<CommandEnd, SocketError> {
        let deadline = Instant::now() + timeout;
        let grace = deadline.min(Instant::now() + PENDING_GRACE);
        while !self.pending_answered {
            match self.next_push(grace) {
                Ok(push) => apply_status(&push, ids, state),
                Err(SocketError::Timeout) => {
                    log::line("mercedes: ws pending request -> not received");
                    break;
                }
                Err(e) => return Err(e),
            }
        }
        self.send(message)
            .inspect_err(|e| log::line(&format!("mercedes: ws command -> {e:?}")))?;
        log::line("mercedes: ws command -> sent");
        loop {
            let push = match self.next_push(deadline) {
                Ok(push) => push,
                Err(SocketError::Timeout) => {
                    log::line("mercedes: ws command -> no final state");
                    return Ok(CommandEnd::TimedOut);
                }
                Err(e) => {
                    log::line(&format!("mercedes: ws command -> {e:?}"));
                    return Err(e);
                }
            };
            apply_status(&push, ids, state);
            if let Push::Command { statuses, .. } = &push {
                for status in statuses.iter().filter(|s| s.request_id == request_id) {
                    log_command(status);
                }
                if let Some(end) = command_end(statuses, request_id) {
                    return Ok(end);
                }
            }
        }
    }

    /// The next push that can be decoded, answered already, read before
    /// `deadline`. Text, ping and pong frames and unreadable pushes are
    /// skipped.
    fn next_push(&mut self, deadline: Instant) -> Result<Push, SocketError> {
        loop {
            let left = deadline
                .checked_duration_since(Instant::now())
                .filter(|left| !left.is_zero())
                .ok_or(SocketError::Timeout)?;
            self.tcp()?.set_read_timeout(Some(left)).map_err(io_error)?;
            let frame = match self.ws.read() {
                Ok(Message::Binary(frame)) => frame,
                Ok(Message::Close(_)) => {
                    return Err(SocketError::Io("closed by the server".into()))
                }
                Ok(_) => continue,
                // The deadline is checked again at the top of the loop.
                Err(tungstenite::Error::Io(e)) if timed_out(&e) => continue,
                Err(e) => return Err(socket_error(e)),
            };
            let Ok(push) = decode_push(&frame) else {
                log::line("mercedes: ws push -> unreadable");
                continue;
            };
            if matches!(push, Push::PendingRequest) {
                self.pending_answered = true;
            }
            log_push(&push);
            for reply in replies(&push) {
                self.send(reply)?;
            }
            return Ok(push);
        }
    }

    fn send(&mut self, bytes: Vec<u8>) -> Result<(), SocketError> {
        match self.ws.send(Message::binary(bytes)) {
            Ok(()) => Ok(()),
            Err(tungstenite::Error::Io(e)) if timed_out(&e) => Err(SocketError::Timeout),
            Err(e) => Err(socket_error(e)),
        }
    }
}

impl Drop for CarSocket {
    fn drop(&mut self) {
        if let Ok(tcp) = self.tcp() {
            let _ = tcp.set_read_timeout(Some(CLOSE_TIMEOUT));
            let _ = tcp.set_write_timeout(Some(CLOSE_TIMEOUT));
        }
        let _ = self.ws.close(None);
        let _ = self.ws.flush();
        if let Ok(tcp) = self.tcp() {
            let _ = tcp.shutdown(Shutdown::Both);
        }
    }
}

/// Applies the status of the car (any of `ids`) that `push` may carry.
fn apply_status(push: &Push, ids: &[&str], state: &mut CarState) {
    if let Push::Status { cars, .. } = push {
        for car in cars.iter().filter(|car| ids.contains(&car.id.as_str())) {
            state.apply(car);
        }
    }
}

/// What the app sends back for `push`, as the script did: the empty list of
/// pending commands, or the acknowledgement with the push's sequence number.
/// mbapi2020 answers the same pushes the same way.
fn replies(push: &Push) -> Vec<Vec<u8>> {
    match push {
        Push::Status { sequence, .. } => vec![ack_status(*sequence)],
        Push::Command { sequence, .. } => vec![ack_command(*sequence)],
        Push::PendingRequest => vec![pending_response()],
        Push::AssignedVehicles => vec![ack_assigned_vehicles()],
        Push::DataChange { sequence } => vec![ack_data_change(*sequence)],
        Push::Capabilities { sequence } => vec![ack_capabilities(*sequence)],
        Push::Other(_) => Vec::new(),
    }
}

/// How the command `request_id` ended, if one of `statuses` is its final
/// state. The statuses of other commands are ignored.
fn command_end(statuses: &[CommandStatus], request_id: &str) -> Option<CommandEnd> {
    statuses
        .iter()
        .filter(|status| status.request_id == request_id)
        .find_map(|status| match status.state {
            COMMAND_FINISHED => Some(CommandEnd::Finished),
            COMMAND_FAILED => Some(CommandEnd::Failed(status.errors.clone())),
            _ => None,
        })
}

/// The name of a `VehicleAPI.CommandState`, as the script printed it.
fn state_name(state: i64) -> &'static str {
    match state {
        1 => "INITIATION",
        2 => "ENQUEUED",
        3 => "PROCESSING",
        4 => "WAITING",
        5 => "FINISHED",
        6 => "FAILED",
        7 => "ACKED_BY_APPTWIN",
        8 => "PIN_VALID",
        9 => "WAKEUP_SENT",
        10 => "WAITING_WAKEUP",
        11 => "WAITING_SYNC",
        12 => "COMMAND_SENT",
        _ => "UNKNOWN",
    }
}

/// The name of a preconditioning `ACP.CommandType`, or its number.
fn kind_name(kind: i64) -> String {
    match kind {
        400 => "PRECONDSTART".into(),
        410 => "PRECONDSTOP".into(),
        other => other.to_string(),
    }
}

/// Logs a state of the command: `mercedes: ws command <type> -> <STATE>`,
/// with the error codes, which are not secrets.
fn log_command(status: &CommandStatus) {
    let mut line = format!(
        "mercedes: ws command {} -> {}",
        kind_name(status.kind),
        state_name(status.state)
    );
    if !status.errors.is_empty() {
        line.push(' ');
        line.push_str(&status.errors.join(", "));
    }
    log::line(&line);
}

/// Logs the pushes that are only answered. Status and command pushes are
/// logged by the step that waits for them.
fn log_push(push: &Push) {
    let name = match push {
        Push::Status { .. } | Push::Command { .. } => return,
        Push::PendingRequest => "pending request",
        Push::AssignedVehicles => "assigned vehicles",
        Push::DataChange { .. } => "data change",
        Push::Capabilities { .. } => "capabilities",
        Push::Other(n) => {
            log::line(&format!("mercedes: ws push {n} -> ignored"));
            return;
        }
    };
    log::line(&format!("mercedes: ws {name} -> answered"));
}

/// The handshake request: the URL and the spec's websocket headers.
fn request(access: &str, version: &str, session: &str) -> Result<Request, SocketError> {
    let mut request = URL.into_client_request().map_err(socket_error)?;
    let headers = websocket_headers(access, version, session);
    if !headers.contains_key(AUTHORIZATION) {
        // `websocket_headers` leaves out a token that cannot be a header.
        return Err(SocketError::Io(
            "the access token is not a header value".into(),
        ));
    }
    request.headers_mut().extend(headers);
    Ok(request)
}

/// The TCP connection to the websocket host, [`CONNECT_TIMEOUT`] per address.
/// The TCP connection to the websocket's host, through the proxy the
/// environment names for it, as the app's HTTPS requests go (reqwest reads
/// the same variables): a workplace network may let nothing out directly.
fn open() -> Result<TcpStream, SocketError> {
    let Some(proxy) = https_proxy(HOST, |name| std::env::var(name).ok()) else {
        return dial(HOST, PORT);
    };
    let mut tcp = dial(&proxy.host, proxy.port)?;
    tcp.set_read_timeout(Some(CONNECT_TIMEOUT))
        .and_then(|()| tcp.set_write_timeout(Some(CONNECT_TIMEOUT)))
        .map_err(io_error)?;
    tunnel(&mut tcp, &proxy, HOST, PORT)
        .inspect(|()| log::line("mercedes: ws proxy -> tunnel open"))?;
    Ok(tcp)
}

/// Asks `proxy`, on `tcp`, for a tunnel to `host:port`, and reads its answer
/// up to the end of its head, so that the stream then carries the tunnel.
fn tunnel(tcp: &mut TcpStream, proxy: &Proxy, host: &str, port: u16) -> Result<(), SocketError> {
    tcp.write_all(connect_request(proxy, host, port).as_bytes())
        .map_err(io_error)?;
    // Byte by byte: nothing past the head may be taken from the TLS to come.
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        if head.len() >= MAX_PROXY_HEAD {
            return Err(SocketError::Io("proxy answer too long".into()));
        }
        match tcp.read(&mut byte).map_err(io_error)? {
            0 => return Err(SocketError::Io("proxy closed the connection".into())),
            _ => head.push(byte[0]),
        }
    }
    match connect_status(&head) {
        Some(200) => Ok(()),
        Some(status) => {
            log::line(&format!("mercedes: ws proxy -> HTTP {status}"));
            Err(SocketError::Io(format!("proxy HTTP {status}")))
        }
        None => Err(SocketError::Io("proxy answer unreadable".into())),
    }
}

/// A TCP connection to `host:port`, to its first address that answers.
fn dial(host: &str, port: u16) -> Result<TcpStream, SocketError> {
    let addresses: Vec<SocketAddr> = (host, port).to_socket_addrs().map_err(io_error)?.collect();
    let mut last = SocketError::Io("no address".into());
    for address in addresses {
        match TcpStream::connect_timeout(&address, CONNECT_TIMEOUT) {
            Ok(tcp) => return Ok(tcp),
            Err(e) => last = io_error(e),
        }
    }
    Err(last)
}

/// The TLS client: the system's root certificates, and aws-lc-rs named
/// explicitly. reqwest and the updater enable both of rustls's providers, so
/// rustls has no process default and its plain `ClientConfig::builder()`
/// (what tungstenite uses without a connector) would panic.
fn tls_config() -> Result<Arc<ClientConfig>, SocketError> {
    let mut roots = rustls::RootCertStore::empty();
    roots.add_parsable_certificates(rustls_native_certs::load_native_certs().certs);
    if roots.is_empty() {
        log::line("mercedes: ws connect -> no root certificate");
        return Err(SocketError::Io("no root certificate".into()));
    }
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| SocketError::Io(e.to_string()))?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(Arc::new(config))
}

/// The error of a refused handshake answered with `status`.
fn refusal(status: u16) -> SocketError {
    match status {
        401 | 403 => SocketError::Unauthorized,
        429 => SocketError::Throttled,
        other => SocketError::Io(format!("HTTP {other}")),
    }
}

fn handshake_error(e: tungstenite::Error) -> SocketError {
    match e {
        tungstenite::Error::Http(response) => refusal(response.status().as_u16()),
        tungstenite::Error::Io(e) if timed_out(&e) => SocketError::Timeout,
        other => socket_error(other),
    }
}

/// A tungstenite error as a [`SocketError`]. An HTTP answer keeps only its
/// status: its body is the server's.
fn socket_error(e: tungstenite::Error) -> SocketError {
    match e {
        tungstenite::Error::Http(response) => refusal(response.status().as_u16()),
        tungstenite::Error::Io(e) => io_error(e),
        other => SocketError::Io(other.to_string()),
    }
}

fn io_error(e: io::Error) -> SocketError {
    if timed_out(&e) {
        SocketError::Timeout
    } else {
        SocketError::Io(e.to_string())
    }
}

/// Whether a read or a write ran out of time: `WouldBlock` on Unix,
/// `TimedOut` on Windows (WSAETIMEDOUT).
fn timed_out(e: &io::Error) -> bool {
    matches!(
        e.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::thread;

    /// A proxy on a local port that reads one request head, answers
    /// `answer`, then sends `after`; returns its port and the request it read.
    fn fake_proxy(answer: &'static str, after: &'static [u8]) -> (u16, thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = thread::spawn(move || {
            let (mut tcp, _) = listener.accept().unwrap();
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                tcp.read_exact(&mut byte).unwrap();
                head.push(byte[0]);
            }
            tcp.write_all(answer.as_bytes()).unwrap();
            tcp.write_all(after).unwrap();
            String::from_utf8(head).unwrap()
        });
        (port, server)
    }

    fn local(port: u16) -> (TcpStream, Proxy) {
        let tcp = TcpStream::connect(("127.0.0.1", port)).unwrap();
        tcp.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let proxy = Proxy {
            host: "127.0.0.1".into(),
            port,
            authorization: None,
        };
        (tcp, proxy)
    }

    #[test]
    fn a_tunnel_asks_for_the_host_and_leaves_what_follows_the_head() {
        let (port, server) = fake_proxy("HTTP/1.1 200 Connection established\r\n\r\n", b"TLS");
        let (mut tcp, proxy) = local(port);
        assert_eq!(tunnel(&mut tcp, &proxy, HOST, PORT), Ok(()));
        let mut rest = [0u8; 3];
        tcp.read_exact(&mut rest).unwrap();
        assert_eq!(&rest, b"TLS");
        let request = server.join().unwrap();
        assert!(request.starts_with(&format!("CONNECT {HOST}:443 HTTP/1.1\r\n")));
    }

    #[test]
    fn a_tunnel_refused_by_the_proxy_is_an_error() {
        let (port, server) = fake_proxy("HTTP/1.1 407 Proxy Authentication Required\r\n\r\n", b"");
        let (mut tcp, proxy) = local(port);
        assert_eq!(
            tunnel(&mut tcp, &proxy, HOST, PORT),
            Err(SocketError::Io("proxy HTTP 407".into()))
        );
        server.join().unwrap();
    }

    fn hex(text: &str) -> Vec<u8> {
        let text = text.trim();
        (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
            .collect()
    }

    macro_rules! fixture {
        ($name:literal) => {
            decode_push(&hex(include_str!(concat!(
                "../../../../crates/berth-core/src/mercedes/fixtures/",
                $name
            ))))
            .unwrap()
        };
    }

    #[test]
    fn replies_for_pushes() {
        assert_eq!(replies(&Push::PendingRequest), [pending_response()]);
        assert_eq!(replies(&fixture!("vsu_charging.hex")), [ack_status(7)]);
        assert_eq!(replies(&fixture!("cmd_finished.hex")), [ack_command(3)]);
        assert_eq!(replies(&Push::Other(5)), Vec::<Vec<u8>>::new());
    }

    #[test]
    fn replies_for_the_pushes_the_script_also_answered() {
        assert_eq!(replies(&fixture!("assigned_vehicles.hex")), [hex("ba0100")]);
        assert_eq!(
            replies(&fixture!("data_change_5.hex")),
            [ack_data_change(5)]
        );
        assert_eq!(
            replies(&fixture!("capabilities_update_6.hex")),
            [ack_capabilities(6)]
        );
    }

    fn statuses(push: Push) -> Vec<CommandStatus> {
        let Push::Command { statuses, .. } = push else {
            panic!("not a command push")
        };
        statuses
    }

    #[test]
    fn a_command_ends_on_its_own_final_state() {
        let rid = "11111111-2222-3333-4444-555555555555";
        assert_eq!(
            command_end(&statuses(fixture!("cmd_processing.hex")), rid),
            None
        );
        assert_eq!(
            command_end(&statuses(fixture!("cmd_finished.hex")), rid),
            Some(CommandEnd::Finished)
        );
        assert_eq!(
            command_end(&statuses(fixture!("cmd_failed.hex")), rid),
            Some(CommandEnd::Failed(
                vec!["RIS_COULD_NOT_SEND_COMMAND".into()]
            ))
        );
        assert_eq!(
            command_end(&statuses(fixture!("cmd_finished.hex")), "another"),
            None
        );
    }

    #[test]
    fn command_states_have_the_script_names() {
        assert_eq!(state_name(7), "ACKED_BY_APPTWIN");
        assert_eq!(state_name(1), "INITIATION");
        assert_eq!(state_name(5), "FINISHED");
        assert_eq!(state_name(6), "FAILED");
        assert_eq!(state_name(0), "UNKNOWN");
        assert_eq!(state_name(99), "UNKNOWN");
        assert_eq!(kind_name(400), "PRECONDSTART");
        assert_eq!(kind_name(410), "PRECONDSTOP");
        assert_eq!(kind_name(1400), "1400");
    }

    #[test]
    fn a_status_keyed_by_the_vin_is_the_cars() {
        // Seen on the owner's account on 2026-12-19: the status pushes carry
        // the VIN, not the FIN, when the two differ.
        let Push::Status { sequence, cars } = fixture!("vsu_charging.hex") else {
            unreachable!()
        };
        let mut by_vin = cars[0].clone();
        by_vin.id = "W1N9N00000TEST001".into();
        let push = Push::Status {
            sequence,
            cars: vec![by_vin.clone()],
        };
        let mut state = CarState::default();
        apply_status(
            &push,
            &["W1N0000000TEST001", "W1N9N00000TEST001"],
            &mut state,
        );
        let mut expected = CarState::default();
        expected.apply(&by_vin);
        assert_eq!(format!("{state:?}"), format!("{expected:?}"));
    }

    #[test]
    fn the_status_of_another_car_is_not_applied() {
        let push = fixture!("vsu_charging.hex");
        let mut state = CarState::default();
        apply_status(&push, &["W1N0000000OTHER1"], &mut state);
        let mut expected = CarState::default();
        assert_eq!(format!("{state:?}"), format!("{expected:?}"));
        apply_status(&push, &["W1N0000000TEST001"], &mut state);
        let Push::Status { cars, .. } = &push else {
            unreachable!()
        };
        expected.apply(&cars[0]);
        assert_eq!(format!("{state:?}"), format!("{expected:?}"));
    }

    #[test]
    fn the_handshake_carries_the_raw_token_to_the_websocket_url() {
        let built = request("token", "1.73.0", "session").unwrap();
        assert_eq!(built.uri().to_string(), URL);
        let auth: Vec<_> = built.headers().get_all("authorization").iter().collect();
        assert_eq!(auth, ["token"]);
        assert!(built.headers()["authorization"].is_sensitive());
        assert_eq!(built.headers()["app-session-id"], "session");
        assert!(built.headers().contains_key("sec-websocket-key"));
        assert!(matches!(
            request("bad\ntoken", "1.73.0", "session"),
            Err(SocketError::Io(_))
        ));
    }

    #[test]
    fn a_refused_handshake_is_told_apart_from_a_busy_server() {
        assert_eq!(refusal(401), SocketError::Unauthorized);
        assert_eq!(refusal(403), SocketError::Unauthorized);
        assert_eq!(refusal(429), SocketError::Throttled);
        assert_eq!(refusal(500), SocketError::Io("HTTP 500".into()));
    }

    #[test]
    fn a_read_timeout_is_a_timeout_on_both_platforms() {
        for kind in [io::ErrorKind::WouldBlock, io::ErrorKind::TimedOut] {
            assert_eq!(io_error(io::Error::from(kind)), SocketError::Timeout);
        }
        assert!(matches!(
            io_error(io::Error::from(io::ErrorKind::ConnectionReset)),
            SocketError::Io(_)
        ));
    }

    #[test]
    fn the_tls_client_builds_without_a_process_provider() {
        assert!(tls_config().is_ok());
    }

    const FIN: &str = "W1N0000000TEST001";
    const RID: &str = "11111111-2222-3333-4444-555555555555";

    fn frame(name: &str) -> Message {
        let text = match name {
            "pending" => include_str!(
                "../../../../crates/berth-core/src/mercedes/fixtures/pending_request.hex"
            ),
            "status" => {
                include_str!("../../../../crates/berth-core/src/mercedes/fixtures/vsu_charging.hex")
            }
            "processing" => include_str!(
                "../../../../crates/berth-core/src/mercedes/fixtures/cmd_processing.hex"
            ),
            "finished" => {
                include_str!("../../../../crates/berth-core/src/mercedes/fixtures/cmd_finished.hex")
            }
            _ => unreachable!(),
        };
        Message::binary(hex(text))
    }

    /// A socket on a plain websocket served on the loopback by `server`,
    /// which gets the accepted socket.
    fn loopback(
        server: impl FnOnce(WebSocket<TcpStream>) + Send + 'static,
    ) -> (CarSocket, std::thread::JoinHandle<()>) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let thread = std::thread::spawn(move || {
            let (tcp, _) = listener.accept().unwrap();
            server(tungstenite::accept(tcp).unwrap());
        });
        let tcp = TcpStream::connect(address).unwrap();
        let (ws, _) = tungstenite::client::client_with_config(
            format!("ws://{address}/v2/ws"),
            MaybeTlsStream::Plain(tcp),
            None,
        )
        .unwrap();
        let socket = CarSocket {
            ws,
            pending_answered: false,
        };
        (socket, thread)
    }

    /// The binary messages the server reads until the client closes.
    fn received(ws: &mut WebSocket<TcpStream>) -> Vec<Vec<u8>> {
        let mut out = Vec::new();
        while let Ok(message) = ws.read() {
            if let Message::Binary(bytes) = message {
                out.push(bytes.to_vec());
            }
        }
        out
    }

    #[test]
    fn a_reading_then_a_command_answer_every_push() {
        let (got, seen) = std::sync::mpsc::channel();
        let (mut socket, server) = loopback(move |mut ws| {
            ws.send(frame("pending")).unwrap();
            ws.send(frame("status")).unwrap();
            // The pending response and the status acknowledgement, then the command.
            let mut before = Vec::new();
            while before.len() < 3 {
                if let Message::Binary(bytes) = ws.read().unwrap() {
                    before.push(bytes.to_vec());
                }
            }
            ws.send(frame("processing")).unwrap();
            ws.send(frame("finished")).unwrap();
            before.extend(received(&mut ws));
            got.send(before).unwrap();
        });
        let mut state = CarState::default();
        socket
            .read_state(&[FIN], &mut state, Duration::from_secs(5))
            .unwrap();
        let command = berth_core::mercedes::start_preheat("W1N9N00000TEST001", RID);
        let end = socket
            .command(
                &[FIN],
                command.clone(),
                RID,
                Duration::from_secs(5),
                &mut state,
            )
            .unwrap();
        assert_eq!(end, CommandEnd::Finished);
        drop(socket);
        server.join().unwrap();
        assert_eq!(
            seen.recv().unwrap(),
            [
                pending_response(),
                ack_status(7),
                command,
                ack_command(2),
                ack_command(3)
            ]
        );
    }

    #[test]
    fn a_silent_server_times_out() {
        let (mut socket, server) = loopback(|mut ws| {
            received(&mut ws);
        });
        let started = Instant::now();
        let mut state = CarState::default();
        let read = socket.read_state(&[FIN], &mut state, Duration::from_millis(300));
        assert_eq!(read, Err(SocketError::Timeout));
        let end = socket.command(&[FIN], vec![1], RID, Duration::from_millis(300), &mut state);
        assert_eq!(end, Ok(CommandEnd::TimedOut));
        assert!(started.elapsed() < Duration::from_secs(3));
        drop(socket);
        server.join().unwrap();
    }
}
