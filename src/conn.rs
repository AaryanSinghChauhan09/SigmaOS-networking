//! Connection state machine for SigmaOS networking.
use crate::addr::Endpoint;
use std::fmt;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnState {
    Disconnected,
    Connecting,
    Connected,
    Closing,
    Failed,
}

impl fmt::Display for ConnState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            ConnState::Disconnected => "disconnected",
            ConnState::Connecting => "connecting",
            ConnState::Connected => "connected",
            ConnState::Closing => "closing",
            ConnState::Failed => "failed",
        };
        write!(f, "{s}")
    }
}

#[derive(Debug)]
pub enum ConnError {
    InvalidTransition { from: ConnState, to: ConnState },
    AlreadyConnected,
    NotConnected,
    ConnectFailed(String),
    Io(std::io::Error),
}

impl fmt::Display for ConnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConnError::InvalidTransition { from, to } => {
                write!(f, "invalid transition {from} -> {to}")
            }
            ConnError::AlreadyConnected => write!(f, "already connected"),
            ConnError::NotConnected => write!(f, "not connected"),
            ConnError::ConnectFailed(e) => write!(f, "connect failed: {e}"),
            ConnError::Io(e) => write!(f, "i/o error: {e}"),
        }
    }
}

/// A managed connection with explicit state transitions.
/// Separation of Mechanism (state machine) & Policy (application logic).
#[derive(Debug)]
pub struct Connection {
    endpoint: Endpoint,
    state: ConnState,
    bytes_sent: u64,
    bytes_recv: u64,
    stream: Option<TcpStream>,
}

impl Connection {
    pub fn new(endpoint: Endpoint) -> Self {
        Self {
            endpoint,
            state: ConnState::Disconnected,
            bytes_sent: 0,
            bytes_recv: 0,
            stream: None,
        }
    }

    // ── Queries ──────────────────────────────────────────────────────────
    pub fn state(&self) -> ConnState {
        self.state
    }
    pub fn endpoint(&self) -> &Endpoint {
        &self.endpoint
    }
    pub fn is_connected(&self) -> bool {
        self.state == ConnState::Connected
    }
    pub fn bytes_sent(&self) -> u64 {
        self.bytes_sent
    }
    pub fn bytes_recv(&self) -> u64 {
        self.bytes_recv
    }

    // ── Commands ─────────────────────────────────────────────────────────
    pub fn connect(&mut self) -> Result<(), ConnError> {
        match self.state {
            ConnState::Disconnected | ConnState::Failed => {
                self.state = ConnState::Connecting;
                match TcpStream::connect((self.endpoint.host.as_str(), self.endpoint.port)) {
                    Ok(stream) => {
                        // Bound blocking so a dead peer cannot hang callers.
                        let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
                        let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
                        self.stream = Some(stream);
                        self.state = ConnState::Connected;
                        Ok(())
                    }
                    Err(e) => {
                        self.state = ConnState::Failed;
                        Err(ConnError::ConnectFailed(e.to_string()))
                    }
                }
            }
            ConnState::Connected => Err(ConnError::AlreadyConnected),
            other => Err(ConnError::InvalidTransition {
                from: other,
                to: ConnState::Connected,
            }),
        }
    }

    pub fn disconnect(&mut self) -> Result<(), ConnError> {
        if self.state != ConnState::Connected {
            return Err(ConnError::NotConnected);
        }
        self.state = ConnState::Closing;
        self.stream = None; // closes the socket
        self.state = ConnState::Disconnected;
        Ok(())
    }

    /// Send bytes over the live stream; updates `bytes_sent`.
    pub fn send(&mut self, data: &[u8]) -> Result<usize, ConnError> {
        let stream = self.stream.as_mut().ok_or(ConnError::NotConnected)?;
        let n = stream.write(data).map_err(ConnError::Io)?;
        self.bytes_sent += n as u64;
        Ok(n)
    }

    /// Receive up to `buf.len()` bytes; updates `bytes_recv`.
    pub fn recv(&mut self, buf: &mut [u8]) -> Result<usize, ConnError> {
        let stream = self.stream.as_mut().ok_or(ConnError::NotConnected)?;
        let n = stream.read(buf).map_err(ConnError::Io)?;
        self.bytes_recv += n as u64;
        Ok(n)
    }

