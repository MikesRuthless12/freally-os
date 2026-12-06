// SPDX-License-Identifier: AGPL-3.0-only
//! HTTP/1.1 (just enough for `/json/*` and the WebSocket upgrade), WebSocket
//! framing (RFC 6455) for both ends, and a CDP connection on top. Host only.

use fjson::Value;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::TcpStream;

pub mod qmp;

/// The GUID RFC 6455 § 1.3 appends to the client's key.
const WS_GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
/// Messages larger than this are refused (a screenshot is a few MB).
pub const MAX_MESSAGE: usize = 64 << 20;

/// An HTTP request line and its headers.
#[derive(Debug)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub headers: Vec<(String, String)>,
}

impl Request {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }
}

/// Reads a request's head (no body: `/json/*` and upgrades have none).
pub fn read_request(r: &mut impl BufRead) -> io::Result<Request> {
    let mut line = String::new();
    r.read_line(&mut line)?;
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or_default().to_string();
    let path = parts.next().unwrap_or_default().to_string();
    let mut headers = Vec::new();
    loop {
        let mut h = String::new();
        if r.read_line(&mut h)? == 0 || h.trim().is_empty() {
            break;
        }
        if headers.len() > 64 || h.len() > 8192 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "headers too large"));
        }
        if let Some((k, v)) = h.split_once(':') {
            headers.push((k.trim().to_string(), v.trim().to_string()));
        }
    }
    Ok(Request { method, path, headers })
}

