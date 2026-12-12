use crate::matrix::Matrix;
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::thread;
use std::time::{Duration, Instant};

const UI_HTML: &str = include_str!("ui.html");
const MAX_HEADER_BYTES: usize = 16 * 1024;
const MAX_BODY_BYTES: usize = 1024 * 1024;
const SOCKET_TIMEOUT: Duration = Duration::from_secs(5);

/// A pure-stdlib HTTP/1.1 server hosting the Matrix Calculator Web UI and calculation API.
pub struct MatrixServer {
    listener: TcpListener,
}

impl MatrixServer {
    /// Binds the server to `addr` (e.g. `"127.0.0.1:8080"` or `"127.0.0.1:0"`).
    pub fn bind(addr: &str) -> io::Result<Self> {
        let listener = TcpListener::bind(addr)?;
        Ok(Self { listener })
    }

    /// Returns the bound local socket address.
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    /// Accepts and handles a single incoming connection synchronously.
    pub fn accept_one(&self) -> io::Result<()> {
        let (stream, _) = self.listener.accept()?;
        handle_connection(stream);
        Ok(())
    }

    /// Accepts and handles incoming connections indefinitely, spawning a thread per request.
    pub fn serve(self) -> io::Result<()> {
        for stream in self.listener.incoming() {
            match stream {
                Ok(stream) => {
                    thread::spawn(move || {
                        handle_connection(stream);
                    });
                }
                Err(err) => {
                    eprintln!("Connection accept error: {err}");
                }
            }
        }
        Ok(())
    }
}

/// Starts the Matrix Calculator Web UI HTTP server on `host:port`, optionally opening a browser.
pub fn serve_ui(host: &str, port: u16, port_explicit: bool, open_browser: bool) -> io::Result<()> {
    let addr = format!("{host}:{port}");
    let server = match MatrixServer::bind(&addr) {
        Ok(srv) => srv,
        Err(err) if err.kind() == io::ErrorKind::AddrInUse && !port_explicit => {
            MatrixServer::bind(&format!("{host}:0"))?
        }
        Err(err) => return Err(err),
    };
    let bound = server.local_addr()?;
    let url = if host == "0.0.0.0" || host == "::" || host == "[::]" {
        format!("http://127.0.0.1:{}", bound.port())
    } else {
        format!("http://{bound}")
    };
    println!("Matrix Calculator Web UI listening on {url}");
    println!("Press Ctrl+C or close this window to stop.");
    if open_browser {
        open_in_browser(&url);
    }
    server.serve()
}

fn open_in_browser(url: &str) {
    if !url.starts_with("http://") {
        return;
    }

    #[cfg(target_os = "windows")]
    let launch = std::process::Command::new("cmd")
        .args(["/C", "start", "", url])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();

    #[cfg(target_os = "macos")]
    let launch = std::process::Command::new("open")
        .arg(url)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();

    #[cfg(all(unix, not(target_os = "macos")))]
    let launch = std::process::Command::new("xdg-open")
        .arg(url)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();

    #[cfg(not(any(target_os = "windows", unix)))]
    let launch: io::Result<std::process::Child> = Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "browser launch unsupported on this platform",
    ));

    if let Err(err) = launch {
        eprintln!("Note: could not open browser automatically ({err}). Open {url} manually.");
    }
}

