//! A small in-process stand-in for httpbin.org.
//!
//! The conformance tests send the same request through `curl` and
//! `recurl --recurl-strict` and compare the output. They only need a server
//! that answers the same request the same way twice, so this one implements
//! the httpbin endpoints the tests use, without the public service's rate
//! limits and outages. It uses only the standard library and serde_json, and
//! listens on 127.0.0.1 so it works the same on Linux, macOS and Windows.

use serde_json::{json, Map, Value};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::OnceLock;
use std::thread;

/// Base URL of the shared server, such as `http://127.0.0.1:49152`.
/// The server starts on first use and lives for the rest of the test run.
pub fn base_url() -> &'static str {
    static BASE: OnceLock<String> = OnceLock::new();
    BASE.get_or_init(|| {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind local httpbin");
        let addr = listener.local_addr().expect("local httpbin address");
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                thread::spawn(move || {
                    let _ = handle(stream);
                });
            }
        });
        format!("http://{}", addr)
    })
}

/// Full URL for an httpbin path, such as `url("/get")`.
pub fn url(path: &str) -> String {
    format!("{}{}", base_url(), path)
}

struct Request {
    method: String,
    path: String,
    query: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Request {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
}

struct Response {
    status: u16,
    headers: Vec<(&'static str, String)>,
    body: Vec<u8>,
}

impl Response {
    fn json(status: u16, value: Value) -> Self {
        let mut body = serde_json::to_vec_pretty(&value).unwrap();
        body.push(b'\n');
        Response {
            status,
            headers: vec![("Content-Type", "application/json".into())],
            body,
        }
    }

    fn empty(status: u16) -> Self {
        Response {
            status,
            headers: vec![("Content-Type", "text/html; charset=utf-8".into())],
            body: Vec::new(),
        }
    }

    fn redirect(location: String) -> Self {
        let mut response = Response::empty(302);
        response.headers.push(("Location", location));
        response
    }
}

fn handle(stream: TcpStream) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let request = read_request(&mut reader)?;
    let response = route(&request);
    write_response(stream, &request, response)
}

fn read_request(reader: &mut impl BufRead) -> std::io::Result<Request> {
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or_default().to_string();
    let target = parts.next().unwrap_or("/").to_string();
    let (path, query) = match target.split_once('?') {
        Some((path, query)) => (path.to_string(), query.to_string()),
        None => (target, String::new()),
    };

    let mut headers = Vec::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let header = line.trim_end_matches(['\r', '\n']);
        if header.is_empty() {
            break;
        }
        if let Some((name, value)) = header.split_once(':') {
            headers.push((name.trim().to_string(), value.trim().to_string()));
        }
    }

    let mut request = Request {
        method,
        path,
        query,
        headers,
        body: Vec::new(),
    };
    let length: usize = request
        .header("Content-Length")
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    request.body = vec![0; length];
    reader.read_exact(&mut request.body)?;
    Ok(request)
}

fn write_response(
    mut stream: TcpStream,
    request: &Request,
    response: Response,
) -> std::io::Result<()> {
    let mut head = format!(
        "HTTP/1.1 {} {}\r\n",
        response.status,
        reason(response.status)
    );
    for (name, value) in &response.headers {
        head.push_str(&format!("{}: {}\r\n", name, value));
    }
    head.push_str(&format!("Content-Length: {}\r\n", response.body.len()));
    head.push_str("Connection: close\r\n\r\n");
    stream.write_all(head.as_bytes())?;
    if request.method != "HEAD" {
        stream.write_all(&response.body)?;
    }
    stream.flush()
}