pub fn respond(w: &mut impl Write, status: &str, content_type: &str, body: &[u8]) -> io::Result<()> {
    write!(
        w,
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    w.write_all(body)?;
    w.flush()
}

/// `Sec-WebSocket-Accept` for a client key (RFC 6455 § 4.2.2).
pub fn accept_key(key: &str) -> String {
    let mut s = String::from(key.trim());
    s.push_str(WS_GUID);
    fjson::base64::encode(&fcrypto::sha1::sha1_for_websocket_handshake_only(s.as_bytes()))
}

/// One WebSocket connection. A client masks what it sends; a server doesn't.
pub struct WebSocket {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
    is_client: bool,
    mask_state: u64,
}

pub enum Message {
    Text(String),
    Binary(Vec<u8>),
    Close,
}

impl WebSocket {
    /// Completes the server side of the handshake for `req`, read from `reader`.
    pub fn accept(reader: BufReader<TcpStream>, req: &Request) -> io::Result<WebSocket> {
        let key =
            req.header("Sec-WebSocket-Key").ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "no key"))?;
        let mut writer = reader.get_ref().try_clone()?;
        write!(
            writer,
            "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {}\r\n\r\n",
            accept_key(key)
        )?;
        writer.flush()?;
        Ok(WebSocket { reader, writer, is_client: false, mask_state: 0 })
    }

    /// Connects to `ws://host:port/path` as a client.
    pub fn connect(host_port: &str, path: &str) -> io::Result<WebSocket> {
        let stream = TcpStream::connect(host_port)?;
        stream.set_nodelay(true)?;
        stream.set_read_timeout(Some(std::time::Duration::from_secs(60)))?;
        let mut writer = stream.try_clone()?;
        let mut seed = [0u8; 16];
        // The key and the masks only need to be unpredictable to a proxy; this is
        // the host's own loopback, but read the OS's randomness anyway.
        if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
            let _ = f.read_exact(&mut seed);
        }
        let key = fjson::base64::encode(&seed);
        write!(
            writer,
            "GET {path} HTTP/1.1\r\nHost: {host_port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n"
        )?;
        writer.flush()?;
        let mut reader = BufReader::new(stream);
        let mut status = String::new();
        reader.read_line(&mut status)?;
        if !status.contains(" 101 ") {
            return Err(io::Error::new(io::ErrorKind::InvalidData, format!("not upgraded: {}", status.trim())));
        }
        let mut accepted = None;
        loop {
            let mut h = String::new();
            if reader.read_line(&mut h)? == 0 || h.trim().is_empty() {
                break;
            }
            if let Some((k, v)) = h.split_once(':')
                && k.trim().eq_ignore_ascii_case("Sec-WebSocket-Accept")
            {
                accepted = Some(v.trim().to_string());
            }
        }
        if accepted.as_deref() != Some(accept_key(&key).as_str()) {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "wrong Sec-WebSocket-Accept"));
        }
        let mask_state = u64::from_le_bytes(seed[..8].try_into().unwrap_or([7; 8])) | 1;
        Ok(WebSocket { reader, writer, is_client: true, mask_state })
    }

    fn next_mask(&mut self) -> [u8; 4] {
        let mut x = self.mask_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.mask_state = x;
        (x as u32).to_le_bytes()
    }

    fn send_frame(&mut self, opcode: u8, payload: &[u8]) -> io::Result<()> {
        let mut head = Vec::with_capacity(14);
        head.push(0x80 | opcode);
        let mask_bit = if self.is_client { 0x80 } else { 0 };
        match payload.len() {
            n if n < 126 => head.push(mask_bit | n as u8),
            n if n <= 0xFFFF => {
                head.push(mask_bit | 126);
                head.extend_from_slice(&(n as u16).to_be_bytes());
            }
            n => {
                head.push(mask_bit | 127);
                head.extend_from_slice(&(n as u64).to_be_bytes());
            }
        }
        if self.is_client {
            let m = self.next_mask();
            head.extend_from_slice(&m);
            let masked: Vec<u8> = payload.iter().enumerate().map(|(i, b)| b ^ m[i % 4]).collect();
            self.writer.write_all(&head)?;
            self.writer.write_all(&masked)?;
        } else {
            self.writer.write_all(&head)?;
            self.writer.write_all(payload)?;
        }
        self.writer.flush()
    }

    pub fn send_text(&mut self, text: &str) -> io::Result<()> {
        self.send_frame(0x1, text.as_bytes())
    }

    /// Sends a close frame (RFC 6455 § 5.5.1).
    pub fn close(&mut self) -> io::Result<()> {
        self.send_frame(0x8, &[])
    }

    /// The next whole message (fragments joined; pings answered).
    pub fn recv(&mut self) -> io::Result<Message> {
        let mut data = Vec::new();
        let mut first_op = None;
        loop {
            let mut h = [0u8; 2];
            self.reader.read_exact(&mut h)?;
            let fin = h[0] & 0x80 != 0;
            let op = h[0] & 0x0F;
            let masked = h[1] & 0x80 != 0;
            let mut len = (h[1] & 0x7F) as u64;
            if len == 126 {
                let mut b = [0u8; 2];
                self.reader.read_exact(&mut b)?;
                len = u16::from_be_bytes(b) as u64;
            } else if len == 127 {
                let mut b = [0u8; 8];
                self.reader.read_exact(&mut b)?;
                len = u64::from_be_bytes(b);
            }
            if data.len() as u64 + len > MAX_MESSAGE as u64 {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "message too large"));
            }
            // RFC 6455 § 5.1: clients must mask, servers must not.
            if masked == self.is_client {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "wrong masking"));
            }
            let mut mask = [0u8; 4];
            if masked {
                self.reader.read_exact(&mut mask)?;
            }
            let mut payload = vec![0u8; len as usize];
            self.reader.read_exact(&mut payload)?;
            if masked {
                for (i, b) in payload.iter_mut().enumerate() {
                    *b ^= mask[i % 4];
                }
            }
            match op {
                0x8 => {
                    let _ = self.send_frame(0x8, &[]);
                    return Ok(Message::Close);
                }
                0x9 => {
                    self.send_frame(0xA, &payload)?;
                    continue;
                }
                0xA => continue,
                0x0..=0x2 => {
                    if op != 0 {
                        first_op = Some(op);
                    }
                    data.extend_from_slice(&payload);
                    if fin {
                        return Ok(match first_op {
                            Some(0x2) => Message::Binary(data),
                            _ => Message::Text(
                                String::from_utf8(data)
                                    .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "text isn't UTF-8"))?,
                            ),
                        });
                    }
                }
                _ => return Err(io::Error::new(io::ErrorKind::InvalidData, "unknown opcode")),
            }
        }
    }
}

/// The methods cdpd serves (TASK-063): cdp-host hands them to it through
/// the test door; a runner given cdpd's own port sends them there (TASK-184).
pub fn cdpd_serves(m: &str) -> bool {
    m.starts_with("DOM.")
        || m.starts_with("Accessibility.")
        || m == "Log.read"
        || m == "Performance.getMetrics"
        || m == "Target.getTargets"
        || matches!(
            m,
            "Freally.getBootTimeline"
                | "Freally.getProcesses"
                | "Freally.getFaults"
                | "Freally.getManifest"
                | "Freally.readBack"
                | "Freally.inventory"
                | "Freally.nodeAt"
                | "Freally.focusedNode"
                | "Freally.ordinals"
        )
}

/// A CDP client: `call` sends `{id, method, params}` and waits for its reply.
pub struct Cdp {
    ws: WebSocket,
    next_id: i64,
    /// Events that arrived while waiting for a reply (the newest 10,000).
    events: Vec<Value>,
}

impl Drop for Cdp {
    fn drop(&mut self) {
        let _ = self.ws.close();
    }
}