/// Handles a single HTTP/1.1 request and closes the connection cleanly.
pub fn handle_connection(mut stream: TcpStream) {
    let _ = stream.set_read_timeout(Some(SOCKET_TIMEOUT));
    let _ = stream.set_write_timeout(Some(SOCKET_TIMEOUT));

    match read_http_request(&mut stream) {
        Ok(req) => {
            let path = req.target.split('?').next().unwrap_or(&req.target);
            match (req.method.as_str(), path) {
                ("GET", "/") | ("GET", "/index.html") => {
                    let _ = write_response(
                        &mut stream,
                        "200 OK",
                        "text/html; charset=utf-8",
                        &[],
                        UI_HTML.as_bytes(),
                    );
                }
                (_, "/") | (_, "/index.html") => {
                    let body = r#"{"ok":false,"error":"method not allowed"}"#;
                    let _ = write_response(
                        &mut stream,
                        "405 Method Not Allowed",
                        "application/json",
                        &[("Allow", "GET")],
                        body.as_bytes(),
                    );
                }
                ("GET", "/api/health") => {
                    let body = r#"{"status":"ok","engine":"rust"}"#;
                    let _ = write_response(
                        &mut stream,
                        "200 OK",
                        "application/json",
                        &[],
                        body.as_bytes(),
                    );
                }
                (_, "/api/health") => {
                    let body = r#"{"ok":false,"error":"method not allowed"}"#;
                    let _ = write_response(
                        &mut stream,
                        "405 Method Not Allowed",
                        "application/json",
                        &[("Allow", "GET")],
                        body.as_bytes(),
                    );
                }
                ("OPTIONS", "/api/calculate") => {
                    let _ = write_response(
                        &mut stream,
                        "204 No Content",
                        "text/plain; charset=utf-8",
                        &[
                            ("Allow", "POST, OPTIONS"),
                            ("Access-Control-Allow-Origin", "*"),
                            ("Access-Control-Allow-Methods", "GET, POST, OPTIONS"),
                            ("Access-Control-Allow-Headers", "Content-Type"),
                        ],
                        &[],
                    );
                }
                ("POST", "/api/calculate") => {
                    let body_str = match std::str::from_utf8(&req.body) {
                        Ok(s) => s,
                        Err(_) => {
                            let err = r#"{"ok":false,"error":"request body must be valid UTF-8"}"#;
                            let _ = write_response(
                                &mut stream,
                                "400 Bad Request",
                                "application/json",
                                &[("Access-Control-Allow-Origin", "*")],
                                err.as_bytes(),
                            );
                            return;
                        }
                    };
                    match calculate_json(body_str) {
                        Ok(json) => {
                            let _ = write_response(
                                &mut stream,
                                "200 OK",
                                "application/json",
                                &[("Access-Control-Allow-Origin", "*")],
                                json.as_bytes(),
                            );
                        }
                        Err(msg) => {
                            let json = format!(r#"{{"ok":false,"error":"{}"}}"#, json_escape(&msg));
                            let _ = write_response(
                                &mut stream,
                                "400 Bad Request",
                                "application/json",
                                &[("Access-Control-Allow-Origin", "*")],
                                json.as_bytes(),
                            );
                        }
                    }
                }
                (_, "/api/calculate") => {
                    let body = r#"{"ok":false,"error":"method not allowed"}"#;
                    let _ = write_response(
                        &mut stream,
                        "405 Method Not Allowed",
                        "application/json",
                        &[("Allow", "POST, OPTIONS")],
                        body.as_bytes(),
                    );
                }
                _ => {
                    if path.starts_with("/api/") {
                        let body = r#"{"ok":false,"error":"not found"}"#;
                        let _ = write_response(
                            &mut stream,
                            "404 Not Found",
                            "application/json",
                            &[],
                            body.as_bytes(),
                        );
                    } else {
                        let _ = write_response(
                            &mut stream,
                            "404 Not Found",
                            "text/plain; charset=utf-8",
                            &[],
                            b"Not Found",
                        );
                    }
                }
            }
        }
        Err(HttpReadError::TooLarge) => {
            let body = r#"{"ok":false,"error":"payload too large"}"#;
            let _ = write_response(
                &mut stream,
                "413 Payload Too Large",
                "application/json",
                &[],
                body.as_bytes(),
            );
        }
        Err(HttpReadError::BadRequest(msg)) => {
            let body = format!(r#"{{"ok":false,"error":"{}"}}"#, json_escape(&msg));
            let _ = write_response(
                &mut stream,
                "400 Bad Request",
                "application/json",
                &[],
                body.as_bytes(),
            );
        }
        Err(HttpReadError::ClosedOrIo) => {}
    }
}

struct HttpRequest {
    method: String,
    target: String,
    body: Vec<u8>,
}

enum HttpReadError {
    ClosedOrIo,
    BadRequest(String),
    TooLarge,
}

fn find_header_end(buf: &[u8]) -> Option<(usize, usize)> {
    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
        return Some((pos, pos + 4));
    }
    if let Some(pos) = buf.windows(2).position(|w| w == b"\n\n") {
        return Some((pos, pos + 2));
    }
    None
}

fn read_http_request(stream: &mut TcpStream) -> Result<HttpRequest, HttpReadError> {
    let mut buf = Vec::with_capacity(2048);
    let mut chunk = [0u8; 2048];
    let (header_end, body_start) = loop {
        if let Some(bounds) = find_header_end(&buf) {
            break bounds;
        }
        if buf.len() >= MAX_HEADER_BYTES {
            return Err(HttpReadError::BadRequest(
                "HTTP header section exceeds limit".to_string(),
            ));
        }
        let n = stream
            .read(&mut chunk)
            .map_err(|_| HttpReadError::ClosedOrIo)?;
        if n == 0 {
            return Err(HttpReadError::ClosedOrIo);
        }
        buf.extend_from_slice(&chunk[..n]);
    };

    let header_str = std::str::from_utf8(&buf[..header_end])
        .map_err(|_| HttpReadError::BadRequest("invalid UTF-8 in HTTP headers".to_string()))?;
    let mut lines = header_str.lines();
    let request_line = lines
        .next()
        .ok_or_else(|| HttpReadError::BadRequest("empty HTTP request".to_string()))?;
    let mut req_parts = request_line.split_whitespace();
    let method = req_parts
        .next()
        .ok_or_else(|| HttpReadError::BadRequest("missing HTTP method".to_string()))?
        .to_ascii_uppercase();
    let target = req_parts
        .next()
        .ok_or_else(|| HttpReadError::BadRequest("missing HTTP target".to_string()))?
        .to_string();
    let version = req_parts
        .next()
        .ok_or_else(|| HttpReadError::BadRequest("missing HTTP version".to_string()))?;
    if !version.starts_with("HTTP/") {
        return Err(HttpReadError::BadRequest(
            "invalid HTTP version".to_string(),
        ));
    }

    let mut content_length: usize = 0;
    for line in lines {
        if line.is_empty() {
            continue;
        }
        if let Some((name, val)) = line.split_once(':') {
            if name.trim().eq_ignore_ascii_case("content-length") {
                content_length = val.trim().parse::<usize>().map_err(|_| {
                    HttpReadError::BadRequest("invalid Content-Length header".to_string())
                })?;
            }
        }
    }

    if content_length > MAX_BODY_BYTES {
        return Err(HttpReadError::TooLarge);
    }

    let mut body = Vec::with_capacity(content_length);
    let initial = &buf[body_start..];
    let take_initial = initial.len().min(content_length);
    body.extend_from_slice(&initial[..take_initial]);

    while body.len() < content_length {
        let remaining = content_length - body.len();
        let to_read = remaining.min(chunk.len());
        let n = stream
            .read(&mut chunk[..to_read])
            .map_err(|_| HttpReadError::ClosedOrIo)?;
        if n == 0 {
            return Err(HttpReadError::BadRequest(
                "unexpected EOF reading request body".to_string(),
            ));
        }
        body.extend_from_slice(&chunk[..n]);
    }

    Ok(HttpRequest {
        method,
        target,
        body,
    })
}

fn write_response(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    extra_headers: &[(&str, &str)],
    body: &[u8],
) -> io::Result<()> {
    let mut header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    for (k, v) in extra_headers {
        header.push_str(&format!("{k}: {v}\r\n"));
    }
    header.push_str("\r\n");

    stream.write_all(header.as_bytes())?;
    if !body.is_empty() {
        stream.write_all(body)?;
    }
    stream.flush()
}

/// Executes a matrix calculation described as a JSON object string and returns a JSON response string.
pub fn calculate_json(body: &str) -> Result<String, String> {
    let root = parse_json(body)?;
    let obj = root
        .as_object()
        .ok_or_else(|| "request body must be a JSON object".to_string())?;

    let op = get_field(obj, "op")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "missing or invalid 'op' field".to_string())?;

    let a_val = get_field(obj, "a").ok_or_else(|| "missing 'a' matrix".to_string())?;
    let a = json_to_matrix(a_val, "a")?;

    let started = Instant::now();
    let result = match op {
        "add" => {
            let b_val = get_field(obj, "b").ok_or_else(|| "missing 'b' matrix".to_string())?;
            let b = json_to_matrix(b_val, "b")?;
            a.add(&b).map_err(|e| e.to_string())?
        }
        "sub" => {
            let b_val = get_field(obj, "b").ok_or_else(|| "missing 'b' matrix".to_string())?;
            let b = json_to_matrix(b_val, "b")?;
            a.sub(&b).map_err(|e| e.to_string())?
        }
        "mul" => {
            let b_val = get_field(obj, "b").ok_or_else(|| "missing 'b' matrix".to_string())?;
            let b = json_to_matrix(b_val, "b")?;
            a.mul(&b).map_err(|e| e.to_string())?
        }
        "scale" => {
            let scalar = get_field(obj, "scalar")
                .and_then(|v| v.as_f64())
                .ok_or_else(|| "missing or invalid 'scalar' number".to_string())?;
            a.scale(scalar).map_err(|e| e.to_string())?
        }
        "transpose" => a.transpose(),
        other => {
            return Err(format!(
                "unsupported operation {:?}: expected add, sub, mul, scale, or transpose",
                other
            ));
        }
    };
    let elapsed_us = started.elapsed().as_micros();

    Ok(matrix_to_json_response(&result, elapsed_us))
}

