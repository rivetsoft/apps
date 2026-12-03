//! An MCP server at an address, over MCP's Streamable HTTP transport: each request a POST
//! whose answer is plain JSON or a short event stream. Requests go through `curl`, as the other
//! Rivet crates' do, with the whole request in a config on curl's standard input, so the token
//! is never on a command line.

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

/// The protocol version asked for first.
const VERSION: &str = "2025-06-18";
/// How long one request may take.
pub const SECONDS: u64 = 60;

/// What went wrong talking to a server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The server wants a sign-in, or turned the token down.
    SignIn,
    /// Anything else, as a sentence.
    Failed(String),
}

/// Sends one request and gives back what came back: [curl], or an answer made up in a test.
pub type Sender = Box<dyn Fn(&Request) -> Result<Response, String> + Send>;

/// One server, and the session it gave, if any.
pub struct Remote {
    name: String,
    address: String,
    token: Option<String>,
    /// The header the token goes in as itself, for a server that takes a key that way;
    /// None sends it as `Authorization: Bearer`.
    key_header: Option<&'static str>,
    session: Option<String>,
    next: u64,
    /// Every request goes through this, so tests can answer without a server.
    send: Sender,
}

/// One HTTP request.
pub struct Request {
    pub address: String,
    pub token: Option<String>,
    pub key_header: Option<&'static str>,
    pub session: Option<String>,
    pub body: Value,
}

/// What came back.
pub struct Response {
    pub status: u16,
    pub session: Option<String>,
    pub content_type: String,
    pub body: String,
}

impl Remote {
    /// A server named `name` (for sentences) at `address`, with its token if it has one.
    pub fn new(name: &str, address: &str, token: Option<String>) -> Remote {
        Remote::with_sender(name, address, token, Box::new(curl))
    }

    pub fn with_sender(name: &str, address: &str, token: Option<String>, send: Sender) -> Remote {
        Remote { name: name.to_string(), address: address.to_string(), token, key_header: None, session: None, next: 1, send }
    }

    /// The same, sending its token in `header` as it is, such as Composio's `x-api-key`.
    pub fn with_key_header(self, header: &'static str) -> Remote {
        Remote { key_header: Some(header), ..self }
    }

    /// Opens the session: `initialize`, then `notifications/initialized`.
    pub fn open(&mut self) -> Result<Value, Error> {
        let result = self.request("initialize", json!({"protocolVersion": VERSION, "capabilities": {}, "clientInfo": {"name": "riveting", "title": "Riveting", "version": env!("CARGO_PKG_VERSION")}}))?;
        self.notify("notifications/initialized")?;
        Ok(result)
    }

    /// Every tool the server lists, page after page.
    pub fn tools(&mut self) -> Result<Vec<Value>, Error> {
        let mut out = Vec::new();
        let mut cursor: Option<String> = None;
        for _ in 0..50 {
            let params = match &cursor {
                Some(c) => json!({"cursor": c}),
                None => json!({}),
            };
            let page = self.request("tools/list", params)?;
            out.extend(page.get("tools").and_then(Value::as_array).cloned().unwrap_or_default());
            cursor = page.get("nextCursor").and_then(Value::as_str).filter(|c| !c.is_empty()).map(str::to_string);
            if cursor.is_none() {
                break;
            }
        }
        Ok(out)
    }

    /// Calls one tool, and gives back its result as the server sent it.
    pub fn call(&mut self, tool: &str, arguments: Value) -> Result<Value, Error> {
        self.request("tools/call", json!({"name": tool, "arguments": arguments}))
    }

    fn notify(&mut self, method: &str) -> Result<(), Error> {
        let r = self.post(json!({"jsonrpc": "2.0", "method": method}))?;
        if r.status >= 400 {
            return Err(self.status_error(r.status));
        }
        Ok(())
    }