fn route(request: &Request) -> Response {
    let segments: Vec<&str> = request.path.trim_matches('/').split('/').collect();
    let method = request.method.as_str();
    match segments.as_slice() {
        ["get"] if matches!(method, "GET" | "HEAD") => Response::json(200, echo(request, false)),
        ["post"] if method == "POST" => Response::json(200, echo(request, true)),
        ["put"] if method == "PUT" => Response::json(200, echo(request, true)),
        ["patch"] if method == "PATCH" => Response::json(200, echo(request, true)),
        ["delete"] if method == "DELETE" => Response::json(200, echo(request, true)),
        ["get" | "post" | "put" | "patch" | "delete"] => Response::empty(405),
        ["headers"] => Response::json(200, json!({ "headers": headers(request) })),
        ["user-agent"] => Response::json(
            200,
            json!({ "user-agent": request.header("User-Agent").unwrap_or_default() }),
        ),
        ["cookies"] => Response::json(200, json!({ "cookies": cookies(request) })),
        ["status", code] => match code.parse() {
            Ok(code) => status(code),
            Err(_) => Response::empty(400),
        },
        ["redirect", count] => match count.parse::<u32>() {
            Ok(0) | Err(_) => Response::empty(404),
            Ok(1) => Response::redirect("/get".into()),
            Ok(count) => Response::redirect(format!("/redirect/{}", count - 1)),
        },
        ["bytes", count] => match count.parse::<usize>() {
            Ok(count) => Response {
                status: 200,
                headers: vec![("Content-Type", "application/octet-stream".into())],
                // Fixed bytes, so both runs download the same body.
                body: (0..count).map(|i| (i * 31 % 256) as u8).collect(),
            },
            Err(_) => Response::empty(400),
        },
        ["basic-auth", user, password] => basic_auth(request, user, password),
        _ => Response::empty(404),
    }
}

/// The body httpbin returns for /get, /post, /put, /patch and /delete.
fn echo(request: &Request, with_body: bool) -> Value {
    let mut url = format!("{}{}", base_url(), request.path);
    if !request.query.is_empty() {
        url = format!("{}?{}", url, request.query);
    }
    let mut value = json!({
        "args": pairs(&request.query),
        "headers": headers(request),
        "origin": "127.0.0.1",
        "url": url,
    });
    if with_body {
        let data = String::from_utf8_lossy(&request.body).into_owned();
        let content_type = request.header("Content-Type").unwrap_or_default();
        let (form, data) = if content_type.starts_with("application/x-www-form-urlencoded") {
            (pairs(&data), String::new())
        } else {
            (Map::new(), data)
        };
        let json = if content_type.starts_with("application/json") {
            serde_json::from_str(&data).unwrap_or(Value::Null)
        } else {
            Value::Null
        };
        let object = value.as_object_mut().unwrap();
        object.insert("data".into(), Value::String(data));
        object.insert("files".into(), json!({}));
        object.insert("form".into(), Value::Object(form));
        object.insert("json".into(), json);
    }
    value
}

fn headers(request: &Request) -> Map<String, Value> {
    request
        .headers
        .iter()
        .map(|(name, value)| (name.clone(), Value::String(value.clone())))
        .collect()
}

fn pairs(encoded: &str) -> Map<String, Value> {
    encoded
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            (key.to_string(), Value::String(value.to_string()))
        })
        .collect()
}

fn cookies(request: &Request) -> Map<String, Value> {
    request
        .header("Cookie")
        .unwrap_or_default()
        .split(';')
        .filter_map(|cookie| cookie.trim().split_once('='))
        .map(|(name, value)| (name.to_string(), Value::String(value.to_string())))
        .collect()
}

fn status(code: u16) -> Response {
    let mut response = Response::empty(code);
    if code == 401 {
        response
            .headers
            .push(("WWW-Authenticate", "Basic realm=\"Fake Realm\"".into()));
    }
    response
}

fn basic_auth(request: &Request, user: &str, password: &str) -> Response {
    let expected = format!(
        "Basic {}",
        base64(format!("{}:{}", user, password).as_bytes())
    );
    if request.header("Authorization") == Some(expected.as_str()) {
        Response::json(200, json!({ "authenticated": true, "user": user }))
    } else {
        status(401)
    }
}

fn base64(input: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::new();
    for chunk in input.chunks(3) {
        let bytes = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (bytes[0] as u32) << 16 | (bytes[1] as u32) << 8 | bytes[2] as u32;
        for i in 0..4 {
            if i <= chunk.len() {
                output.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                output.push('=');
            }
        }
    }
    output
}

fn reason(code: u16) -> &'static str {
    match code {
        200 => "OK",
        201 => "Created",
        204 => "No Content",
        302 => "Found",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        500 => "Internal Server Error",
        _ => "Unknown",
    }
}