fn json_to_matrix(val: &JsonValue, label: &str) -> Result<Matrix, String> {
    let rows_arr = val
        .as_array()
        .ok_or_else(|| format!("matrix '{label}' must be an array of rows"))?;
    let mut rows = Vec::with_capacity(rows_arr.len());
    for (r_idx, row_val) in rows_arr.iter().enumerate() {
        let cells = row_val.as_array().ok_or_else(|| {
            format!(
                "row {} of matrix '{label}' must be an array of numbers",
                r_idx + 1
            )
        })?;
        let mut row = Vec::with_capacity(cells.len());
        for (c_idx, cell_val) in cells.iter().enumerate() {
            let num = cell_val.as_f64().ok_or_else(|| {
                format!(
                    "non-numeric or non-finite element at matrix '{label}'[{}, {}]",
                    r_idx + 1,
                    c_idx + 1
                )
            })?;
            row.push(num);
        }
        rows.push(row);
    }
    Matrix::from_rows(rows).map_err(|e| format!("invalid matrix '{label}': {e}"))
}

fn matrix_to_json_response(mat: &Matrix, elapsed_us: u128) -> String {
    let mut out = String::new();
    out.push_str(r#"{"ok":true,"rows":"#);
    out.push_str(&mat.rows().to_string());
    out.push_str(r#","cols":"#);
    out.push_str(&mat.cols().to_string());
    out.push_str(r#","data":["#);
    for r in 0..mat.rows() {
        if r > 0 {
            out.push(',');
        }
        out.push('[');
        for c in 0..mat.cols() {
            if c > 0 {
                out.push(',');
            }
            let val = mat.get(r, c).unwrap_or(0.0);
            out.push_str(&format_json_number(val));
        }
        out.push(']');
    }
    out.push_str(r#"],"formatted":""#);
    out.push_str(&json_escape(&mat.to_string()));
    out.push_str(r#"","elapsed_us":"#);
    out.push_str(&elapsed_us.to_string());
    out.push('}');
    out
}

fn format_json_number(v: f64) -> String {
    if !v.is_finite() {
        return "0".to_string();
    }
    if v == 0.0 {
        return "0".to_string();
    }
    format!("{v}")
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str(r#"\""#),
            '\\' => out.push_str(r#"\\"#),
            '\n' => out.push_str(r#"\n"#),
            '\r' => out.push_str(r#"\r"#),
            '\t' => out.push_str(r#"\t"#),
            '\x08' => out.push_str(r#"\b"#),
            '\x0c' => out.push_str(r#"\f"#),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq)]
enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

impl JsonValue {
    fn as_str(&self) -> Option<&str> {
        match self {
            JsonValue::String(s) => Some(s.as_str()),
            _ => None,
        }
    }

    fn as_f64(&self) -> Option<f64> {
        match self {
            JsonValue::Number(n) if n.is_finite() => Some(*n),
            _ => None,
        }
    }

    fn as_array(&self) -> Option<&[JsonValue]> {
        match self {
            JsonValue::Array(a) => Some(a.as_slice()),
            _ => None,
        }
    }

    fn as_object(&self) -> Option<&[(String, JsonValue)]> {
        match self {
            JsonValue::Object(o) => Some(o.as_slice()),
            _ => None,
        }
    }
}

fn get_field<'a>(obj: &'a [(String, JsonValue)], key: &str) -> Option<&'a JsonValue> {
    obj.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v)
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            bytes: input.as_bytes(),
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while let Some(&b) = self.bytes.get(self.pos) {
            if matches!(b, b' ' | b'\t' | b'\n' | b'\r') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.pos += 1;
        Some(b)
    }

    fn parse_value(&mut self) -> Result<JsonValue, String> {
        self.skip_ws();
        match self.peek() {
            Some(b'n') => self.parse_null(),
            Some(b't') | Some(b'f') => self.parse_bool(),
            Some(b'"') => self.parse_string().map(JsonValue::String),
            Some(b'[') => self.parse_array(),
            Some(b'{') => self.parse_object(),
            Some(b'-') | Some(b'0'..=b'9') => self.parse_number(),
            Some(b) => Err(format!(
                "unexpected character '{}' at byte {}",
                b as char, self.pos
            )),
            None => Err("unexpected end of JSON input".to_string()),
        }
    }

    fn parse_null(&mut self) -> Result<JsonValue, String> {
        if self.bytes[self.pos..].starts_with(b"null") {
            self.pos += 4;
            Ok(JsonValue::Null)
        } else {
            Err(format!("invalid literal at byte {}", self.pos))
        }
    }

    fn parse_bool(&mut self) -> Result<JsonValue, String> {
        if self.bytes[self.pos..].starts_with(b"true") {
            self.pos += 4;
            Ok(JsonValue::Bool(true))
        } else if self.bytes[self.pos..].starts_with(b"false") {
            self.pos += 5;
            Ok(JsonValue::Bool(false))
        } else {
            Err(format!("invalid boolean at byte {}", self.pos))
        }
    }

    fn parse_string(&mut self) -> Result<String, String> {
        if self.next() != Some(b'"') {
            return Err("expected '\"'".to_string());
        }
        let mut out = String::new();
        loop {
            let start = self.pos;
            while let Some(&b) = self.bytes.get(self.pos) {
                if b == b'"' || b == b'\\' {
                    break;
                }
                if b < 0x20 {
                    return Err("unescaped control character in JSON string".to_string());
                }
                self.pos += 1;
            }
            if self.pos > start {
                let s = std::str::from_utf8(&self.bytes[start..self.pos])
                    .map_err(|_| "invalid UTF-8 in JSON string".to_string())?;
                out.push_str(s);
            }
            match self.next() {
                Some(b'"') => return Ok(out),
                Some(b'\\') => match self.next() {
                    Some(b'"') => out.push('"'),
                    Some(b'\\') => out.push('\\'),
                    Some(b'/') => out.push('/'),
                    Some(b'b') => out.push('\x08'),
                    Some(b'f') => out.push('\x0c'),
                    Some(b'n') => out.push('\n'),
                    Some(b'r') => out.push('\r'),
                    Some(b't') => out.push('\t'),
                    Some(b'u') => {
                        let code = self.parse_hex4()?;
                        if (0xD800..=0xDBFF).contains(&code) {
                            if self.bytes.get(self.pos..self.pos + 2) != Some(b"\\u") {
                                return Err("unpaired UTF-16 surrogate in JSON string".to_string());
                            }
                            self.pos += 2;
                            let low = self.parse_hex4()?;
                            if !(0xDC00..=0xDFFF).contains(&low) {
                                return Err(
                                    "invalid UTF-16 low surrogate in JSON string".to_string()
                                );
                            }
                            let combined =
                                0x10000 + (((code as u32 - 0xD800) << 10) | (low as u32 - 0xDC00));
                            let ch = char::from_u32(combined)
                                .ok_or_else(|| "invalid unicode scalar value".to_string())?;
                            out.push(ch);
                        } else {
                            let ch = char::from_u32(code as u32)
                                .ok_or_else(|| "invalid unicode escape".to_string())?;
                            out.push(ch);
                        }
                    }
                    _ => return Err("invalid JSON escape sequence".to_string()),
                },
                None => return Err("unterminated JSON string".to_string()),
                _ => unreachable!(),
            }
        }
    }

    fn parse_hex4(&mut self) -> Result<u16, String> {
        let slice = self
            .bytes
            .get(self.pos..self.pos + 4)
            .ok_or_else(|| "incomplete \\uXXXX escape".to_string())?;
        let hex = std::str::from_utf8(slice).map_err(|_| "invalid hex escape".to_string())?;
        let val =
            u16::from_str_radix(hex, 16).map_err(|_| format!("invalid hex digits in \\u{hex}"))?;
        self.pos += 4;
        Ok(val)
    }

    fn parse_number(&mut self) -> Result<JsonValue, String> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        match self.peek() {
            Some(b'0') => {
                self.pos += 1;
                if matches!(self.peek(), Some(b'0'..=b'9')) {
                    return Err("leading zeros are not allowed in JSON numbers".to_string());
                }
            }
            Some(b'1'..=b'9') => {
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            _ => return Err(format!("invalid JSON number at byte {}", start)),
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err("expected digit after decimal point".to_string());
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err("expected digit in exponent".to_string());
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        let num_str = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| "invalid UTF-8 in number".to_string())?;
        let parsed: f64 = num_str
            .parse()
            .map_err(|_| format!("failed to parse number {num_str:?}"))?;
        if !parsed.is_finite() {
            return Err("JSON number out of finite f64 range".to_string());
        }
        Ok(JsonValue::Number(if parsed == 0.0 { 0.0 } else { parsed }))
    }

    fn parse_array(&mut self) -> Result<JsonValue, String> {
        self.next();
        self.skip_ws();
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.next();
            return Ok(JsonValue::Array(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.next() {
                Some(b',') => continue,
                Some(b']') => return Ok(JsonValue::Array(items)),
                _ => return Err("expected ',' or ']' in JSON array".to_string()),
            }
        }
    }

    fn parse_object(&mut self) -> Result<JsonValue, String> {
        self.next();
        self.skip_ws();
        let mut entries = Vec::new();
        if self.peek() == Some(b'}') {
            self.next();
            return Ok(JsonValue::Object(entries));
        }
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return Err("expected string key in JSON object".to_string());
            }
            let key = self.parse_string()?;
            self.skip_ws();
            if self.next() != Some(b':') {
                return Err("expected ':' after key in JSON object".to_string());
            }
            let val = self.parse_value()?;
            entries.push((key, val));
            self.skip_ws();
            match self.next() {
                Some(b',') => continue,
                Some(b'}') => return Ok(JsonValue::Object(entries)),
                _ => return Err("expected ',' or '}' in JSON object".to_string()),
            }
        }
    }
}

fn parse_json(input: &str) -> Result<JsonValue, String> {
    let mut parser = JsonParser::new(input);
    let val = parser.parse_value()?;
    parser.skip_ws();
    if parser.pos != parser.bytes.len() {
        return Err(format!("trailing characters at byte {}", parser.pos));
    }
    Ok(val)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_parser_handles_primitives_escapes_and_sci() {
        let parsed = parse_json(
            r#"{"s":"hello\n\"world\" \u0041","n":-1.25e2,"ok":true,"empty":null,"arr":[1,2,3]}"#,
        )
        .unwrap();
        let obj = parsed.as_object().unwrap();
        assert_eq!(
            get_field(obj, "s").unwrap().as_str(),
            Some("hello\n\"world\" A")
        );
        assert_eq!(get_field(obj, "n").unwrap().as_f64(), Some(-125.0));
        assert_eq!(get_field(obj, "ok"), Some(&JsonValue::Bool(true)));
        assert_eq!(get_field(obj, "empty"), Some(&JsonValue::Null));
        assert_eq!(get_field(obj, "arr").unwrap().as_array().unwrap().len(), 3);

        assert!(parse_json(r#"{"a": 1} trailing"#).is_err());
        assert!(parse_json(r#"{"a": 01}"#).is_err());
        assert!(parse_json(r#"[1, 2,]"#).is_err());
    }

    #[test]
    fn calculate_json_all_operations_and_errors() {
        let add_res =
            calculate_json(r#"{"op":"add","a":[[1,2],[3,4]],"b":[[5,6],[7,8]]}"#).unwrap();
        assert!(add_res.contains(r#""ok":true"#));
        assert!(add_res.contains(r#""data":[[6,8],[10,12]]"#));

        let sub_res =
            calculate_json(r#"{"op":"sub","a":[[5,6],[7,8]],"b":[[1,2],[3,4]]}"#).unwrap();
        assert!(sub_res.contains(r#""data":[[4,4],[4,4]]"#));

        let mul_res =
            calculate_json(r#"{"op":"mul","a":[[1,2,3],[4,5,6]],"b":[[7,8],[9,10],[11,12]]}"#)
                .unwrap();
        assert!(mul_res.contains(r#""data":[[58,64],[139,154]]"#));

        let scale_res = calculate_json(r#"{"op":"scale","scalar":2.5,"a":[[2,-4]]}"#).unwrap();
        assert!(scale_res.contains(r#""data":[[5,-10]]"#));

        let trans_res = calculate_json(r#"{"op":"transpose","a":[[1,2,3],[4,5,6]]}"#).unwrap();
        assert!(trans_res.contains(r#""rows":3,"cols":2"#));
        assert!(trans_res.contains(r#""data":[[1,4],[2,5],[3,6]]"#));

        let mismatch = calculate_json(r#"{"op":"add","a":[[1,2]],"b":[[1],[2]]}"#).unwrap_err();
        assert!(mismatch.contains("incompatible dimensions for addition"));

        let bad_op = calculate_json(r#"{"op":"inv","a":[[1]]}"#).unwrap_err();
        assert!(bad_op.contains("unsupported operation"));
    }
}