    fn request(&mut self, method: &str, params: Value) -> Result<Value, Error> {
        let id = self.next;
        self.next += 1;
        let r = self.post(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))?;
        if r.status >= 400 {
            return Err(self.status_error(r.status));
        }
        if r.session.is_some() {
            self.session = r.session.clone();
        }
        let message = answer(&r, id).ok_or_else(|| Error::Failed(format!("{} sent an answer Riveting can't read.", self.name)))?;
        if let Some(e) = message.get("error") {
            let said = e.get("message").and_then(Value::as_str).unwrap_or("an error");
            return Err(Error::Failed(format!("{} said: {}", self.name, said.chars().take(300).collect::<String>())));
        }
        Ok(message.get("result").cloned().unwrap_or(Value::Null))
    }

    fn post(&self, body: Value) -> Result<Response, Error> {
        let request = Request { address: self.address.clone(), token: self.token.clone(), key_header: self.key_header, session: self.session.clone(), body };
        (self.send)(&request).map_err(|e| if e.contains("timed out") { Error::Failed(format!("{} didn't answer in a minute.", self.name)) } else { Error::Failed(format!("{} can't be reached: {e}", self.name)) })
    }

    fn status_error(&self, status: u16) -> Error {
        match status {
            401 | 403 => Error::SignIn,
            404 => Error::Failed(format!("{} has no MCP server at that address.", self.name)),
            s => Error::Failed(format!("{} answered with an error ({s}).", self.name)),
        }
    }
}

/// The JSON-RPC answer with this id: the body itself, or one of an event stream's messages.
fn answer(r: &Response, id: u64) -> Option<Value> {
    let matches = |v: &Value| v.get("id").and_then(Value::as_u64) == Some(id);
    if r.content_type.starts_with("text/event-stream") {
        let mut data = String::new();
        for line in r.body.lines().chain(std::iter::once("")) {
            if let Some(d) = line.strip_prefix("data:") {
                data.push_str(d.trim_start());
                continue;
            }
            if line.is_empty() && !data.is_empty() {
                if let Ok(v) = serde_json::from_str::<Value>(&data)
                    && matches(&v)
                {
                    return Some(v);
                }
                data.clear();
            }
        }
        return None;
    }
    let v: Value = serde_json::from_str(&r.body).ok()?;
    match v {
        Value::Array(list) => list.into_iter().find(matches),
        v if matches(&v) => Some(v),
        _ => None,
    }
}

/// A string for a curl config: in double quotes, with backslashes and quotes escaped.
fn quoted(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "\\r"))
}

/// Sends a request with curl. The address, headers, token and body are all in the config on
/// curl's standard input.
pub fn curl(r: &Request) -> Result<Response, String> {
    let mut config = format!("url = {}\nrequest = \"POST\"\nheader = \"Content-Type: application/json\"\nheader = \"Accept: application/json, text/event-stream\"\nheader = \"MCP-Protocol-Version: {VERSION}\"\n", quoted(&r.address));
    match (&r.token, r.key_header) {
        (Some(t), Some(h)) => config.push_str(&format!("header = {}\n", quoted(&format!("{h}: {t}")))),
        (Some(t), None) => config.push_str(&format!("header = {}\n", quoted(&format!("Authorization: Bearer {t}")))),
        (None, _) => {}
    }
    if let Some(s) = &r.session {
        config.push_str(&format!("header = {}\n", quoted(&format!("Mcp-Session-Id: {s}"))));
    }
    config.push_str(&format!("data-binary = {}\n", quoted(&r.body.to_string())));
    let mut child = Command::new("curl")
        .args(["-sS", "-K", "-", "-D", "-", "-w", "\n%{http_code}", "--max-time", &SECONDS.to_string(), "--proto", "=https,http"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| "Reaching an integration needs curl. Install curl.".to_string())?;
    child.stdin.take().ok_or("no pipe")?.write_all(config.as_bytes()).map_err(|e| e.to_string())?;
    drop(config);
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(err.trim().trim_start_matches("curl: ").chars().take(200).collect());
    }
    parse_output(&String::from_utf8_lossy(&out.stdout)).ok_or_else(|| "the answer was cut off".to_string())
}

