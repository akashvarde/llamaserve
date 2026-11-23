//! Tiny HTTP GET /health (no extra crates). llama-server answers
//! 503 while the model loads and 200 once it accepts requests.

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

/// Where a client should connect: "listen on all interfaces" means localhost for us.
pub fn client_host(host: &str) -> &str {
    match host.trim() {
        "" | "0.0.0.0" => "127.0.0.1",
        "::" | "[::]" => "::1",
        h => h,
    }
}

/// HTTP status of GET /health, or None if nothing answers.
pub fn probe(host: &str, port: u16) -> Option<u16> {
    let host = client_host(host);
    let addr = (host, port).to_socket_addrs().ok()?.next()?;
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_millis(500)).ok()?;
    s.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
    s.set_write_timeout(Some(Duration::from_secs(2))).ok()?;
    write!(
        s,
        "GET /health HTTP/1.1\r\nHost: {host}:{port}\r\nConnection: close\r\n\r\n"
    )
    .ok()?;
    // Read the whole (tiny) reply instead of hanging up after the status line;
    // closing early makes some servers log "connection reset by peer".
    let mut buf = Vec::with_capacity(512);
    let mut chunk = [0u8; 512];
    while buf.len() < 8192 {
        match s.read(&mut chunk) {
            Ok(0) => break, // server closed (Connection: close)
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(_) => break, // timeout etc.: parse what we have
        }
    }
    parse_status(&buf)
}

fn parse_status(head: &[u8]) -> Option<u16> {
    let text = String::from_utf8_lossy(head);
    let mut parts = text.split_whitespace();
    if !parts.next()?.starts_with("HTTP/") {
        return None;
    }
    parts.next()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_status_line() {
        assert_eq!(parse_status(b"HTTP/1.1 200 OK\r\n"), Some(200));
        assert_eq!(parse_status(b"HTTP/1.1 503 Service Unavailable"), Some(503));
        assert_eq!(parse_status(b"garbage"), None);
        assert_eq!(parse_status(b""), None);
    }

    #[test]
    fn wildcard_hosts_map_to_localhost() {
        assert_eq!(client_host("0.0.0.0"), "127.0.0.1");
        assert_eq!(client_host("192.168.1.5"), "192.168.1.5");
    }

    #[test]
    fn nothing_listening_is_none() {
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port(); // listener dropped -> port closed
        assert_eq!(probe("127.0.0.1", port), None);
    }
}