impl Cdp {
    /// Connects to the first page target `/json/list` gives at `host_port`
    /// (a browser also lists targets of its own, such as its omnibox popup,
    /// which never answer a page's methods). A reply that takes over 60 s is an
    /// error, never a hang.
    pub fn connect(host_port: &str) -> io::Result<Cdp> {
        let list = http_get(host_port, "/json/list")?;
        let v = fjson::parse(&list)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("/json/list: {e:?}")))?;
        let url = v
            .as_array()
            .and_then(|a| a.iter().find(|t| t.get("type").and_then(Value::as_str) == Some("page")))
            .and_then(|t| t.get("webSocketDebuggerUrl"))
            .and_then(Value::as_str)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "no page target"))?;
        let rest = url.strip_prefix("ws://").ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "not ws://"))?;
        let (hp, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
        Ok(Cdp { ws: WebSocket::connect(hp, path)?, next_id: 1, events: Vec::new() })
    }

    /// Connects straight to the WebSocket at `host_port` and `path`: an
    /// endpoint with no `/json/list`, as cdpd's own port (TASK-184).
    pub fn connect_ws(host_port: &str, path: &str) -> io::Result<Cdp> {
        Ok(Cdp { ws: WebSocket::connect(host_port, path)?, next_id: 1, events: Vec::new() })
    }

    /// The events that arrived since the last time, oldest first.
    pub fn take_events(&mut self) -> Vec<Value> {
        core::mem::take(&mut self.events)
    }

    /// Calls `method`; `Err` carries CDP's error message.
    pub fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.exchange(method, params).unwrap_or_else(|e| Err(e.to_string()))
    }

    /// As [`Cdp::call`], with the connection's failure apart from the
    /// method's: `Err` when the connection failed (closed, reset, silent for
    /// 60 s), `Ok(Err)` when the method did.
    pub fn exchange(&mut self, method: &str, params: Value) -> io::Result<Result<Value, String>> {
        let id = self.next_id;
        self.next_id += 1;
        let msg = Value::obj([("id", id.into()), ("method", method.into()), ("params", params)]);
        let trace = std::env::var_os("FREALLY_CDP_TRACE").is_some();
        if trace {
            eprintln!("cdp → {id} {method}");
        }
        self.ws.send_text(&msg.to_json())?;
        loop {
            match self.ws.recv()? {
                Message::Text(t) => {
                    let v = match fjson::parse(&t) {
                        Ok(v) => v,
                        Err(e) => return Ok(Err(format!("bad reply: {e:?}"))),
                    };
                    if v.get("id").and_then(Value::as_i64) != Some(id) {
                        // An event is kept for `take_events`; another call's reply is dropped.
                        if v.get("method").is_some() {
                            if self.events.len() >= 10_000 {
                                self.events.remove(0);
                            }
                            self.events.push(v);
                        }
                        continue;
                    }
                    if trace {
                        eprintln!("cdp ← {id}");
                    }
                    if let Some(e) = v.get("error") {
                        return Ok(Err(e.get("message").and_then(Value::as_str).unwrap_or("error").to_string()));
                    }
                    return Ok(Ok(v.get("result").cloned().unwrap_or(Value::Obj(Vec::new()))));
                }
                Message::Binary(_) => continue,
                Message::Close => {
                    return Err(io::Error::new(io::ErrorKind::ConnectionAborted, "the connection closed"));
                }
            }
        }
    }
}

/// A plain HTTP GET of `path`; the body as text. Reads exactly the body's
/// `Content-Length` when the server gives one (a browser's DevTools server
/// keeps the connection open whatever `Connection: close` asks), else to the
/// end; a server silent for 10 s is an error, never a hang.
pub fn http_get(host_port: &str, path: &str) -> io::Result<String> {
    let s = TcpStream::connect(host_port)?;
    s.set_read_timeout(Some(std::time::Duration::from_secs(10)))?;
    let mut w = s.try_clone()?;
    write!(w, "GET {path} HTTP/1.1\r\nHost: {host_port}\r\nConnection: close\r\n\r\n")?;
    let mut r = BufReader::new(s);
    let mut status = String::new();
    r.read_line(&mut status)?;
    let mut length = None;
    loop {
        let mut h = String::new();
        if r.read_line(&mut h)? == 0 || h.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = h.split_once(':')
            && k.trim().eq_ignore_ascii_case("Content-Length")
        {
            length = v.trim().parse::<usize>().ok();
        }
    }
    let mut body = Vec::new();
    match length {
        Some(n) => {
            body.resize(n, 0);
            r.read_exact(&mut body)?;
        }
        None => {
            r.read_to_end(&mut body)?;
        }
    }
    if !status.starts_with("HTTP/1.1 200") {
        return Err(io::Error::other(status.trim().to_string()));
    }
    String::from_utf8(body).map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "a body that isn't UTF-8"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc_6455_accept_key_example() {
        // RFC 6455 § 1.3's worked example.
        assert_eq!(accept_key("dGhlIHNhbXBsZSBub25jZQ=="), "s3pPLMBiTxaQ9kYGzzhZRbK+xOo=");
    }
}