/// Headers (every block, the last one counts), the body, then the status on its own line.
fn parse_output(out: &str) -> Option<Response> {
    let (rest, status) = out.rsplit_once('\n')?;
    let status: u16 = status.trim().parse().ok()?;
    let mut rest = rest;
    let mut headers = "";
    while rest.starts_with("HTTP/") {
        let (h, b) = rest.split_once("\r\n\r\n").or_else(|| rest.split_once("\n\n"))?;
        headers = h;
        rest = b;
    }
    let header = |name: &str| headers.lines().find_map(|l| l.split_once(':').filter(|(k, _)| k.trim().eq_ignore_ascii_case(name)).map(|(_, v)| v.trim().to_string()));
    Some(Response { status, session: header("mcp-session-id"), content_type: header("content-type").unwrap_or_default().to_ascii_lowercase(), body: rest.to_string() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn curl_output_is_read_after_redirects_and_continues() {
        let out = "HTTP/1.1 100 Continue\r\n\r\nHTTP/2 200\r\ncontent-type: application/json\r\nMcp-Session-Id: abc\r\n\r\n{\"id\":1}\n200";
        let r = parse_output(out).unwrap();
        assert_eq!((r.status, r.session.as_deref(), r.content_type.as_str(), r.body.as_str()), (200, Some("abc"), "application/json", "{\"id\":1}"));
    }

    #[test]
    fn an_answer_can_come_as_an_event_stream() {
        let body = "event: message\ndata: {\"jsonrpc\":\"2.0\",\"method\":\"notifications/progress\"}\n\nevent: message\ndata: {\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{\"tools\":[]}}\n\n";
        let r = Response { status: 200, session: None, content_type: "text/event-stream".into(), body: body.into() };
        assert_eq!(answer(&r, 2).unwrap()["result"], json!({"tools": []}));
        assert!(answer(&r, 3).is_none());
    }

    #[test]
    fn a_config_string_keeps_quotes_and_backslashes() {
        assert_eq!(quoted(r#"{"a":"b\"c"}"#), r#""{\"a\":\"b\\\"c\"}""#);
    }

    #[test]
    fn the_session_carries_and_the_token_goes_in_the_request() {
        type Seen = Arc<Mutex<Vec<(Option<String>, Option<String>, String)>>>;
        let seen: Seen = Arc::default();
        let log = seen.clone();
        let send = move |r: &Request| {
            log.lock().unwrap().push((r.token.clone(), r.session.clone(), r.body["method"].as_str().unwrap_or("").to_string()));
            let id = r.body.get("id").cloned();
            Ok(match id {
                None => Response { status: 202, session: None, content_type: String::new(), body: String::new() },
                Some(id) => Response { status: 200, session: Some("s1".into()), content_type: "application/json".into(), body: json!({"jsonrpc": "2.0", "id": id, "result": {"tools": [{"name": "list_issues"}]}}).to_string() },
            })
        };
        let mut r = Remote::with_sender("GitHub", "https://example.org/mcp", Some("t0k3n".into()), Box::new(send));
        r.open().unwrap();
        assert_eq!(r.tools().unwrap().len(), 1);
        let seen = seen.lock().unwrap();
        assert_eq!(seen.iter().map(|s| s.2.as_str()).collect::<Vec<_>>(), ["initialize", "notifications/initialized", "tools/list"]);
        assert!(seen.iter().all(|s| s.0.as_deref() == Some("t0k3n")));
        assert_eq!((seen[0].1.as_deref(), seen[2].1.as_deref()), (None, Some("s1")), "the session id goes back once given");
    }

    #[test]
    fn a_refused_token_means_signing_in_again() {
        let mut r = Remote::with_sender("GitHub", "https://example.org/mcp", None, Box::new(|_| Ok(Response { status: 401, session: None, content_type: String::new(), body: String::new() })));
        assert_eq!(r.open(), Err(Error::SignIn));
    }
}