    pub fn record_send(&mut self, bytes: u64) {
        self.bytes_sent += bytes;
    }

    pub fn record_recv(&mut self, bytes: u64) {
        self.bytes_recv += bytes;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    /// Bind a loopback listener and return (endpoint, listener guard).
    /// The listener's backlog lets `TcpStream::connect` succeed without an
    /// accept thread for connect-only tests.
    fn listener_endpoint() -> (Endpoint, TcpListener) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        (Endpoint::loopback(port), listener)
    }

    #[test]
    fn test_initial_state_is_disconnected() {
        // Arrange / Act
        let conn = Connection::new(Endpoint::loopback(8080));
        // Assert
        assert_eq!(conn.state(), ConnState::Disconnected);
    }

    #[test]
    fn test_connect_changes_state() {
        // Arrange
        let (ep, _listener) = listener_endpoint();
        let mut conn = Connection::new(ep);
        // Act
        conn.connect().unwrap();
        // Assert
        assert!(conn.is_connected());
    }

    #[test]
    fn test_connect_refused_is_failed() {
        // Arrange — port 1 is never listening
        let mut conn = Connection::new(Endpoint::loopback(1));
        // Act
        let result = conn.connect();
        // Assert
        assert!(result.is_err());
        assert_eq!(conn.state(), ConnState::Failed);
    }

    #[test]
    fn test_double_connect_returns_error() {
        // Arrange
        let (ep, _listener) = listener_endpoint();
        let mut conn = Connection::new(ep);
        conn.connect().unwrap();
        // Act
        let result = conn.connect();
        // Assert
        assert!(matches!(result, Err(ConnError::AlreadyConnected)));
    }

    #[test]
    fn test_disconnect_when_not_connected_returns_error() {
        // Arrange
        let mut conn = Connection::new(Endpoint::loopback(8080));
        // Act
        let result = conn.disconnect();
        // Assert
        assert!(matches!(result, Err(ConnError::NotConnected)));
    }

    #[test]
    fn test_disconnect_closes_stream() {
        // Arrange
        let (ep, _listener) = listener_endpoint();
        let mut conn = Connection::new(ep);
        conn.connect().unwrap();
        // Act
        conn.disconnect().unwrap();
        // Assert
        assert_eq!(conn.state(), ConnState::Disconnected);
        assert!(conn.stream.is_none());
    }

    #[test]
    fn test_send_recv_roundtrip() {
        // Arrange — echo server on a thread
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            if let Ok((mut s, _)) = listener.accept() {
                let mut buf = [0u8; 64];
                if let Ok(n) = s.read(&mut buf) {
                    let _ = s.write_all(&buf[..n]);
                }
            }
        });
        let mut conn = Connection::new(Endpoint::loopback(port));
        conn.connect().unwrap();
        // Act
        let sent = conn.send(b"ping").unwrap();
        let mut buf = [0u8; 64];
        let n = conn.recv(&mut buf).unwrap();
        // Assert
        assert_eq!(sent, 4);
        assert_eq!(&buf[..n], b"ping");
        assert_eq!(conn.bytes_sent(), 4);
        assert_eq!(conn.bytes_recv(), 4);
    }

    #[test]
    fn test_send_without_connect_fails() {
        let mut conn = Connection::new(Endpoint::loopback(8080));
        assert!(matches!(conn.send(b"x"), Err(ConnError::NotConnected)));
        assert!(matches!(
            conn.recv(&mut [0u8; 1]),
            Err(ConnError::NotConnected)
        ));
    }

    #[test]
    fn test_bytes_tracking() {
        // Arrange
        let (ep, _listener) = listener_endpoint();
        let mut conn = Connection::new(ep);
        conn.connect().unwrap();
        // Act
        conn.record_send(512);
        conn.record_recv(1024);
        // Assert
        assert_eq!(conn.bytes_sent(), 512);
        assert_eq!(conn.bytes_recv(), 1024);
    }
}
